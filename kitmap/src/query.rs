//! Query engine — json!{} → filter AST + evaluator.

use std::collections::HashSet;

use serde_json::Value;

use crate::error::{KitmapError, KitmapResult};
use crate::sindex::{encode_key, SIndex};
use crate::storage::Storage;

// ─── Filter AST ───────────────────────────────────────────────────────────────

/// Predicate untuk filter document.
#[derive(Debug, Clone)]
pub enum Filter {
    /// Field == value (equality).
    Eq(String, Value),
    /// Field != value.
    Ne(String, Value),
    /// Field > value.
    Gt(String, Value),
    /// Field >= value.
    Ge(String, Value),
    /// Field < value.
    Lt(String, Value),
    /// Field <= value.
    Le(String, Value),
    /// Field in array.
    In(String, Vec<Value>),
    /// Field not in array.
    NotIn(String, Vec<Value>),
    /// AND — semua child harus true.
    And(Vec<Filter>),
    /// OR — minimal satu child harus true.
    Or(Vec<Filter>),
}

impl Filter {
    /// Evaluasi filter terhadap document.
    pub fn eval(&self, doc: &Value) -> bool {
        match self {
            Self::Eq(field, expected) => {
                Self::resolve_field(doc, field) == Some(expected)
            }
            Self::Ne(field, expected) => {
                Self::resolve_field(doc, field) != Some(expected)
            }
            Self::Gt(field, expected) => {
                Self::resolve_field(doc, field).is_some_and(|v| Self::compare_gt(v, expected))
            }
            Self::Ge(field, expected) => {
                Self::resolve_field(doc, field).is_some_and(|v| Self::compare_ge(v, expected))
            }
            Self::Lt(field, expected) => {
                Self::resolve_field(doc, field).is_some_and(|v| Self::compare_lt(v, expected))
            }
            Self::Le(field, expected) => {
                Self::resolve_field(doc, field).is_some_and(|v| Self::compare_le(v, expected))
            }
            Self::In(field, values) => {
                Self::resolve_field(doc, field).is_some_and(|v| values.contains(v))
            }
            Self::NotIn(field, values) => {
                Self::resolve_field(doc, field).is_none_or(|v| !values.contains(v))
            }
            Self::And(filters) => filters.iter().all(|f| f.eval(doc)),
            Self::Or(filters) => filters.iter().any(|f| f.eval(doc)),
        }
    }

    /// Pilih satu term (`Eq`/`In`/range) yang bisa di-scan via secondary index.
    /// Prioritas: `Eq`/`In` (selektif) > range. Traversal AND melihat semua
    /// conjunct; `Ne`/`NotIn`/`Or` tidak dipakai (tidak bisa memakai index
    /// satu-field karena hasilnya bukan superset yang benar).
    fn best_term<'a>(&'a self, storage: &Storage) -> Option<(String, &'a Filter)> {
        let mut best: Option<(u8, String, &'a Filter)> = None;
        Self::collect_indexable(self, storage, &mut best);
        best.map(|(_, field, term)| (field, term))
    }

    fn collect_indexable<'a>(
        f: &'a Filter,
        storage: &Storage,
        best: &mut Option<(u8, String, &'a Filter)>,
    ) {
        match f {
            Self::Eq(field, _) | Self::In(field, _) => {
                if storage.has_secondary_index(field) {
                    let score = 2u8;
                    if best.as_ref().is_none_or(|(s, _, _)| score > *s) {
                        *best = Some((score, field.clone(), f));
                    }
                }
            }
            Self::Gt(field, _) | Self::Ge(field, _) | Self::Lt(field, _) | Self::Le(field, _) => {
                if storage.has_secondary_index(field) {
                    let score = 1u8;
                    if best.as_ref().is_none_or(|(s, _, _)| score > *s) {
                        *best = Some((score, field.clone(), f));
                    }
                }
            }
            Self::And(filters) => {
                for c in filters {
                    Self::collect_indexable(c, storage, best);
                }
            }
            _ => {}
        }
    }

    /// Kumpulkan kandidat `data_offset` dari secondary index B+Tree persisten.
    /// Return `Ok(None)` bila filter ini tidak memakai index → caller harus
    /// full-scan (hasil scan index bukan superset yang sah).
    pub fn candidate_offsets(&self, storage: &Storage) -> KitmapResult<Option<Vec<u32>>> {
        let Some((field, term)) = self.best_term(storage) else {
            return Ok(None);
        };
        let Some(root) = storage.secondary_root_of(&field)? else {
            return Ok(None);
        };
        let tree = SIndex::new(root);
        let mut out = HashSet::new();

        let mut scan_eq = |v: &Value| -> KitmapResult<bool> {
            let Some(key) = encode_key(v) else {
                return Ok(false);
            };
            for off in tree.range(storage, Some(&key), Some(&key), true, true)? {
                out.insert(off);
            }
            Ok(true)
        };

        match term {
            Self::Eq(_, v) => {
                if !scan_eq(v)? {
                    return Ok(None);
                }
            }
            Self::In(_, values) => {
                for v in values {
                    if !scan_eq(v)? {
                        return Ok(None);
                    }
                }
            }
            Self::Gt(_, v) => {
                let Some(lo) = encode_key(v) else {
                    return Ok(None);
                };
                for off in tree.range(storage, Some(&lo), None, false, true)? {
                    out.insert(off);
                }
            }
            Self::Ge(_, v) => {
                let Some(lo) = encode_key(v) else {
                    return Ok(None);
                };
                for off in tree.range(storage, Some(&lo), None, true, true)? {
                    out.insert(off);
                }
            }
            Self::Lt(_, v) => {
                let Some(hi) = encode_key(v) else {
                    return Ok(None);
                };
                for off in tree.range(storage, None, Some(&hi), true, false)? {
                    out.insert(off);
                }
            }
            Self::Le(_, v) => {
                let Some(hi) = encode_key(v) else {
                    return Ok(None);
                };
                for off in tree.range(storage, None, Some(&hi), true, true)? {
                    out.insert(off);
                }
            }
            _ => return Ok(None),
        }
        Ok(Some(out.into_iter().collect()))
    }

    /// Resolve field path (support nested: "address.city").
    fn resolve_field<'a>(doc: &'a Value, field: &str) -> Option<&'a Value> {
        let mut current = doc;
        for part in field.split('.') {
            current = current.get(part)?;
        }
        Some(current)
    }

    fn compare_gt(a: &Value, b: &Value) -> bool {
        match (a, b) {
            (Value::Number(a), Value::Number(b)) => {
                let a_f = a.as_f64().unwrap_or(0.0);
                let b_f = b.as_f64().unwrap_or(0.0);
                a_f > b_f
            }
            (Value::String(a), Value::String(b)) => a > b,
            _ => false,
        }
    }

    fn compare_ge(a: &Value, b: &Value) -> bool {
        a == b || Self::compare_gt(a, b)
    }

    fn compare_lt(a: &Value, b: &Value) -> bool {
        Self::compare_gt(b, a)
    }

    fn compare_le(a: &Value, b: &Value) -> bool {
        Self::compare_ge(b, a)
    }
}

// ─── Parser: json!{} → Filter ────────────────────────────────────────────────

/// Parse `serde_json::Value` (dari `json!{}`) menjadi `Filter`.
pub fn parse_where(where_clause: &Value) -> KitmapResult<Filter> {
    match where_clause {
        Value::Object(map) => {
            let mut filters = Vec::new();

            for (key, value) in map {
                if key == "$or" {
                    // OR expression
                    if let Value::Array(arr) = value {
                        let mut or_filters = Vec::new();
                        for item in arr {
                            or_filters.push(parse_where(item)?);
                        }
                        filters.push(Filter::Or(or_filters));
                    } else {
                        return Err(KitmapError::QueryError(
                            "$or must be an array of filter objects".into(),
                        ));
                    }
                } else {
                    // Field filter
                    let sub_filter = parse_field_filter(key, value)?;
                    filters.push(sub_filter);
                }
            }

            if filters.len() == 1 {
                Ok(filters.into_iter().next().unwrap())
            } else {
                Ok(Filter::And(filters))
            }
        }
        _ => Err(KitmapError::QueryError(
            "where clause must be a JSON object".into(),
        )),
    }
}

/// Parse filter untuk satu field.
fn parse_field_filter(field: &str, value: &Value) -> KitmapResult<Filter> {
    match value {
        Value::Object(map) => {
            // Operator: {">": 25, "<=": 35}
            let mut ops = Vec::new();
            for (op, val) in map {
                match op.as_str() {
                    ">" => ops.push(Filter::Gt(field.to_string(), val.clone())),
                    ">=" => ops.push(Filter::Ge(field.to_string(), val.clone())),
                    "<" => ops.push(Filter::Lt(field.to_string(), val.clone())),
                    "<=" => ops.push(Filter::Le(field.to_string(), val.clone())),
                    "!=" => ops.push(Filter::Ne(field.to_string(), val.clone())),
                    "=" => ops.push(Filter::Eq(field.to_string(), val.clone())),
                    "in" => {
                        if let Value::Array(arr) = val {
                            ops.push(Filter::In(field.to_string(), arr.clone()));
                        } else {
                            return Err(KitmapError::QueryError(
                                "in operator requires an array".into(),
                            ));
                        }
                    }
                    "not_in" => {
                        if let Value::Array(arr) = val {
                            ops.push(Filter::NotIn(field.to_string(), arr.clone()));
                        } else {
                            return Err(KitmapError::QueryError(
                                "not_in operator requires an array".into(),
                            ));
                        }
                    }
                    _ => {
                        return Err(KitmapError::QueryError(format!(
                            "unknown operator: {op}"
                        )));
                    }
                }
            }
            if ops.len() == 1 {
                Ok(ops.into_iter().next().unwrap())
            } else {
                Ok(Filter::And(ops))
            }
        }
        // Equality: "name": "ali"
        _ => Ok(Filter::Eq(field.to_string(), value.clone())),
    }
}

// ─── Query Builder ────────────────────────────────────────────────────────────

/// Builder untuk query dengan chaining.
pub struct QueryBuilder {
    filters: Vec<Filter>,
    sort_field: Option<String>,
    sort_desc: bool,
    limit: Option<usize>,
}

impl Default for QueryBuilder {
    fn default() -> Self {
        Self::new()
    }
}

impl QueryBuilder {
    /// Buat builder kosong (filter/sort/limit default).
    pub fn new() -> Self {
        Self {
            filters: Vec::new(),
            sort_field: None,
            sort_desc: false,
            limit: None,
        }
    }

    /// Tambah filter dari `json!{}`.
    pub fn which(mut self, clause: Value) -> KitmapResult<Self> {
        let filter = parse_where(&clause)?;
        self.filters.push(filter);
        Ok(self)
    }

    /// Sort ascending by field.
    pub fn sort(mut self, field: &str) -> Self {
        self.sort_field = Some(field.to_string());
        self.sort_desc = false;
        self
    }

    /// Sort descending by field.
    pub fn sort_desc(mut self, field: &str) -> Self {
        self.sort_field = Some(field.to_string());
        self.sort_desc = true;
        self
    }

    /// Limit jumlah hasil.
    pub fn limit(mut self, n: usize) -> Self {
        self.limit = Some(n);
        self
    }

    /// Evaluasi filter terhadap document.
    pub fn matches(&self, doc: &Value) -> bool {
        self.filters.iter().all(|f| f.eval(doc))
    }

    /// Field yang dipakai untuk sort (None jika tidak di-set).
    pub fn sort_field(&self) -> Option<&str> {
        self.sort_field.as_deref()
    }

    /// Apakah sort descending (false = ascending).
    pub fn is_sort_desc(&self) -> bool {
        self.sort_desc
    }

    /// Batas jumlah hasil (None jika tidak di-set).
    pub fn limit_value(&self) -> Option<usize> {
        self.limit
    }

    /// Gabungkan semua filter menjadi satu `Filter::And` (None bila kosong).
    /// Dipakai query planner (secondary index) agar bisa di-evaluasi sebagai
    /// satu AST.
    pub(crate) fn combined_filter(&self) -> Option<Filter> {
        match self.filters.len() {
            0 => None,
            1 => Some(self.filters[0].clone()),
            _ => Some(Filter::And(self.filters.clone())),
        }
    }
}

// ─── Tests ────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn doc(name: &str, age: u64, city: &str) -> Value {
        json!({
            "name": name,
            "age": age,
            "address": { "city": city }
        })
    }

    #[test]
    fn parse_equality() {
        let f = parse_where(&json!({"name": "ali"})).unwrap();
        assert!(f.eval(&doc("ali", 25, "jakarta")));
        assert!(!f.eval(&doc("budi", 25, "jakarta")));
    }

    #[test]
    fn parse_range() {
        let f = parse_where(&json!({"age": {">": 25, "<=": 35}})).unwrap();
        assert!(f.eval(&doc("ali", 30, "jakarta")));
        assert!(!f.eval(&doc("budi", 25, "jakarta"))); // not > 25
        assert!(!f.eval(&doc("citra", 36, "jakarta"))); // not <= 35
    }

    #[test]
    fn parse_nested_field() {
        let f = parse_where(&json!({"address.city": "jakarta"})).unwrap();
        assert!(f.eval(&doc("ali", 25, "jakarta")));
        assert!(!f.eval(&doc("budi", 25, "bandung")));
    }

    #[test]
    fn parse_in_operator() {
        let f = parse_where(&json!({"name": {"in": ["ali", "budi"]}})).unwrap();
        assert!(f.eval(&doc("ali", 25, "jakarta")));
        assert!(f.eval(&doc("budi", 25, "jakarta")));
        assert!(!f.eval(&doc("citra", 25, "jakarta")));
    }

    #[test]
    fn parse_or_operator() {
        let f = parse_where(&json!({
            "$or": [
                {"age": {">": 50}},
                {"name": "ali"}
            ]
        }))
        .unwrap();
        assert!(f.eval(&doc("ali", 25, "jakarta")));   // name match
        assert!(!f.eval(&doc("budi", 25, "jakarta")));  // neither
        assert!(f.eval(&doc("citra", 60, "jakarta")));  // age match
    }

    #[test]
    fn parse_not_equal() {
        let f = parse_where(&json!({"name": {"!=": "ali"}})).unwrap();
        assert!(!f.eval(&doc("ali", 25, "jakarta")));
        assert!(f.eval(&doc("budi", 25, "jakarta")));
    }

    #[test]
    fn query_builder_chaining() {
        let qb = QueryBuilder::new()
            .which(json!({"age": {">": 25}}))
            .unwrap()
            .sort("age")
            .limit(10);

        assert!(qb.matches(&doc("ali", 30, "jakarta")));
        assert!(!qb.matches(&doc("budi", 20, "jakarta")));
        assert_eq!(qb.sort_field(), Some("age"));
        assert_eq!(qb.limit_value(), Some(10));
    }
}

use super::*;

#[test]
fn test_basic_hashes_are_correct() {
    assert_eq!(md5("abc"), "900150983cd24fb0d6963f7d28e17f72");
    assert_eq!(sha1("abc"), "a9993e364706816aba3e25717850c26c9cd0d89d");
    assert_eq!(
        sha256("abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}

#[test]
fn test_sha512_and_sha3_512_differ_but_are_stable() {
    let h1 = sha512("hello world");
    let h2 = sha512("hello world");
    assert_eq!(h1, h2);
    assert_eq!(h1.len(), 128);

    let h3 = sha3_512("hello world");
    assert_eq!(h3.len(), 128);
    assert_ne!(h1, h3);
}

#[test]
fn test_blake2b512_and_blake2s256_lengths() {
    assert_eq!(blake2b512("test").len(), 128);
    assert_eq!(blake2s256("test").len(), 64);
}

#[test]
fn test_ripemd160_length() {
    assert_eq!(ripemd160("test").len(), 40);
}

#[test]
fn test_base64_roundtrip() {
    let original = "Halo, dunia! 🌏";

    let encoded = match base64_encode(original) {
        Ok(v) => v,
        Err(e) => panic!("base64_encode should succeed: {}", e),
    };

    let decoded = match base64_decode(&encoded) {
        Ok(v) => v,
        Err(e) => panic!("base64_decode should succeed: {}", e),
    };

    assert_eq!(decoded, original);
}

#[test]
fn test_base64_empty_input_errors() {
    assert_eq!(base64_encode(""), Err(HashGError::EmptyInput));
    assert_eq!(base64_decode(""), Err(HashGError::EmptyInput));
}

#[test]
fn test_hsm_length_clamping() {
    let h_default = hsm("data", 0, "combo");
    assert_eq!(h_default.len(), 64);

    let h_clamped = hsm("data", 999, "combo");
    assert_eq!(h_clamped.len(), 128);

    let h_custom = hsm("data", 16, "combo");
    assert_eq!(h_custom.len(), 16);

    assert_eq!(hsm("data", 32, "combo"), hsm("data", 32, "combo"));
    assert_ne!(hsm("data", 32, "combo1"), hsm("data", 32, "combo2"));
}

#[test]
fn test_stir_separate_roundtrip() {
    let plaintext = AnyValue::str("Rahasia negara: 12345!! Spëçíal çhars ✓");
    let key = AnyValue::str("super-secret-key");

    let encrypted = stir(&plaintext, &key).expect("stir should succeed for valid input");
    assert!(!encrypted.contains('+'));
    assert!(!encrypted.contains('/'));
    assert!(!encrypted.contains('='));

    let decrypted = separate(&AnyValue::str(encrypted.clone()), &key)
        .expect("separate should succeed for valid ciphertext");
    assert_eq!(decrypted, "Rahasia negara: 12345!! Spëçíal çhars ✓");

    let encrypted2 = stir(&plaintext, &key).expect("stir should produce different output each time");
    assert_ne!(encrypted, encrypted2);

    let decrypted2 = separate(&AnyValue::str(encrypted2), &key)
        .expect("separate should succeed for second ciphertext");
    assert_eq!(decrypted2, "Rahasia negara: 12345!! Spëçíal çhars ✓");
}

#[test]
fn test_stir_wrong_key_fails() {
    let plaintext = AnyValue::str("data rahasia");
    let key = AnyValue::str("key-benar");
    let wrong_key = AnyValue::str("key-salah");

    let encrypted = stir(&plaintext, &key)
        .expect("stir should succeed before testing wrong key");

    let result = separate(&AnyValue::str(encrypted), &wrong_key);
    assert!(result.is_err(), "separate with wrong key should fail");
}

#[test]
fn test_stir_empty_key_errors() {
    let plaintext = AnyValue::str("data");
    let empty_key = AnyValue::str("");
    assert_eq!(stir(&plaintext, &empty_key), Err(HashGError::InvalidKey));
}

#[test]
fn test_separate_tampered_ciphertext_fails() {
    let plaintext = AnyValue::str("data penting");
    let key = AnyValue::str("kunci");

    let encrypted = stir(&plaintext, &key)
        .expect("stir should succeed before tampering test");

    let mut chars: Vec<char> = encrypted.chars().collect();
    let mid = chars.len() / 2;
    chars[mid] = if chars[mid] == 'A' { 'B' } else { 'A' };
    let tampered: String = chars.into_iter().collect();

    let result = separate(&AnyValue::str(tampered), &key);
    assert!(result.is_err(), "separate with tampered ciphertext should fail");
}

#[test]
fn test_random_length_and_charset() {
    let r = random(10, "");
    assert_eq!(r.len(), 10);

    let r2 = random(0, "");
    assert_eq!(r2.len(), 20);

    let custom = random(50, "ab");
    assert_eq!(custom.len(), 50);
    assert!(custom.chars().all(|c| c == 'a' || c == 'b'));
}

#[test]
fn test_aps_lock_unlock_roundtrip() {
    let value = AnyValue::str("password123");

    let token = match aps_lock(&value) {
        Ok(t) => t,
        Err(e) => panic!("aps_lock should succeed for valid password: {}", e),
    };

    assert!(token.starts_with("APS1."), "token should have APS1. prefix");
    assert!(aps_unlock(&token, &AnyValue::str("password123")), "unlock with correct password should succeed");
    assert!(!aps_unlock(&token, &AnyValue::str("password_salah")), "unlock with wrong password should fail");
}

#[test]
fn test_aps_unlock_invalid_token_format() {
    assert!(!aps_unlock("BUKAN_TOKEN_VALID", &AnyValue::str("x")));
    assert!(!aps_unlock("APS1.", &AnyValue::str("x")));
}

#[test]
fn test_generate_and_open_token_roundtrip() {
    let token = match generate_token("user-42", 5, ExpireType::Minute, "private-key") {
        Ok(t) => t,
        Err(e) => panic!("generate_token should succeed: {}", e),
    };

    let (ok, payload, err) = open_token(&token, "private-key");
    assert!(ok, "open_token should succeed with correct key");
    assert_eq!(payload, "user-42");
    assert!(err.is_none(), "should have no error, got: {:?}", err);
}

#[test]
fn test_open_token_wrong_key_fails() {
    let token = match generate_token("user-1", 1, ExpireType::Day, "kunci-benar") {
        Ok(t) => t,
        Err(e) => panic!("generate_token should succeed: {}", e),
    };

    let (ok, _, err) = open_token(&token, "kunci-salah");
    assert!(!ok, "open_token with wrong key should fail");

    match err {
        Some(msg) => assert_eq!(msg, "TOKEN_INVALID"),
        None => panic!("expected TOKEN_INVALID error, got None"),
    }
}

#[test]
fn test_generate_token_already_expired() {
    let token = match generate_token("user-99", -10, ExpireType::Second, "key") {
        Ok(t) => t,
        Err(e) => panic!("generate_token should succeed: {}", e),
    };

    let (ok, _, err) = open_token(&token, "key");
    assert!(!ok, "open_token on expired token should fail");

    match err {
        Some(msg) => assert_eq!(msg, "TOKEN_ALREADY_EXPIRED"),
        None => panic!("expected TOKEN_ALREADY_EXPIRED error, got None"),
    }
}

#[test]
fn test_add_months_matches_calendar_semantics() {
    let jan_31_2024: i64 = 1706659200;
    let result = add_months(jan_31_2024, 1);
    let mar_02_2024: i64 = 1709337600;
    assert_eq!(result, mar_02_2024);
}

#[test]
fn test_add_months_simple_case() {
    let jun_15_2024: i64 = 1718409600;
    let aug_15_2024: i64 = 1723680000;
    assert_eq!(add_months(jun_15_2024, 2), aug_15_2024);
}

#[test]
fn test_cram_deterministic() {
    let input = AnyValue::str("payload-data");
    let combo = AnyValue::str("combo-secret");

    let h1 = cram(&input, &combo, None);
    let h2 = cram(&input, &combo, None);
    assert_eq!(h1, h2);
    assert_eq!(h1.len(), 64);

    let different_combo = cram(&input, &AnyValue::str("lain"), None);
    assert_ne!(h1, different_combo);
}

#[test]
fn test_cram_length_clamping() {
    let input = AnyValue::str("x");
    let combo = AnyValue::str("y");

    let h_min = cram(
        &input,
        &combo,
        Some(CramOptions {
            length: -5,
            ..Default::default()
        }),
    );
    assert_eq!(h_min.len(), 1);

    let h_max = cram(
        &input,
        &combo,
        Some(CramOptions {
            length: 9999,
            ..Default::default()
        }),
    );
    assert_eq!(h_max.len(), 128);
}

#[test]
fn test_cram_all_algo_variants_produce_output() {
    let input = AnyValue::str("msg");
    let combo = AnyValue::str("secret");

    for algo in [
        CramAlgo::Sha256,
        CramAlgo::Sha512,
        CramAlgo::Sha3_256,
        CramAlgo::Sha3_512,
        CramAlgo::Blake2b,
    ] {
        let out = cram(
            &input,
            &combo,
            Some(CramOptions {
                algo: Some(algo),
                length: 32,
                ..Default::default()
            }),
        );
        assert_eq!(out.len(), 32, "algo {:?} should produce 32 hex chars", algo);
    }
}

#[test]
fn test_cram_all_stretch_variants_produce_output() {
    let input = AnyValue::str("msg2");
    let combo = AnyValue::str("secret2");

    for stretch in [CramStretch::Pbkdf2, CramStretch::Scrypt, CramStretch::Raw] {
        let out = cram(
            &input,
            &combo,
            Some(CramOptions {
                stretch: Some(stretch),
                iterations: 1024,
                length: 32,
                ..Default::default()
            }),
        );
        assert_eq!(
            out.len(),
            32,
            "stretch {:?} should produce 32 hex chars",
            stretch
        );
    }
}

#[test]
fn test_cram_presets_deterministic_and_distinct() {
    let input = AnyValue::str("api-payload");
    let combo = AnyValue::str("api-secret");

    let fast1 = cram_fast(&input, &combo, None);
    let fast2 = cram_fast(&input, &combo, None);
    assert_eq!(fast1, fast2);
    assert_eq!(fast1.len(), 64);

    let auth = cram_auth(&input, &combo, "pepper-value", None);
    assert_eq!(auth.len(), 64);
    assert_ne!(fast1, auth);

    let heavy = cram_heavy(&input, &combo, "pepper-value", Some(32));
    assert_eq!(heavy.len(), 32);
}

#[test]
fn test_tio_token_roundtrip_valid() {
    let input = TioTokenInput {
        key: "app-secret".to_string(),
        expire_type: ExpireType::Day,
        time: 1,
        json_payload: serde_json::json!({"userID": "123", "role": "admin"}),
        pepper: "pepper-123".to_string(),
    };

    let token = match tio_token(input) {
        Ok(t) => t,
        Err(e) => panic!("tio_token should succeed: {}", e),
    };

    let parts: Vec<&str> = token.split('.').collect();
    assert_eq!(parts.len(), 3, "token should have 3 parts (header.signature.payload)");

    let result = tio_verification(TioVerifyInput {
        token: token.clone(),
        key: "app-secret".to_string(),
        pepper: "pepper-123".to_string(),
    });

    assert!(result.valid, "token should be valid: {}", result.message);
    assert_eq!(result.message, "SUCCEED");

    let user_id = match result.payload.get("userID") {
        Some(val) => val.as_str().expect("userID should be a string"),
        None => panic!("payload should contain userID"),
    };
    assert_eq!(user_id, "123");

    let role = match result.payload.get("role") {
        Some(val) => val.as_str().expect("role should be a string"),
        None => panic!("payload should contain role"),
    };
    assert_eq!(role, "admin");
}

#[test]
fn test_tio_token_wrong_key_fails() {
    let input = TioTokenInput {
        key: "app-secret".to_string(),
        expire_type: ExpireType::Day,
        time: 1,
        json_payload: serde_json::json!({"a": 1}),
        pepper: "".to_string(),
    };

    let token = match tio_token(input) {
        Ok(t) => t,
        Err(e) => panic!("tio_token should succeed: {}", e),
    };

    let result = tio_verification(TioVerifyInput {
        token,
        key: "kunci-salah".to_string(),
        pepper: "".to_string(),
    });

    assert!(!result.valid, "verification with wrong key should fail");
    assert_eq!(result.message, ERR_TOKEN_INVALID_SIGNATURE);
}

#[test]
fn test_tio_token_expired() {
    let input = TioTokenInput {
        key: "app-secret".to_string(),
        expire_type: ExpireType::Second,
        time: -10,
        json_payload: serde_json::json!({"a": 1}),
        pepper: "".to_string(),
    };

    let token = match tio_token(input) {
        Ok(t) => t,
        Err(e) => panic!("tio_token should succeed: {}", e),
    };

    let result = tio_verification(TioVerifyInput {
        token: token.clone(),
        key: "app-secret".to_string(),
        pepper: "".to_string(),
    });

    assert!(!result.valid, "expired token should fail verification");
    assert_eq!(result.message, ERR_TOKEN_EXPIRED);
    assert!(tio_token_is_expired(&token), "tio_token_is_expired should return true");
    assert!(tio_token_ttl(&token) < 0, "ttl should be negative for expired token");
    assert_eq!(tio_token_remaining_string(&token), "expired");
}

#[test]
fn test_tio_token_meta_and_ttl() {
    let input = TioTokenInput {
        key: "app-secret".to_string(),
        expire_type: ExpireType::Minute,
        time: 10,
        json_payload: serde_json::json!({"x": true}),
        pepper: "".to_string(),
    };

    let token = match tio_token(input) {
        Ok(t) => t,
        Err(e) => panic!("tio_token should succeed: {}", e),
    };

    let meta = match tio_token_meta(&token) {
        Ok(m) => m,
        Err(e) => panic!("tio_token_meta should succeed: {}", e),
    };

    assert_eq!(meta.typ, "JTK");
    assert_eq!(meta.alg, "CRAM-SHA512");
    assert!(!meta.jti.is_empty(), "jti should not be empty");

    assert!(!tio_token_is_expired(&token), "token should not be expired yet");
    let ttl = tio_token_ttl(&token);
    assert!(ttl > 0, "ttl should be positive, got {}", ttl);
    assert!(ttl <= 600, "ttl should be <= 600, got {}", ttl);

    let remaining = tio_token_remaining_string(&token);
    assert!(
        remaining.contains('m') || remaining.contains('s'),
        "remaining should contain 'm' or 's', got: {}",
        remaining
    );
}

#[test]
fn test_tio_token_invalid_format() {
    let result = tio_verification(TioVerifyInput {
        token: "bukan.token.valid.dengan.banyak.titik".to_string(),
        key: "k".to_string(),
        pepper: "".to_string(),
    });
    assert!(!result.valid, "token with too many dots should be invalid");
    assert_eq!(result.message, ERR_TOKEN_INVALID_FORMAT);
}

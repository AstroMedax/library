use shift::{Shift, ShiftArray, ShiftString};

fn main() {
    // ===== core (lib.rs) =====
    println!("Shift::string(\"hello\") => {:?}", Shift::string("hello").as_str());
    println!("Shift::array(vec![1, 2, 3]) => {:?}", Shift::array(vec![1, 2, 3]).as_slice());
    println!("ShiftString::new(\"test\") => {:?}", ShiftString::new("test").as_str());
    println!("ShiftString::build(\"hello\") => {:?}", Shift::string("hello").build());
    println!("ShiftString::as_str(\"hello\") => {:?}", Shift::string("hello").as_str());
    println!("into_vec(vec![1, 2, 3]) => {:?}", Shift::array(vec![1, 2, 3]).into_vec());
    println!("as_slice(vec![1, 2, 3]) => {:?}", Shift::array(vec![1, 2, 3]).as_slice());
    println!("array_len(vec![1, 2, 3]) => {:?}", Shift::array(vec![1, 2, 3]).len());
    println!("array_is_empty(vec![1, 2, 3]) => {:?}", Shift::array(vec![1, 2, 3]).is_empty());
    println!("iter(vec![1, 2, 3]) => {:?}", Shift::array(vec![1, 2, 3]).iter().collect::<Vec<_>>());

    // ===== string::case =====
    println!("to_uppercase(\"hello\") => {:?}", Shift::string("hello").to_uppercase().build());
    println!("to_lowercase(\"HELLO\") => {:?}", Shift::string("HELLO").to_lowercase().build());
    println!("capitalize(\"hello world\") => {:?}", Shift::string("hello world").capitalize().build());
    println!("decapitalize(\"Hello\") => {:?}", Shift::string("Hello").decapitalize().build());
    println!("to_title_case(\"hello world\") => {:?}", Shift::string("hello world").to_title_case().build());
    println!("to_sentence_case(\"hello WORLD\") => {:?}", Shift::string("hello WORLD").to_sentence_case().build());
    println!("to_alternating_case(\"hello\") => {:?}", Shift::string("hello").to_alternating_case().build());
    println!("to_inverse_case(\"Hello World\") => {:?}", Shift::string("Hello World").to_inverse_case().build());
    println!("to_camel_case(\"hello world\") => {:?}", Shift::string("hello world").to_camel_case().build());
    println!("to_snake_case(\"hello world\") => {:?}", Shift::string("hello world").to_snake_case().build());
    println!("to_kebab_case(\"helloWorld\") => {:?}", Shift::string("helloWorld").to_kebab_case().build());
    println!("to_train_case(\"helloWorld\") => {:?}", Shift::string("helloWorld").to_train_case().build());
    println!("to_constant_case(\"helloWorld\") => {:?}", Shift::string("helloWorld").to_constant_case().build());
    println!("to_pascal_case(\"hello world\") => {:?}", Shift::string("hello world").to_pascal_case().build());
    println!("to_dot_case(\"helloWorld\") => {:?}", Shift::string("helloWorld").to_dot_case().build());
    println!("to_path_case(\"HelloWorld\") => {:?}", Shift::string("HelloWorld").to_path_case().build());

    // ===== string::count =====
    println!("count(\"hello hello\", \"hello\") => {:?}", Shift::string("hello hello").count("hello"));
    println!("count_words(\"hello world foo\") => {:?}", Shift::string("hello world foo").count_words());
    println!("count_lines(\"a\\nb\\nc\") => {:?}", Shift::string("a\nb\nc").count_lines());
    println!("count_chars(\"hello\") => {:?}", Shift::string("hello").count_chars());
    println!("count_bytes(\"hello\") => {:?}", Shift::string("hello").count_bytes());
    println!("string_len(\"hello\") => {:?}", Shift::string("hello").len());
    println!("string_is_empty(\"\") => {:?}", Shift::string("").is_empty());
    println!("count_vowels(\"hello\") => {:?}", Shift::string("hello").count_vowels());
    println!("count_consonants(\"hello\") => {:?}", Shift::string("hello").count_consonants());
    println!("count_sentences(\"Hello. World!\") => {:?}", Shift::string("Hello. World!").count_sentences());
    println!("count_paragraphs(\"a\\n\\nb\\n\\nc\") => {:?}", Shift::string("a\n\nb\n\nc").count_paragraphs());
    println!("count_tabs(\"a\\tb\\tc\") => {:?}", Shift::string("a\tb\tc").count_tabs());
    println!("count_spaces(\"a b c\") => {:?}", Shift::string("a b c").count_spaces());
    println!("count_newlines(\"a\\nb\\nc\\n\") => {:?}", Shift::string("a\nb\nc\n").count_newlines());
    println!("count_uppercase(\"Hello World\") => {:?}", Shift::string("Hello World").count_uppercase());
    println!("count_lowercase(\"Hello World\") => {:?}", Shift::string("Hello World").count_lowercase());
    println!("count_digits(\"abc123def456\") => {:?}", Shift::string("abc123def456").count_digits());
    println!("count_letters(\"abc123\") => {:?}", Shift::string("abc123").count_letters());
    println!("count_special(\"hello!@#\") => {:?}", Shift::string("hello!@#").count_special());

    // ===== string::encode =====
    println!("to_hex(\"hello\") => {:?}", Shift::string("hello").to_hex().build());
    println!("from_hex(\"68656c6c6f\") => {:?}", Shift::string("68656c6c6f").from_hex().build());
    println!("rot13(\"hello\") => {:?}", Shift::string("hello").rot13().build());
    println!("rot47(\"Hello!\") => {:?}", Shift::string("Hello!").rot47().build());
    println!("to_binary(\"A\") => {:?}", Shift::string("A").to_binary().build());
    println!("from_binary(\"01000001\") => {:?}", Shift::string("01000001").from_binary().build());
    println!("to_morse(\"SOS\") => {:?}", Shift::string("SOS").to_morse().build());
    println!("from_morse(\"... --- ...\") => {:?}", Shift::string("... --- ...").from_morse().build());

    // ===== string::escape =====
    println!("url_encode(\"hello world\") => {:?}", Shift::string("hello world").url_encode().build());
    println!("url_decode(\"hello%20world\") => {:?}", Shift::string("hello%20world").url_decode().build());
    println!("html_escape(\"<tag>\\\"it's\\\"</tag>\") => {:?}", Shift::string("<tag>\"it's\"</tag>").html_escape().build());
    println!("html_unescape(\"&lt;tag&gt;\") => {:?}", Shift::string("&lt;tag&gt;").html_unescape().build());
    println!("escape_debug(\"hello\\nworld\") => {:?}", Shift::string("hello\nworld").escape_debug().build());
    println!("escape_default(\"hello\\tworld\") => {:?}", Shift::string("hello\tworld").escape_default().build());
    println!("escape_unicode(\"a\\u{{2665}}b\") => {:?}", Shift::string("a\u{2665}b").escape_unicode().build());
    println!("escape_json(\"hello\\n\\\"world\\\"\") => {:?}", Shift::string("hello\n\"world\"").escape_json().build());
    println!("escape_single_quotes(\"it's\") => {:?}", Shift::string("it's").escape_single_quotes().build());
    println!("escape_double_quotes(\"say \\\"hi\\\"\") => {:?}", Shift::string("say \"hi\"").escape_double_quotes().build());
    println!("escape_control(\"a\\x00b\") => {:?}", Shift::string("a\x00b").escape_control().build());
    println!("escape_all(\"a'b\\\"c\\nd\") => {:?}", Shift::string("a'b\"c\nd").escape_all().build());
    println!("unescape_all(\"a\\\\'b\\\\\\\"c\\\\nd\") => {:?}", Shift::string("a\\'b\\\"c\\nd").unescape_all().build());

    // ===== string::extract =====
    println!("before(\"hello world\", \" \") => {:?}", Shift::string("hello world").before(" ").build());
    println!("after(\"hello world\", \" \") => {:?}", Shift::string("hello world").after(" ").build());
    println!("before_last(\"a/b/c\", \"/\") => {:?}", Shift::string("a/b/c").before_last("/").build());
    println!("after_last(\"a/b/c\", \"/\") => {:?}", Shift::string("a/b/c").after_last("/").build());
    println!("between(\"x(hello)y\", \"(\", \")\") => {:?}", Shift::string("x(hello)y").between("(", ")").build());
    println!("nth_between(\"(a)(b)(c)\", \"(\", \")\", 2) => {:?}", Shift::string("(a)(b)(c)").nth_between("(", ")", 2).build());
    println!("partition(\"hello=world\", \"=\") => {:?}", Shift::string("hello=world").partition("="));
    println!("rpartition(\"a=b=c\", \"=\") => {:?}", Shift::string("a=b=c").rpartition("="));
    println!("extract_numbers(\"abc 123 def 45.6 ghi\") => {:?}", Shift::string("abc 123 def 45.6 ghi").extract_numbers());
    println!("extract_unique(\"a b a c b\") => {:?}", Shift::string("a b a c b").extract_unique());
    println!("extract_emails(\"contact user@example.com and admin@test.co.id\") => {:?}", Shift::string("contact user@example.com and admin@test.co.id").extract_emails());
    println!("extract_urls(\"visit https://example.com and http://test.org\") => {:?}", Shift::string("visit https://example.com and http://test.org").extract_urls());
    println!("extract_hashtags(\"#rust #programming lang\") => {:?}", Shift::string("#rust #programming lang").extract_hashtags());
    println!("extract_mentions(\"hello @user and @admin\") => {:?}", Shift::string("hello @user and @admin").extract_mentions());
    println!("extract_quoted(\"say \\\"hello\\\" and 'world'\") => {:?}", Shift::string("say \"hello\" and 'world'").extract_quoted());
    println!("grab(\"hello\", 1) => {:?}", Shift::string("hello").grab(1));

    // ===== string::find =====
    println!("find(\"hello world\", \"world\") => {:?}", Shift::string("hello world").find("world"));
    println!("find_all(\"a a a\", \"a\") => {:?}", Shift::string("a a a").find_all("a"));
    println!("find_nth(\"a a a\", \"a\", 2) => {:?}", Shift::string("a a a").find_nth("a", 2));
    println!("find_from_end(\"hello hello\", \"hello\") => {:?}", Shift::string("hello hello").find_from_end("hello"));
    println!("find_between(\"x(hello)y(world)z\", \"(\", \")\") => {:?}", Shift::string("x(hello)y(world)z").find_between("(", ")"));
    #[cfg(feature = "regex")]
    {
        println!("find_pattern(\"hello 123 world\", \"\\\\d+\") => {:?}", Shift::string("hello 123 world").find_pattern(r"\d+"));
        println!("find_all_pattern(\"a1 b2 c3\", \"\\\\d\") => {:?}", Shift::string("a1 b2 c3").find_all_pattern(r"\d"));
        println!("capture_groups(\"hello:world\", \"(\\\\w+):(\\\\w+)\") => {:?}", Shift::string("hello:world").capture_groups(r"(\w+):(\w+)"));
    }

    // ===== string::format =====
    println!("comma_separated(\"1000000\") => {:?}", Shift::string("1000000").comma_separated().build());
    println!("to_currency(\"5000\", \"$\") => {:?}", Shift::string("5000").to_currency("$").build());
    println!("to_percentage(\"0.5\", 1) => {:?}", Shift::string("0.5").to_percentage(1).build());
    println!("pluralize(\"city\") => {:?}", Shift::string("city").pluralize().build());
    println!("truncate_words(\"a b c d e\", 3) => {:?}", Shift::string("a b c d e").truncate_words(3).build());
    println!("wrap_each(\"ab\", \"(\", \")\") => {:?}", Shift::string("ab").wrap_each("(", ")").build());
    println!("prepend_each_line(\"a\\nb\", \"-\") => {:?}", Shift::string("a\nb").prepend_each_line("-").build());
    println!("append_each_line(\"a\\nb\", \"!\") => {:?}", Shift::string("a\nb").append_each_line("!").build());
    println!("to_spaced(\"abc\") => {:?}", Shift::string("abc").to_spaced().build());
    println!("to_delimited(\"abc\", \",\") => {:?}", Shift::string("abc").to_delimited(",").build());
    println!("indent_lines(\"a\\nb\", 2) => {:?}", Shift::string("a\nb").indent_lines(2).build());
    println!("add_line_numbers(\"a\\nb\\nc\", 1) => {:?}", Shift::string("a\nb\nc").add_line_numbers(1).build());

    // ===== string::index =====
    println!("index_of(\"hello world\", \"world\") => {:?}", Shift::string("hello world").index_of("world"));
    println!("last_index_of(\"hello hello\", \"hello\") => {:?}", Shift::string("hello hello").last_index_of("hello"));
    println!("nth_index_of(\"a a a\", \"a\", 2) => {:?}", Shift::string("a a a").nth_index_of("a", 2));
    println!("word_index(\"hello nama hello\", \"nama\") => {:?}", Shift::string("hello nama hello").word_index("nama"));
    println!("contains(\"hello world\", \"world\") => {:?}", Shift::string("hello world").contains("world"));
    println!("starts_with(\"hello world\", \"hello\") => {:?}", Shift::string("hello world").starts_with("hello"));
    println!("ends_with(\"hello world\", \"world\") => {:?}", Shift::string("hello world").ends_with("world"));
    println!("positions_of(\"a a a\", \"a\") => {:?}", Shift::string("a a a").positions_of("a"));
    println!("ranges_of(\"a a a\", \"a\") => {:?}", Shift::string("a a a").ranges_of("a"));
    println!("match_indices(\"aba\", \"a\") => {:?}", Shift::string("aba").match_indices("a"));

    // ===== string::mask =====
    println!("mask_all(\"hello\") => {:?}", Shift::string("hello").mask_all().build());
    println!("mask_from(\"hello\", 2) => {:?}", Shift::string("hello").mask_from(2).build());
    println!("mask_keep_start(\"hello\", 2) => {:?}", Shift::string("hello").mask_keep_start(2).build());
    println!("mask_keep_end(\"hello\", 2) => {:?}", Shift::string("hello").mask_keep_end(2).build());
    println!("mask_keep_both(\"hello\", 1, 1) => {:?}", Shift::string("hello").mask_keep_both(1, 1).build());
    println!("mask_email(\"user@example.com\") => {:?}", Shift::string("user@example.com").mask_email().build());
    println!("mask_phone(\"08123456789\") => {:?}", Shift::string("08123456789").mask_phone().build());

    // ===== string::matching =====
    println!("matches_any(\"hello world\", [\"hello\", \"x\"]) => {:?}", Shift::string("hello world").matches_any(&["hello", "x"]));
    println!("matches_all(\"hello world\", [\"hello\", \"world\"]) => {:?}", Shift::string("hello world").matches_all(&["hello", "world"]));
    println!("match_word(\"hello world\", \"hello\") => {:?}", Shift::string("hello world").match_word("hello"));
    println!("match_any_word(\"hello world\", [\"world\", \"x\"]) => {:?}", Shift::string("hello world").match_any_word(&["world", "x"]));
    println!("matches_glob(\"hello.rs\", \"*.rs\") => {:?}", Shift::string("hello.rs").matches_glob("*.rs"));
    println!("matches_wildcard(\"test.rs\", \"*.rs\") => {:?}", Shift::string("test.rs").matches_wildcard("*.rs"));
    println!("matches_none(\"hello world\", [\"x\", \"y\"]) => {:?}", Shift::string("hello world").matches_none(&["x", "y"]));
    println!("matches_exact(\"hello\", \"hello\") => {:?}", Shift::string("hello").matches_exact("hello"));
    println!("matches_all_words(\"hello world foo\", [\"hello\", \"world\"]) => {:?}", Shift::string("hello world foo").matches_all_words(&["hello", "world"]));
    println!("matches_any_prefix(\"hello world\", [\"he\", \"x\"]) => {:?}", Shift::string("hello world").matches_any_prefix(&["he", "x"]));
    #[cfg(feature = "regex")]
    {
        println!("matches_pattern(\"hello123\", \"^[a-z]+\\\\d+$\") => {:?}", Shift::string("hello123").matches_pattern(r"^[a-z]+\d+$"));
    }

    // ===== string::padding =====
    println!("pad_left(\"42\", 5, \"0\") => {:?}", Shift::string("42").pad_left(5, "0").build());
    println!("pad_right(\"42\", 5, \"0\") => {:?}", Shift::string("42").pad_right(5, "0").build());
    println!("pad_center(\"hi\", 5, \"-\") => {:?}", Shift::string("hi").pad_center(5, "-").build());
    println!("pad_zero(\"7\", 3) => {:?}", Shift::string("7").pad_zero(3).build());

    // ===== string::path =====
    println!("extension(\"file.rs\") => {:?}", Shift::string("file.rs").extension().build());
    println!("basename(\"/home/user/file.rs\") => {:?}", Shift::string("/home/user/file.rs").basename().build());
    println!("dirname(\"/home/user/file.rs\") => {:?}", Shift::string("/home/user/file.rs").dirname().build());
    println!("normalize_path(\"a\\\\b\\\\c\") => {:?}", Shift::string("a\\b\\c").normalize_path().build());
    println!("to_unix_path(\"a\\\\b\\\\c\") => {:?}", Shift::string("a\\b\\c").to_unix_path().build());
    println!("to_windows_path(\"a/b/c\") => {:?}", Shift::string("a/b/c").to_windows_path().build());

    // ===== string::random =====
    println!("random_alpha(10) => {:?} // RANDOM", ShiftString::random_alpha(10));
    println!("random_alphanumeric(15) => {:?} // RANDOM", ShiftString::random_alphanumeric(15));
    println!("random_numeric(8) => {:?} // RANDOM", ShiftString::random_numeric(8));
    println!("random_hex(6) => {:?} // RANDOM", ShiftString::random_hex(6));
    println!("random_upper(5) => {:?} // RANDOM", ShiftString::random_upper(5));
    println!("random_lower(5) => {:?} // RANDOM", ShiftString::random_lower(5));
    println!("random_special(5) => {:?} // RANDOM", ShiftString::random_special(5));
    println!("random_chars(10, \"ABC123\") => {:?} // RANDOM", ShiftString::random_chars(10, "ABC123"));

    // ===== string::replace =====
    println!("replace(\"hello world hello\", \"hello\", \"hi\") => {:?}", Shift::string("hello world hello").replace("hello", "hi").build());
    println!("replace_nth(\"a a a\", \"a\", \"b\", 2) => {:?}", Shift::string("a a a").replace_nth("a", "b", 2).build());
    println!("replace_from_end(\"hello nama hello\", \"hello\", \"anjay\") => {:?}", Shift::string("hello nama hello").replace_from_end("hello", "anjay").build());
    println!("replace_from_start(\"hello nama hello\", \"hello\", \"hai\") => {:?}", Shift::string("hello nama hello").replace_from_start("hello", "hai").build());
    println!("replace_group(\"hello nama hello\", 0, \"hai\") => {:?}", Shift::string("hello nama hello").replace_group(0, "hai").build());
    println!("replace_group_range(\"a b c d\", 1, 3, \"X\") => {:?}", Shift::string("a b c d").replace_group_range(1, 3, "X").build());
    println!("replace_between(\"hello [old] world\", \"[\", \"]\", \"new\") => {:?}", Shift::string("hello [old] world").replace_between("[", "]", "new").build());
    println!("replace_between_all(\"hello [a] [b] world\", \"[\", \"]\", \"X\") => {:?}", Shift::string("hello [a] [b] world").replace_between_all("[", "]", "X").build());
    #[cfg(feature = "regex")]
    {
        println!("replace_pattern(\"hello 123 world\", \"\\\\d+\", \"NUM\") => {:?}", Shift::string("hello 123 world").replace_pattern(r"\d+", "NUM").build());
    }
    println!("replace_all_before(\"hello world\", \"world\", \"hi \") => {:?}", Shift::string("hello world").replace_all_before("world", "hi ").build());
    println!("replace_all_after(\"hello world\", \"hello\", \"!!!\") => {:?}", Shift::string("hello world").replace_all_after("hello", "!!!").build());
    println!("replace_whitespace(\"a b c\", \"_\") => {:?}", Shift::string("a b c").replace_whitespace("_").build());
    println!("expand_tabs(\"a\\tb\", 4) => {:?}", Shift::string("a\tb").expand_tabs(4).build());
    println!("replace_newlines(\"a\\nb\\nc\", \", \") => {:?}", Shift::string("a\nb\nc").replace_newlines(", ").build());
    println!("remove_pattern(\"hello world hello\", \"hello\") => {:?}", Shift::string("hello world hello").remove_pattern("hello").build());
    println!("replace_range(\"hello\", 1, 4, \"XY\") => {:?}", Shift::string("hello").replace_range(1, 4, "XY").build());
    println!("replace_char_at(\"hello\", 1, 'a') => {:?}", Shift::string("hello").replace_char_at(1, 'a').build());
    println!("replace_digits(\"abc123def\", \"#\") => {:?}", Shift::string("abc123def").replace_digits("#").build());
    println!("replace_letters(\"abc123\", \"X\") => {:?}", Shift::string("abc123").replace_letters("X").build());
    #[cfg(feature = "regex")]
    {
        println!("replace_all_pattern(\"a1 b2 c3\", \"\\\\d\", \"X\") => {:?}", Shift::string("a1 b2 c3").replace_all_pattern(r"\d", "X").build());
    }

    // ===== string::similarity =====
    println!("levenshtein(\"kitten\", \"sitting\") => {:?}", Shift::string("kitten").levenshtein("sitting"));
    println!("hamming(\"abc\", \"abd\") => {:?}", Shift::string("abc").hamming("abd"));
    println!("damerau_levenshtein(\"ab\", \"ba\") => {:?}", Shift::string("ab").damerau_levenshtein("ba"));
    println!("jaro(\"martha\", \"marhta\") => {:?}", Shift::string("martha").jaro("marhta"));
    println!("jaro_winkler(\"martha\", \"marhta\") => {:?}", Shift::string("martha").jaro_winkler("marhta"));
    println!("sorensen_dice(\"hello\", \"hello\") => {:?}", Shift::string("hello").sorensen_dice("hello"));
    println!("cosine_similarity(\"hello\", \"hello\") => {:?}", Shift::string("hello").cosine_similarity("hello"));
    println!("jaccard(\"abc\", \"abd\") => {:?}", Shift::string("abc").jaccard("abd"));
    println!("overlap(\"abc\", \"abd\") => {:?}", Shift::string("abc").overlap("abd"));
    println!("tversky(\"abc\", \"abc\", 1.0, 1.0) => {:?}", Shift::string("abc").tversky("abc", 1.0, 1.0));
    println!("longest_common_prefix(\"abcdef\", \"abcxyz\") => {:?}", Shift::string("abcdef").longest_common_prefix("abcxyz"));
    println!("longest_common_suffix(\"abcdef\", \"xyzdef\") => {:?}", Shift::string("abcdef").longest_common_suffix("xyzdef"));
    println!("similar_words(\"hello world foo\", \"hello world bar\") => {:?}", Shift::string("hello world foo").similar_words("hello world bar"));
    println!("similarity(\"hello\", \"hallo\") => {:?}", Shift::string("hello").similarity("hallo"));
    println!("normalized_similarity(\"hello\", \"hallo\") => {:?}", Shift::string("hello").normalized_similarity("hallo"));
    println!("contains_any(\"hello world\", [\"hello\", \"x\"]) => {:?}", Shift::string("hello world").contains_any(&["hello", "x"]));
    println!("contains_all(\"hello world\", [\"hello\", \"world\"]) => {:?}", Shift::string("hello world").contains_all(&["hello", "world"]));

    // ===== string::split =====
    println!("split(\"a,b,c\", \",\") => {:?}", Shift::string("a,b,c").split(","));
    println!("split_n(\"a,b,c\", \",\", 2) => {:?}", Shift::string("a,b,c").split_n(",", 2));
    println!("split_groups(\"hello nama hello\") => {:?}", Shift::string("hello nama hello").split_groups());
    println!("lines(\"a\\nb\\nc\") => {:?}", Shift::string("a\nb\nc").lines());
    println!("chars(\"abc\") => {:?}", Shift::string("abc").chars());
    println!("split_sentences(\"Hello. World! Test?\") => {:?}", Shift::string("Hello. World! Test?").split_sentences());
    println!("split_paragraphs(\"a\\n\\nb\\n\\nc\") => {:?}", Shift::string("a\n\nb\n\nc").split_paragraphs());
    println!("split_camelcase(\"camelCase\") => {:?}", Shift::string("camelCase").split_camelcase());
    println!("split_inclusive(\"a,b,c\", \",\") => {:?}", Shift::string("a,b,c").split_inclusive(","));
    println!("rsplit(\"a,b,c\", \",\") => {:?}", Shift::string("a,b,c").rsplit(","));
    println!("rsplit_n(\"a,b,c\", \",\", 2) => {:?}", Shift::string("a,b,c").rsplit_n(",", 2));
    println!("split_once(\"a=b=c\", \"=\") => {:?}", Shift::string("a=b=c").split_once("="));
    println!("rsplit_once(\"a=b=c\", \"=\") => {:?}", Shift::string("a=b=c").rsplit_once("="));
    println!("split_words(\"hello world foo\") => {:?}", Shift::string("hello world foo").split_words());

    // ===== string::surround =====
    println!("surround(\"hello\", \"<\", \">\") => {:?}", Shift::string("hello").surround("<", ">").build());
    println!("enclose(\"hello\", \"(\", \")\") => {:?}", Shift::string("hello").enclose("(", ")").build());
    println!("quote(\"hello\") => {:?}", Shift::string("hello").quote().build());
    println!("double_quote(\"hello\") => {:?}", Shift::string("hello").double_quote().build());
    println!("backtick(\"hello\") => {:?}", Shift::string("hello").backtick().build());
    println!("wrap_in_brackets(\"hello\") => {:?}", Shift::string("hello").wrap_in_brackets().build());
    println!("wrap_in_parentheses(\"hello\") => {:?}", Shift::string("hello").wrap_in_parentheses().build());
    println!("wrap_in_braces(\"hello\") => {:?}", Shift::string("hello").wrap_in_braces().build());
    println!("wrap_in_angles(\"hello\") => {:?}", Shift::string("hello").wrap_in_angles().build());
    println!("strip_enclosure(\"<hello>\", \"<\", \">\") => {:?}", Shift::string("<hello>").strip_enclosure("<", ">").build());
    println!("unwrap_brackets(\"[hello]\") => {:?}", Shift::string("[hello]").unwrap_brackets().build());
    println!("unwrap_parentheses(\"(hello)\") => {:?}", Shift::string("(hello)").unwrap_parentheses().build());
    println!("unwrap_braces(\"{{hello}}\") => {:?}", Shift::string("{hello}").unwrap_braces().build());
    println!("unwrap_angles(\"<hello>\") => {:?}", Shift::string("<hello>").unwrap_angles().build());
    println!("unwrap_quotes(\"\\\"hello\\\"\") => {:?}", Shift::string("\"hello\"").unwrap_quotes().build());

    // ===== string::transform =====
    println!("reverse(\"hello\") => {:?}", Shift::string("hello").reverse().build());
    println!("repeat(\"ab\", 3) => {:?}", Shift::string("ab").repeat(3).build());
    println!("insert(\"hello\", 2, \"XY\") => {:?}", Shift::string("hello").insert(2, "XY").build());
    println!("remove(\"hello\", 1, 4) => {:?}", Shift::string("hello").remove(1, 4).build());
    println!("truncate(\"hello world\", 5) => {:?}", Shift::string("hello world").truncate(5).build());
    println!("chop(\"hello\", 2) => {:?}", Shift::string("hello").chop(2).build());
    println!("extract(\"hello\", 1, 4) => {:?}", Shift::string("hello").extract(1, 4).build());
    println!("collapse_spaces(\"hello   world  foo\") => {:?}", Shift::string("hello   world  foo").collapse_spaces().build());
    println!("remove_whitespace(\"h e l l o\") => {:?}", Shift::string("h e l l o").remove_whitespace().build());
    println!("sort_chars(\"cba\") => {:?}", Shift::string("cba").sort_chars().build());
    println!("unique_chars(\"hello\") => {:?}", Shift::string("hello").unique_chars().build());
    println!("ellipsis(\"hello world\", 8) => {:?}", Shift::string("hello world").ellipsis(8).build());
    println!("remove_non_alphanumeric(\"hello! world?\") => {:?}", Shift::string("hello! world?").remove_non_alphanumeric().build());
    println!("remove_non_numeric(\"abc123def456\") => {:?}", Shift::string("abc123def456").remove_non_numeric().build());
    println!("replace_non_alphanumeric(\"a!b@c\", \"_\") => {:?}", Shift::string("a!b@c").replace_non_alphanumeric("_").build());
    println!("shuffle(\"abc\") => {:?}", Shift::string("abc").shuffle().build());
    println!("take(\"hello world\", 5) => {:?}", Shift::string("hello world").take(5).build());
    println!("take_last(\"hello world\", 5) => {:?}", Shift::string("hello world").take_last(5).build());
    println!("drop(\"hello\", 2) => {:?}", Shift::string("hello").drop(2).build());
    println!("drop_last(\"hello\", 2) => {:?}", Shift::string("hello").drop_last(2).build());
    println!("fill(\"hello\", '*') => {:?}", Shift::string("hello").fill('*').build());
    println!("set_char_at(\"hello\", 1, 'a') => {:?}", Shift::string("hello").set_char_at(1, 'a').build());
    println!("splice(\"hello\", 1, 4, \"XY\") => {:?}", Shift::string("hello").splice(1, 4, "XY").build());

    // ===== string::trim =====
    println!("trim(\"  hello  \") => {:?}", Shift::string("  hello  ").trim().build());
    println!("trim_start(\"  hello\") => {:?}", Shift::string("  hello").trim_start().build());
    println!("trim_end(\"hello  \") => {:?}", Shift::string("hello  ").trim_end().build());
    println!("trim_chars(\"...hello...\", \".\") => {:?}", Shift::string("...hello...").trim_chars(".").build());
    println!("trim_start_chars(\"...hello\", \".\") => {:?}", Shift::string("...hello").trim_start_chars(".").build());
    println!("trim_end_chars(\"hello...\", \".\") => {:?}", Shift::string("hello...").trim_end_chars(".").build());
    println!("trim_matches(\"__hello__\", |c| c == '_') => {:?}", Shift::string("__hello__").trim_matches(|c| c == '_').build());
    println!("strip_prefix(\"hello world\", \"hello \") => {:?}", Shift::string("hello world").strip_prefix("hello ").build());
    println!("strip_suffix(\"hello.txt\", \".txt\") => {:?}", Shift::string("hello.txt").strip_suffix(".txt").build());
    println!("ensure_prefix(\"world\", \"hello \") => {:?}", Shift::string("world").ensure_prefix("hello ").build());
    println!("ensure_suffix(\"hello\", \".txt\") => {:?}", Shift::string("hello").ensure_suffix(".txt").build());
    println!("replace_prefix(\"Mr. Smith\", \"Mr.\", \"Ms.\") => {:?}", Shift::string("Mr. Smith").replace_prefix("Mr.", "Ms.").build());
    println!("replace_suffix(\"hello.txt\", \".txt\", \".rs\") => {:?}", Shift::string("hello.txt").replace_suffix(".txt", ".rs").build());

    // ===== string::validate =====
    println!("is_alpha(\"hello\") => {:?}", Shift::string("hello").is_alpha());
    println!("is_numeric(\"123\") => {:?}", Shift::string("123").is_numeric());
    println!("is_alphanumeric(\"abc123\") => {:?}", Shift::string("abc123").is_alphanumeric());
    println!("is_uppercase(\"HELLO\") => {:?}", Shift::string("HELLO").is_uppercase());
    println!("is_lowercase(\"hello\") => {:?}", Shift::string("hello").is_lowercase());
    println!("is_whitespace(\"   \") => {:?}", Shift::string("   ").is_whitespace());
    println!("is_palindrome(\"radar\") => {:?}", Shift::string("radar").is_palindrome());
    println!("has_upper(\"Hello\") => {:?}", Shift::string("Hello").has_upper());
    println!("has_lower(\"Hello\") => {:?}", Shift::string("Hello").has_lower());
    println!("has_digit(\"abc123\") => {:?}", Shift::string("abc123").has_digit());
    println!("has_whitespace(\"a b\") => {:?}", Shift::string("a b").has_whitespace());
    println!("has_special(\"hello!\") => {:?}", Shift::string("hello!").has_special());
    println!("is_ascii(\"hello\") => {:?}", Shift::string("hello").is_ascii());
    println!("is_title_case(\"Hello World\") => {:?}", Shift::string("Hello World").is_title_case());
    println!("is_sentence(\"Hello world.\") => {:?}", Shift::string("Hello world.").is_sentence());
    println!("is_hex(\"A1B2\") => {:?}", Shift::string("A1B2").is_hex());
    println!("is_email(\"user@example.com\") => {:?}", Shift::string("user@example.com").is_email());
    println!("is_url(\"https://example.com\") => {:?}", Shift::string("https://example.com").is_url());
    println!("is_json(\"{{\"key\": \"value\"}}\") => {:?}", Shift::string("{\"key\": \"value\"}").is_json());
    println!("is_base64(\"SGVsbG8=\") => {:?}", Shift::string("SGVsbG8=").is_base64());
    println!("has_tabs(\"a\\tb\") => {:?}", Shift::string("a\tb").has_tabs());
    println!("has_newlines(\"a\\nb\") => {:?}", Shift::string("a\nb").has_newlines());

    // ===== string::wrap =====
    println!("word_wrap(\"hello world foo bar\", 10) => {:?}", Shift::string("hello world foo bar").word_wrap(10).build());
    println!("indent(\"hello\\nworld\", 2) => {:?}", Shift::string("hello\nworld").indent(2).build());
    println!("dedent(\"  hello\\n  world\") => {:?}", Shift::string("  hello\n  world").dedent().build());
    println!("align_left(\"hi\", 5, \".\") => {:?}", Shift::string("hi").align_left(5, ".").build());
    println!("align_right(\"hi\", 5, \".\") => {:?}", Shift::string("hi").align_right(5, ".").build());
    println!("align_center(\"hi\", 5, \".\") => {:?}", Shift::string("hi").align_center(5, ".").build());

    // ===== array::construct =====
    println!("from_single(7) => {:?}", ShiftArray::from_single(7));
    println!("from_repeat(3, 4) => {:?}", ShiftArray::from_repeat(3, 4));
    println!("from_fn(5, |i| i as i32 * 2) => {:?}", ShiftArray::from_fn(5, |i| i as i32 * 2));
    println!("from_range(1, 5) => {:?}", ShiftArray::<i64>::from_range(1, 5));
    println!("range_step(0, 10, 3) => {:?}", ShiftArray::<i64>::range_step(0, 10, 3));
    println!("zeros(3) => {:?}", ShiftArray::<i64>::zeros(3));
    println!("ones(3) => {:?}", ShiftArray::<i64>::ones(3));
    println!("flatten([[1,2],[3],[4,5]]) => {:?}", Shift::array(vec![vec![1, 2], vec![3], vec![4, 5]]).flatten());
    println!("zip_with([1,2,3], [4,5,6]) => {:?}", Shift::array(vec![1, 2, 3]).zip_with(vec![4, 5, 6]));
    println!("repeat([1,2], 2) => {:?}", Shift::array(vec![1, 2]).repeat(2));
    println!("cycle([1,2], 2) => {:?}", Shift::array(vec![1, 2]).cycle(2));
    println!("chunk([1,2,3,4,5], 2) => {:?}", Shift::array(vec![1, 2, 3, 4, 5]).chunk(2));
    println!("windows([1,2,3,4], 2) => {:?}", Shift::array(vec![1, 2, 3, 4]).windows(2));
    println!("partition_by([1,2,3,4,5], |x| x % 2 == 0) => {:?}", Shift::array(vec![1, 2, 3, 4, 5]).partition_by(|x| x % 2 == 0));
    println!("take([1,2,3,4,5], 2) => {:?}", Shift::array(vec![1, 2, 3, 4, 5]).take(2));
    println!("skip([1,2,3,4,5], 2) => {:?}", Shift::array(vec![1, 2, 3, 4, 5]).skip(2));
    println!("take_last([1,2,3,4,5], 2) => {:?}", Shift::array(vec![1, 2, 3, 4, 5]).take_last(2));
    println!("skip_last([1,2,3,4,5], 2) => {:?}", Shift::array(vec![1, 2, 3, 4, 5]).skip_last(2));
    println!("resize_to([1,2,3], 5, 0) => {:?}", Shift::array(vec![1, 2, 3]).resize_to(5, 0));
    println!("interleave([1,3,5], [2,4,6]) => {:?}", Shift::array(vec![1, 3, 5]).interleave(vec![2, 4, 6]));
    println!("prepend([2,3], 1) => {:?}", Shift::array(vec![2, 3]).prepend(1));
    println!("append_item([2,3], 4) => {:?}", Shift::array(vec![2, 3]).append_item(4));
    println!("reversed([1,2,3,4]) => {:?}", Shift::array(vec![1, 2, 3, 4]).reversed());
    println!("step_by([1,2,3,4], 2) => {:?}", Shift::array(vec![1, 2, 3, 4]).step_by(2));

    // ===== array::stats =====
    println!("sum([1,2,3,4]) => {:?}", Shift::array(vec![1, 2, 3, 4]).sum());
    println!("product([1,2,3,4]) => {:?}", Shift::array(vec![1, 2, 3, 4]).product());
    println!("mean([1,2,3,4]) => {:?}", Shift::array(vec![1, 2, 3, 4]).mean());
    println!("variance([2,4,4,4,5,5,7,9]) => {:?}", Shift::array(vec![2, 4, 4, 4, 5, 5, 7, 9]).variance());
    println!("sample_variance([2,4,4,4,5,5,7,9]) => {:?}", Shift::array(vec![2, 4, 4, 4, 5, 5, 7, 9]).sample_variance());
    println!("stddev([2,4,4,4,5,5,7,9]) => {:?}", Shift::array(vec![2, 4, 4, 4, 5, 5, 7, 9]).stddev());
    println!("sample_stddev([2,4,4,4,5,5,7,9]) => {:?}", Shift::array(vec![2, 4, 4, 4, 5, 5, 7, 9]).sample_stddev());
    println!("geometric_mean([1,4]) => {:?}", Shift::array(vec![1, 4]).geometric_mean());
    println!("harmonic_mean([1,4]) => {:?}", Shift::array(vec![1, 4]).harmonic_mean());
    println!("zscores([1,2,3,4]) => {:?}", Shift::array(vec![1, 2, 3, 4]).zscores());
    println!("standardize([1,2,3,4]) => {:?}", Shift::array(vec![1, 2, 3, 4]).standardize());
    println!("normalize([1,2,3,4]) => {:?}", Shift::array(vec![1, 2, 3, 4]).normalize());
    println!("abs_all([-2,3]) => {:?}", Shift::array(vec![-2, 3]).abs_all());
    println!("squared_all([-2,3]) => {:?}", Shift::array(vec![-2, 3]).squared_all());
    println!("weighted_mean([10,20,30], [1,1,2]) => {:?}", Shift::array(vec![10, 20, 30]).weighted_mean(&[1.0, 1.0, 2.0]));
    println!("zscore_of([1,2,3,4], 2.5) => {:?}", Shift::array(vec![1, 2, 3, 4]).zscore_of(2.5));
    println!("percentile([1,2,3,4], 50.0) => {:?}", Shift::array(vec![1, 2, 3, 4]).percentile(50.0));
    println!("quartiles([1,2,3,4]) => {:?}", Shift::array(vec![1, 2, 3, 4]).quartiles());
    println!("median([1,2,3,4]) => {:?}", Shift::array(vec![1, 2, 3, 4]).median());
    println!("skewness([1,1,2,2,3,3,4,4]) => {:?}", Shift::array(vec![1, 1, 2, 2, 3, 3, 4, 4]).skewness());
    println!("kurtosis([1,1,2,2,3,3,4,4]) => {:?}", Shift::array(vec![1, 1, 2, 2, 3, 3, 4, 4]).kurtosis());
    println!("mad([1,1,2,2,3,3,4,4]) => {:?}", Shift::array(vec![1, 1, 2, 2, 3, 3, 4, 4]).mad());
    println!("min([3,1,4,1,5]) => {:?}", Shift::array(vec![3, 1, 4, 1, 5]).min());
    println!("max([3,1,4,1,5]) => {:?}", Shift::array(vec![3, 1, 4, 1, 5]).max());
    println!("minmax([3,1,4,1,5]) => {:?}", Shift::array(vec![3, 1, 4, 1, 5]).minmax());
    println!("clamp_all([1,5,10,20], 5, 10) => {:?}", Shift::array(vec![1, 5, 10, 20]).clamp_all(5, 10));
    println!("range([1,2,3,10]) => {:?}", Shift::array(vec![1, 2, 3, 10]).range());
    println!("midrange([1,2,3,10]) => {:?}", Shift::array(vec![1, 2, 3, 10]).midrange());
    println!("mode([1,2,2,3,3,3,4]) => {:?}", Shift::array(vec![1, 2, 2, 3, 3, 3, 4]).mode());

    // ===== array::frequency =====
    println!("frequencies([\"a\",\"b\",\"a\",\"c\",\"b\",\"b\"]) => {:?}", Shift::array(vec!["a", "b", "a", "c", "b", "b"]).frequencies());
    println!("frequency_of([1,2,2,2,3], &2) => {:?}", Shift::array(vec![1, 2, 2, 2, 3]).frequency_of(&2));
    println!("most_common([1,2,2,3,3,3], 2) => {:?}", Shift::array(vec![1, 2, 2, 3, 3, 3]).most_common(2));
    println!("least_common([1,2,2,3,3,3], 1) => {:?}", Shift::array(vec![1, 2, 2, 3, 3, 3]).least_common(1));
    println!("top_n([1,2,2,3,3,3], 2) => {:?}", Shift::array(vec![1, 2, 2, 3, 3, 3]).top_n(2));
    println!("bottom_n([1,2,2,3,3,3], 1) => {:?}", Shift::array(vec![1, 2, 2, 3, 3, 3]).bottom_n(1));
    println!("rank_by_frequency([1,2,2,3]) => {:?}", Shift::array(vec![1, 2, 2, 3]).rank_by_frequency());
    println!("distinct_count([1,1,2,3,3,3]) => {:?}", Shift::array(vec![1, 1, 2, 3, 3, 3]).distinct_count());
    println!("proportions([1,1,2]) => {:?}", Shift::array(vec![1, 1, 2]).proportions());
    println!("groups([1,1,2,2,2,3]) => {:?}", Shift::array(vec![1, 1, 2, 2, 2, 3]).groups());
    println!("runs([1,1,2,2,2,3]) => {:?}", Shift::array(vec![1, 1, 2, 2, 2, 3]).runs());

    // ===== array::set =====
    println!("unique([1,2,2,3,1,3]) => {:?}", Shift::array(vec![1, 2, 2, 3, 1, 3]).unique());
    println!("dedup([1,1,2,2,2,1]) => {:?}", Shift::array(vec![1, 1, 2, 2, 2, 1]).dedup());
    println!("duplicates([1,2,2,3,3,3]) => {:?}", Shift::array(vec![1, 2, 2, 3, 3, 3]).duplicates());
    println!("unique_count([1,1,2,3,3]) => {:?}", Shift::array(vec![1, 1, 2, 3, 3]).unique_count());
    println!("contains([1,2,3], &2) => {:?}", Shift::array(vec![1, 2, 3]).contains(&2));
    println!("contains_any([1,2,3], [8,3]) => {:?}", Shift::array(vec![1, 2, 3]).contains_any(&[8, 3]));
    println!("contains_all([1,2,3], [1,3]) => {:?}", Shift::array(vec![1, 2, 3]).contains_all(&[1, 3]));
    println!("contains_none([1,2,3], [7,8]) => {:?}", Shift::array(vec![1, 2, 3]).contains_none(&[7, 8]));
    println!("union([1,2,3], [3,4,5]) => {:?}", Shift::array(vec![1, 2, 3]).union(&[3, 4, 5]));
    println!("intersection([1,2,3,4], [2,4,6]) => {:?}", Shift::array(vec![1, 2, 3, 4]).intersection(&[2, 4, 6]));
    println!("difference([1,2,3,4], [2,4]) => {:?}", Shift::array(vec![1, 2, 3, 4]).difference(&[2, 4]));
    println!("symmetric_difference([1,2,3], [3,4,5]) => {:?}", Shift::array(vec![1, 2, 3]).symmetric_difference(&[3, 4, 5]));
    println!("xor([1,2,3], [3,4,5]) => {:?}", Shift::array(vec![1, 2, 3]).xor(&[3, 4, 5]));
    println!("is_subset([1,2,3], [1,2,3,4]) => {:?}", Shift::array(vec![1, 2, 3]).is_subset(&[1, 2, 3, 4]));
    println!("is_superset([1,2,3], [2]) => {:?}", Shift::array(vec![1, 2, 3]).is_superset(&[2]));
    println!("is_disjoint([1,2], [3,4]) => {:?}", Shift::array(vec![1, 2]).is_disjoint(&[3, 4]));
    println!("common_count([1,2,2,3], [2,3,3,9]) => {:?}", Shift::array(vec![1, 2, 2, 3]).common_count(&[2, 3, 3, 9]));
    println!("missing([1,2], [2,3,4]) => {:?}", Shift::array(vec![1, 2]).missing(&[2, 3, 4]));

    // ===== array::search =====
    println!("index_of([1,2,3,2], &2) => {:?}", Shift::array(vec![1, 2, 3, 2]).index_of(&2));
    println!("last_index_of([1,2,3,2], &2) => {:?}", Shift::array(vec![1, 2, 3, 2]).last_index_of(&2));
    println!("positions_of([\"a\",\"b\",\"a\",\"c\",\"a\"], &\"a\") => {:?}", Shift::array(vec!["a", "b", "a", "c", "a"]).positions_of(&"a"));
    println!("count_of([\"a\",\"b\",\"a\",\"c\",\"a\"], &\"a\") => {:?}", Shift::array(vec!["a", "b", "a", "c", "a"]).count_of(&"a"));
    println!("find_any([1,2,3,4], [8,3]) => {:?}", Shift::array(vec![1, 2, 3, 4]).find_any(&[8, 3]));
    println!("adjacent_find([1,2,2,3]) => {:?}", Shift::array(vec![1, 2, 2, 3]).adjacent_find());
    println!("is_palindrome([1,2,3,2,1]) => {:?}", Shift::array(vec![1, 2, 3, 2, 1]).is_palindrome());
    println!("is_subsequence([1,2,3,4,5], [1,3,5]) => {:?}", Shift::array(vec![1, 2, 3, 4, 5]).is_subsequence(&[1, 3, 5]));
    println!("index_of_subsequence([1,2,3,4,1,2], [1,2]) => {:?}", Shift::array(vec![1, 2, 3, 4, 1, 2]).index_of_subsequence(&[1, 2]));
    println!("count_equals([1,2,3,4], [1,9,3,9]) => {:?}", Shift::array(vec![1, 2, 3, 4]).count_equals(&[1, 9, 3, 9]));
    println!("starts_with_slice([1,2,3,4], [1,2]) => {:?}", Shift::array(vec![1, 2, 3, 4]).starts_with_slice(&[1, 2]));
    println!("ends_with_slice([1,2,3,4], [3,4]) => {:?}", Shift::array(vec![1, 2, 3, 4]).ends_with_slice(&[3, 4]));
    println!("any([1,3,5,7], |x| *x > 6) => {:?}", Shift::array(vec![1, 3, 5, 7]).any(|x| *x > 6));
    println!("all([1,3,5,7], |x| *x % 2 == 1) => {:?}", Shift::array(vec![1, 3, 5, 7]).all(|x| *x % 2 == 1));
    println!("none([1,3,5,7], |x| *x == 2) => {:?}", Shift::array(vec![1, 3, 5, 7]).none(|x| *x == 2));
    println!("find_by([1,3,5,7], |x| *x > 4) => {:?}", Shift::array(vec![1, 3, 5, 7]).find_by(|x| *x > 4));
    println!("rfind_by([1,3,5,7], |x| *x > 4) => {:?}", Shift::array(vec![1, 3, 5, 7]).rfind_by(|x| *x > 4));
    println!("find_all_by([1,3,5,7], |x| *x > 4) => {:?}", Shift::array(vec![1, 3, 5, 7]).find_all_by(|x| *x > 4));
    println!("sorted([3,1,2]) => {:?}", Shift::array(vec![3, 1, 2]).sorted());
    println!("sorted_desc([3,1,2]) => {:?}", Shift::array(vec![3, 1, 2]).sorted_desc());
    println!("binary_search([1,3,5,7,9], &5) => {:?}", Shift::array(vec![1, 3, 5, 7, 9]).binary_search(&5));

    // ===== array::position =====
    println!("nth_index([\"x\",\"y\",\"x\",\"y\",\"x\"], &\"x\", 1) => {:?}", Shift::array(vec!["x", "y", "x", "y", "x"]).nth_index(&"x", 1));
    println!("index_ranges([1,1,2,2,2,3]) => {:?}", Shift::array(vec![1, 1, 2, 2, 2, 3]).index_ranges());
    println!("position_min([3,1,4,1,5]) => {:?}", Shift::array(vec![3, 1, 4, 1, 5]).position_min());
    println!("position_max([3,1,4,1,5]) => {:?}", Shift::array(vec![3, 1, 4, 1, 5]).position_max());
    println!("position_minmax([3,1,4,1,5]) => {:?}", Shift::array(vec![3, 1, 4, 1, 5]).position_minmax());
    println!("positions_of_min([2,1,3,1]) => {:?}", Shift::array(vec![2, 1, 3, 1]).positions_of_min());
    println!("positions_of_max([2,1,3,1]) => {:?}", Shift::array(vec![2, 1, 3, 1]).positions_of_max());
    println!("extremes([3,1,4,1,5]) => {:?}", Shift::array(vec![3, 1, 4, 1, 5]).extremes());
    println!("position_nearest([10,20,30,40], 25.0) => {:?}", Shift::array(vec![10, 20, 30, 40]).position_nearest(25.0));
    println!("position_farthest([10,20,30,40], 25.0) => {:?}", Shift::array(vec![10, 20, 30, 40]).position_farthest(25.0));

    // ===== array::random =====
    {
        let a = Shift::array(vec![1, 2, 3, 4, 5]);
        println!("random_index([1,2,3,4,5]) => {:?} // RANDOM", a.random_index());
        println!("pick([1,2,3,4,5]) => {:?} // RANDOM", a.pick());
        println!("pick_n([1,2,3], 5) => {:?} // RANDOM", Shift::array(vec![1, 2, 3]).pick_n(5));
        println!("sample([1,2,3,4,5], 3) => {:?} // RANDOM", a.sample(3));
        println!("sample_reservoir([1,2,3,4,5], 3) => {:?} // RANDOM", a.sample_reservoir(3));
        println!("shuffle([1,2,3,4,5]) => {:?} // RANDOM", a.shuffle());
        println!("random_permutation([1,2,3,4,5]) => {:?} // RANDOM", a.random_permutation());
        println!("random_subset([1,2,3,4,5], 3) => {:?} // RANDOM", a.random_subset(3));
        println!("random_chunk([1,2,3,4,5], 2) => {:?} // RANDOM", a.random_chunk(2));
        println!("rotate_random([1,2,3,4,5]) => {:?} // RANDOM", a.rotate_random());
        println!("weighted_pick([\"low\",\"high\"], [1.0, 99.0]) => {:?} // RANDOM", Shift::array(vec!["low", "high"]).weighted_pick(&[1.0, 99.0]));
        println!("weighted_sample([\"low\",\"high\"], [1.0, 99.0], 3) => {:?} // RANDOM", Shift::array(vec!["low", "high"]).weighted_sample(&[1.0, 99.0], 3));
    }
    let mut sa = Shift::array(vec![1, 2, 3, 4, 5]);
    sa.shuffle_in_place();
    println!("shuffle_in_place([1,2,3,4,5]) => {:?} // RANDOM", sa.as_slice());

    // ===== array::string_vec =====
    println!("join([1,2,3], \"-\") => {:?}", Shift::array(vec![1, 2, 3]).join("-"));
    println!("concat([1,2,3]) => {:?}", Shift::array(vec![1, 2, 3]).concat());
    println!("csv([1,2,3]) => {:?}", Shift::array(vec![1, 2, 3]).csv());
    println!("tsv([1,2,3]) => {:?}", Shift::array(vec![1, 2, 3]).tsv());
    println!("lines([\"a\",\"b\"]) => {:?}", Shift::array(vec!["a", "b"]).lines());
    println!("comma_separated([1,2,3]) => {:?}", Shift::array(vec![1, 2, 3]).comma_separated());
    println!("pipe([1,2,3]) => {:?}", Shift::array(vec![1, 2, 3]).pipe());
    println!("bullet_list([\"x\",\"y\"]) => {:?}", Shift::array(vec![String::from("x"), String::from("y")]).bullet_list());
    println!("numbered_list([\"x\",\"y\"]) => {:?}", Shift::array(vec![String::from("x"), String::from("y")]).numbered_list());
    println!("prefix_all([\"a\",\"b\"], \">\") => {:?}", Shift::array(vec![String::from("a"), String::from("b")]).prefix_all(">"));
    println!("suffix_all([\"a\",\"b\"], \"!\") => {:?}", Shift::array(vec![String::from("a"), String::from("b")]).suffix_all("!"));
    println!("wrap_all([\"a\",\"b\"], \"(\", \")\") => {:?}", Shift::array(vec![String::from("a"), String::from("b")]).wrap_all("(", ")"));
    println!("upper_all([\"aB\",\"Cd\"]) => {:?}", Shift::array(vec![String::from("aB"), String::from("Cd")]).upper_all());
    println!("lower_all([\"aB\",\"Cd\"]) => {:?}", Shift::array(vec![String::from("aB"), String::from("Cd")]).lower_all());
    println!("trim_all([\" hi \",\" yo \"]) => {:?}", Shift::array(vec![String::from(" hi "), String::from(" yo ")]).trim_all());
    println!("strip_all([\"a-b\",\"b-c\"], \"-\") => {:?}", Shift::array(vec![String::from("a-b"), String::from("b-c")]).strip_all("-"));
    println!("replace_all([\"a-b\",\"b-c\"], \"b\", \"X\") => {:?}", Shift::array(vec![String::from("a-b"), String::from("b-c")]).replace_all("b", "X"));
    println!("longest([\"tiny\",\"longer\"]) => {:?}", Shift::array(vec![String::from("tiny"), String::from("longer")]).longest());
    println!("shortest([\"tiny\",\"longer\"]) => {:?}", Shift::array(vec![String::from("tiny"), String::from("longer")]).shortest());
    println!("total_len([\"tiny\",\"longer\"]) => {:?}", Shift::array(vec![String::from("tiny"), String::from("longer")]).total_len());
    println!("average_len([\"tiny\",\"longer\"]) => {:?}", Shift::array(vec![String::from("tiny"), String::from("longer")]).average_len());
    println!("sort_by_len([\"bb\",\"a\",\"ccc\"]) => {:?}", Shift::array(vec![String::from("bb"), String::from("a"), String::from("ccc")]).sort_by_len());
    println!("sort_alpha([\"bb\",\"a\",\"ccc\"]) => {:?}", Shift::array(vec![String::from("bb"), String::from("a"), String::from("ccc")]).sort_alpha());
    println!("contains_substr([\"hello\",\"help\",\"world\"], \"hel\") => {:?}", Shift::array(vec![String::from("hello"), String::from("help"), String::from("world")]).contains_substr("hel"));
    println!("starts_with_all([\"hello\",\"help\",\"world\"], \"he\") => {:?}", Shift::array(vec![String::from("hello"), String::from("help"), String::from("world")]).starts_with_all("he"));
    println!("ends_with_all([\"hello\",\"help\",\"world\"], \"ld\") => {:?}", Shift::array(vec![String::from("hello"), String::from("help"), String::from("world")]).ends_with_all("ld"));
    println!("sentence_case_all([\"aB\",\"Cd\"]) => {:?}", Shift::array(vec![String::from("aB"), String::from("Cd")]).sentence_case_all());
    println!("numbered([\"x\",\"y\"]) => {:?}", Shift::array(vec![String::from("x"), String::from("y")]).numbered());
    println!("join_pairs([\"a\",\"b\"], [\"1\",\"2\"], \"=\") => {:?}", Shift::array(vec![String::from("a"), String::from("b")]).join_pairs(&Shift::array(vec![String::from("1"), String::from("2")]), "="));
}

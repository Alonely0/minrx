use minrx::{BuildError, Match, MatchOptions, Regex, RegexBuilder, RegexError};

#[test]
fn test_simple_literal_match() {
    let re = Regex::new("abc").unwrap();
    assert!(re.is_match("xxabcxx").unwrap());
}

#[test]
fn test_simple_literal_no_match() {
    let re = Regex::new("abc").unwrap();
    assert!(!re.is_match("xxabxx").unwrap());
}

#[test]
fn test_case_sensitive_default() {
    let re = Regex::new("abc").unwrap();
    assert!(!re.is_match("ABC").unwrap());
}

#[test]
fn test_captures_whole_match() {
    let re = Regex::new("a+b").unwrap();
    let expected = Some(Match { start: 2, end: 6 });
    let matches = re.captures("xxaaab").unwrap().unwrap();
    assert_eq!(matches[0], expected);
}

#[test]
fn test_captures_no_match_returns_none() {
    let re = Regex::new("xyz").unwrap();
    let result = re.captures("abc").unwrap();
    assert_eq!(result, None);
}

#[test]
fn test_is_match_no_match() {
    let re = Regex::new("xyz").unwrap();
    assert!(!re.is_match("abc").unwrap());
}

#[test]
fn test_capture_count_no_groups() {
    let re = Regex::new("abc").unwrap();
    assert_eq!(re.capture_len(), 0);
}

#[test]
fn test_capture_count_multiple_groups() {
    let re = Regex::new("(a+)(b+)(c+)").unwrap();
    assert_eq!(re.capture_len(), 3);
}

#[test]
fn test_capture_groups_positions() {
    let re = Regex::new("(a+)(b+)").unwrap();
    let matches = re.captures("aaabbb").unwrap().unwrap();
    assert_eq!(matches.len(), 3);
    assert_eq!(matches[0], Some(Match { start: 0, end: 6 }));
    assert_eq!(matches[1], Some(Match { start: 0, end: 3 }));
    assert_eq!(matches[2], Some(Match { start: 3, end: 6 }));
}

#[test]
fn test_nested_groups() {
    let re = Regex::new("((a)(b))").unwrap();
    assert_eq!(re.capture_len(), 3);
    let matches = re.captures("ab").unwrap().unwrap();
    assert_eq!(matches[0], Some(Match { start: 0, end: 2 }));
    assert_eq!(matches[1], Some(Match { start: 0, end: 2 }));
    assert_eq!(matches[2], Some(Match { start: 0, end: 1 }));
    assert_eq!(matches[3], Some(Match { start: 1, end: 2 }));
}

#[test]
fn test_non_participating_group_is_none() {
    let re = Regex::new("(a)|(b)").unwrap();
    let matches = re.captures("b").unwrap().unwrap();
    assert_eq!(matches[0], Some(Match { start: 0, end: 1 }));
    assert_eq!(matches[1], None);
    assert_eq!(matches[2], Some(Match { start: 0, end: 1 }));
}

#[test]
fn test_alternation() {
    let re = Regex::new("cat|dog").unwrap();
    assert!(re.is_match("I have a dog").unwrap());
    assert!(re.is_match("I have a cat").unwrap());
    assert!(!re.is_match("I have a bird").unwrap());
}

#[test]
fn test_character_class_range() {
    let re = Regex::new("[0-9]+").unwrap();
    let expected = Some(Match { start: 3, end: 6 });
    let matches = re.captures("abc123def").unwrap().unwrap();
    assert_eq!(matches[0], expected);
}

#[test]
fn test_negated_character_class() {
    let re = Regex::new("[^0-9]+").unwrap();
    let expected = Some(Match { start: 3, end: 6 });
    let matches = re.captures("123abc456").unwrap().unwrap();
    assert_eq!(matches[0], expected);
}

#[test]
fn test_posix_class_digit() {
    let re = Regex::new("[[:digit:]]+").unwrap();
    assert!(re.is_match("42").unwrap());
}

#[test]
fn test_posix_class_alpha() {
    let re = Regex::new("[[:alpha:]]+").unwrap();
    assert!(re.is_match("hello").unwrap());
    assert!(!re.is_match("123").unwrap());
}

#[test]
fn test_interval_exact_repetition() {
    let re = Regex::new("a{3}").unwrap();
    let expected = Some(Match { start: 0, end: 3 });
    let matches = re.captures("aaaa").unwrap().unwrap();
    assert_eq!(matches[0], expected);
}

#[test]
fn test_interval_min_max_repetition() {
    let re = Regex::new("a{2,4}").unwrap();
    let expected = Some(Match { start: 0, end: 4 });
    let matches = re.captures("aaaaa").unwrap().unwrap();
    assert_eq!(matches[0], expected);
}

#[test]
fn test_interval_min_only_repetition() {
    let re = Regex::new("a{2,}").unwrap();
    let expected = Some(Match { start: 0, end: 5 });
    let matches = re.captures("aaaaa").unwrap().unwrap();
    assert_eq!(matches[0], expected);
}

#[test]
fn test_optional_operator() {
    let re = Regex::new("colou?r").unwrap();
    assert!(re.is_match("color").unwrap());
    assert!(re.is_match("colour").unwrap());
}

#[test]
fn test_star_operator_zero_occurrences() {
    let re = Regex::new("ab*c").unwrap();
    assert!(re.is_match("ac").unwrap());
}

#[test]
fn test_plus_operator_requires_one() {
    let re = Regex::new("ab+c").unwrap();
    assert!(!re.is_match("ac").unwrap());
    assert!(re.is_match("abc").unwrap());
}

#[test]
fn test_anchors_start_and_end() {
    let re = Regex::new("^hello$").unwrap();
    assert!(re.is_match("hello").unwrap());
    assert!(!re.is_match("hello world").unwrap());
}

#[test]
fn test_empty_pattern_matches_empty_string() {
    let re = Regex::new("").unwrap();
    let expected = Some(Match { start: 0, end: 0 });
    let matches = re.captures("anything").unwrap().unwrap();
    assert_eq!(matches[0], expected);
}

#[test]
fn test_empty_haystack_no_match() {
    let re = Regex::new("a+").unwrap();
    let result = re.captures("").unwrap();
    assert_eq!(result, None);
}

#[test]
fn test_bytes_pattern_and_haystack() {
    let re = Regex::new(b"a+b".as_slice()).unwrap();
    assert!(re.is_match(b"aaab".as_slice()).unwrap());
}

#[test]
fn test_match_equality() {
    let a = Match { start: 1, end: 2 };
    let b = Match { start: 1, end: 2 };
    assert_eq!(a, b);
}

#[test]
fn test_match_inequality() {
    let a = Match { start: 1, end: 2 };
    let b = Match { start: 1, end: 3 };
    assert_ne!(a, b);
}

#[test]
fn test_match_ordering() {
    let a = Match { start: 1, end: 2 };
    let b = Match { start: 1, end: 3 };
    assert!(a < b);
}

#[test]
fn test_case_insensitive_option() {
    let re = RegexBuilder::new()
        .case_insensitive(true)
        .build("hello")
        .unwrap();
    assert!(re.is_match("HELLO").unwrap());
    assert!(re.is_match("HeLLo").unwrap());
}

#[test]
fn test_case_insensitive_disabled_by_default() {
    let re = RegexBuilder::new().build("hello").unwrap();
    assert!(!re.is_match("HELLO").unwrap());
}

#[test]
fn test_swap_greed_makes_plus_minimal() {
    let re = RegexBuilder::new().swap_greed(true).build("a+").unwrap();
    let expected = Some(Match { start: 0, end: 1 });
    let matches = re.captures("aaa").unwrap().unwrap();
    assert_eq!(matches[0], expected);
}

#[test]
fn test_default_greed_is_maximal() {
    let re = Regex::new("a+").unwrap();
    let expected = Some(Match { start: 0, end: 3 });
    let matches = re.captures("aaa").unwrap().unwrap();
    assert_eq!(matches[0], expected);
}

#[test]
fn test_multi_line_caret_matches_after_newline() {
    let re = RegexBuilder::new().multi_line(true).build("^b").unwrap();
    let expected = Some(Match { start: 2, end: 3 });
    let matches = re.captures("a\nb").unwrap().unwrap();
    assert_eq!(matches[0], expected);
}

#[test]
fn test_multi_line_dollar_matches_before_newline() {
    let re = RegexBuilder::new().multi_line(true).build("a$").unwrap();
    let expected = Some(Match { start: 0, end: 1 });
    let matches = re.captures("a\nb").unwrap().unwrap();
    assert_eq!(matches[0], expected);
}

#[test]
fn test_multi_line_dot_excludes_newline() {
    let re = RegexBuilder::new().multi_line(true).build("a.b").unwrap();
    let result = re.captures("a\nb").unwrap();
    assert_eq!(result, None);
}

#[test]
fn test_no_substrings_is_match_still_works() {
    let re = RegexBuilder::new()
        .no_substrings(true)
        .build("a+b")
        .unwrap();
    assert!(re.is_match("aaab").unwrap());
    assert!(!re.is_match("ccc").unwrap());
}

#[test]
fn test_gnu_extensions_word_boundary() {
    let re = RegexBuilder::new()
        .gnu_extensions(true)
        .build(r"\bfoo\b")
        .unwrap();
    assert!(re.is_match("a foo b").unwrap());
    assert!(!re.is_match("afoob").unwrap());
}

#[test]
fn test_bsd_extensions_word_boundary() {
    let re = RegexBuilder::new()
        .bsd_extensions(true)
        .build(r"\<foo\>")
        .unwrap();
    assert!(re.is_match("a foo b").unwrap());
    assert!(!re.is_match("afoob").unwrap());
}

#[test]
fn test_brace_compat_literal_brace() {
    let re = RegexBuilder::new().brace_compat(true).build("a{b").unwrap();
    assert!(re.is_match("a{b").unwrap());
}

#[test]
fn test_escapes_in_brackets() {
    let re = RegexBuilder::new()
        .escapes_in_brackets(true)
        .build(r"[\]]")
        .unwrap();
    assert!(re.is_match("]").unwrap());
}

#[test]
fn test_extended_no_op() {
    let builder = RegexBuilder::new().extended(false);
    let re = builder.build("a+b").unwrap();
    assert!(re.is_match("aaab").unwrap());
}

#[test]
fn test_builder_default_matches_new() {
    let re = RegexBuilder::default().build("abc").unwrap();
    assert!(re.is_match("abc").unwrap());
}

#[test]
fn test_builder_reusable_across_multiple_builds() {
    let builder = RegexBuilder::new().case_insensitive(true);
    let re1 = builder.build("abc").unwrap();
    let re2 = builder.build("xyz").unwrap();
    assert!(re1.is_match("ABC").unwrap());
    assert!(re2.is_match("XYZ").unwrap());
}

#[test]
fn test_match_options_default_matches_new_behavior() {
    let re = Regex::new("abc").unwrap();
    let opts = MatchOptions::default();
    assert!(re.is_match_with("abc", opts).unwrap());
}

#[test]
fn test_not_bol_disables_caret_at_start() {
    let re = Regex::new("^abc").unwrap();
    let opts = MatchOptions::new().not_bol(true);
    let result = re.captures_with("abc", opts).unwrap();
    assert_eq!(result, None);
}

#[test]
fn test_not_bol_false_allows_caret_at_start() {
    let re = Regex::new("^abc").unwrap();
    let opts = MatchOptions::new().not_bol(false);
    let expected = Some(Match { start: 0, end: 3 });
    let matches = re.captures_with("abc", opts).unwrap().unwrap();
    assert_eq!(matches[0], expected);
}

#[test]
fn test_not_eol_disables_dollar_at_end() {
    let re = Regex::new("abc$").unwrap();
    let opts = MatchOptions::new().not_eol(true);
    let result = re.captures_with("abc", opts).unwrap();
    assert_eq!(result, None);
}

#[test]
fn test_first_subexpr_captures_first_occurrence() {
    let re = Regex::new("(a|b)+").unwrap();
    let opts = MatchOptions::new().first_subexpr(true);
    let expected = Some(Match { start: 0, end: 1 });
    let matches = re.captures_with("ab", opts).unwrap().unwrap();
    assert_eq!(matches[1], expected);
}

#[test]
fn test_default_captures_last_occurrence() {
    let re = Regex::new("(a|b)+").unwrap();
    let expected = Some(Match { start: 1, end: 2 });
    let matches = re.captures("ab").unwrap().unwrap();
    assert_eq!(matches[1], expected);
}

#[test]
fn test_find_iter_multiple_matches() {
    let re = Regex::new("a+").unwrap();
    let expected = vec![Match { start: 0, end: 2 }, Match { start: 6, end: 9 }];
    let results: Vec<Match> = re.find_iter("aa bb aaa").map(|m| m.unwrap()).collect();
    assert_eq!(results, expected);
}

#[test]
fn test_find_iter_no_matches() {
    let re = Regex::new("xyz").unwrap();
    let results: Vec<_> = re.find_iter("abc").collect();
    assert!(results.is_empty());
}

#[test]
fn test_find_iter_handles_empty_matches_by_advancing() {
    let re = Regex::new("a*").unwrap();
    let expected = vec![
        Match { start: 0, end: 0 },
        Match { start: 1, end: 3 },
        Match { start: 3, end: 3 },
    ];
    let results: Vec<Match> = re.find_iter("baa").map(|m| m.unwrap()).collect();
    assert_eq!(results, expected);
}

#[test]
fn test_find_iter_single_full_match() {
    let re = Regex::new("^abc$").unwrap();
    let expected = vec![Match { start: 0, end: 3 }];
    let results: Vec<Match> = re.find_iter("abc").map(|m| m.unwrap()).collect();
    assert_eq!(results, expected);
}

#[test]
fn test_find_iter_with_flags_not_bol() {
    let re = Regex::new("^a").unwrap();
    let opts = MatchOptions::new().not_bol(true);
    let results: Vec<_> = re.find_iter_with("aaa", opts).collect();
    assert!(results.is_empty());
}

fn all_captures(re: &Regex, haystack: &str) -> Vec<Vec<Option<(usize, usize)>>> {
    let spans = |c: Box<[Option<Match>]>| c.iter().map(|m| m.map(|m| (m.start, m.end))).collect();
    re.captures_iter(haystack)
        .map(|c| spans(c.unwrap()))
        .collect()
}

#[test]
fn test_captures_iter_groups_of_every_match() {
    let re = Regex::new("([a-z]+)=([0-9]+)").unwrap();
    let expected = [
        vec![Some((0, 3)), Some((0, 1)), Some((2, 3))],
        vec![Some((4, 9)), Some((4, 6)), Some((7, 9))],
    ];
    assert_eq!(all_captures(&re, "a=1 bc=23 d="), expected);
}

#[test]
fn test_captures_iter_no_matches() {
    let re = Regex::new("(x)").unwrap();
    assert!(all_captures(&re, "abc").is_empty());
    assert!(all_captures(&re, "").is_empty());
}

#[test]
fn test_captures_iter_clears_groups_of_the_previous_match() {
    let re = Regex::new("(a)|(b)").unwrap();
    let expected = [
        vec![Some((0, 1)), Some((0, 1)), None],
        vec![Some((1, 2)), None, Some((1, 2))],
        vec![Some((2, 3)), Some((2, 3)), None],
    ];
    assert_eq!(all_captures(&re, "aba"), expected);
}

#[test]
fn test_captures_iter_empty_matches() {
    let re = Regex::new("(x*)").unwrap();
    let both = |m| vec![Some(m), Some(m)];
    assert_eq!(all_captures(&re, ""), [both((0, 0))]);
    let expected = [both((0, 0)), both((1, 3)), both((3, 3)), both((4, 4))];
    assert_eq!(all_captures(&re, "axxb"), expected);
}

#[test]
fn test_captures_iter_keeps_the_context_of_later_matches() {
    let re = |pattern| {
        let options = RegexBuilder::new()
            .bsd_extensions(true)
            .gnu_extensions(true);
        options.build(pattern).unwrap()
    };
    let both = |m| vec![Some(m), Some(m)];
    assert_eq!(all_captures(&re("^(a)"), "aaa"), [both((0, 1))]);
    assert_eq!(
        all_captures(&re(r"\<(a)"), "aa a"),
        [both((0, 1)), both((3, 4))]
    );
    assert_eq!(
        all_captures(&re(r"\B(a)"), "aaa"),
        [both((1, 2)), both((2, 3))]
    );
}

#[test]
fn test_captures_iter_with_flags_not_bol() {
    let re = Regex::new("^(a)").unwrap();
    let opts = MatchOptions::new().not_bol(true);
    assert!(re.captures_iter_with("aaa", opts).next().is_none());
}

#[test]
fn test_captures_iter_agrees_with_find_iter() {
    for pattern in ["a*", "(a|ab)(c|bcd)*", "b|(a*)", "$", "(a)?b?"] {
        let re = Regex::new(pattern).unwrap();
        for haystack in ["", "a", "abcd", "baab", "abcdabcaab"] {
            let spans: Vec<_> = re.find_iter(haystack).map(|m| m.unwrap()).collect();
            let captures = re.captures_iter(haystack).map(|c| c.unwrap()[0].unwrap());
            assert_eq!(
                captures.collect::<Vec<_>>(),
                spans,
                "{pattern} on {haystack:?}"
            );
        }
    }
}

#[test]
fn test_error_unbalanced_paren() {
    let result = Regex::new("(a");
    assert!(matches!(result, Err(BuildError::UnbalancedParen(_))));
}

#[test]
fn test_error_unbalanced_bracket() {
    let result = Regex::new("[a");
    assert!(matches!(result, Err(BuildError::UnbalancedBracket(_))));
}

#[test]
fn test_error_bad_repetition_leading_star() {
    let result = Regex::new("*abc");
    assert!(matches!(result, Err(BuildError::BadRepetition(_))));
}

#[test]
fn test_error_message_is_not_empty() {
    let result = Regex::new("(a");
    match result {
        Err(BuildError::UnbalancedParen(msg)) => assert!(!msg.is_empty()),
        _ => panic!(),
    }
}

#[test]
fn test_valid_pattern_does_not_error() {
    let result = Regex::new("a(b|c)+d?");
    assert!(result.is_ok());
}

#[test]
fn test_regex_is_send() {
    fn assert_send<T: Send>() {}
    assert_send::<Regex>();
}

#[test]
fn test_repeated_is_match_calls_are_stable() {
    let re = Regex::new("a+b").unwrap();
    assert!(re.is_match("aaab").unwrap());
    assert!(re.is_match("aaab").unwrap());
    assert!(!re.is_match("ccc").unwrap());
    assert!(re.is_match("ab").unwrap());
}

#[test]
fn test_repeated_captures_calls_are_stable() {
    let re = Regex::new("[0-9]+").unwrap();
    let first = re.captures("a1b").unwrap().unwrap();
    let second = re.captures("cc22dd").unwrap().unwrap();
    assert_eq!(first[0], Some(Match { start: 1, end: 2 }));
    assert_eq!(second[0], Some(Match { start: 2, end: 4 }));
}

#[test]
fn test_leftmost_longest_match_semantics() {
    let re = Regex::new("a|ab|abc").unwrap();
    let expected = Some(Match { start: 0, end: 3 });
    let matches = re.captures("abcd").unwrap().unwrap();
    assert_eq!(matches[0], expected);
}

#[test]
fn test_leftmost_match_preferred_over_later_longer() {
    let re = Regex::new("a+").unwrap();
    let expected = Some(Match { start: 0, end: 1 });
    let matches = re.captures("a bb aaaaa").unwrap().unwrap();
    assert_eq!(matches[0], expected);
}

#[test]
fn test_dot_matches_any_single_character() {
    let re = Regex::new("a.c").unwrap();
    assert!(re.is_match("abc").unwrap());
    assert!(re.is_match("axc").unwrap());
    assert!(!re.is_match("ac").unwrap());
}

#[test]
fn test_backslash_escapes_metacharacter() {
    let re = Regex::new(r"a\.b").unwrap();
    assert!(re.is_match("a.b").unwrap());
    assert!(!re.is_match("axb").unwrap());
}

#[test]
fn test_multiple_capture_groups_with_alternation() {
    let re = Regex::new("(foo)|(bar)|(baz)").unwrap();
    let matches = re.captures("baz").unwrap().unwrap();
    assert_eq!(matches[0], Some(Match { start: 0, end: 3 }));
    assert_eq!(matches[1], None);
    assert_eq!(matches[2], None);
    assert_eq!(matches[3], Some(Match { start: 0, end: 3 }));
}

#[test]
fn test_err_conv() {
    fn _inner() -> Result<(), RegexError> {
        let re = Regex::new(r"a")?;
        assert!(re.is_match("a")?);
        Ok(())
    }
}

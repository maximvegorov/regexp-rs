pub struct Regexp {
    pattern: String,
    ignore_case: bool,
    match_start: bool,
    match_end: bool,
    groups: Vec<Group>,
}

impl Regexp {
    pub fn new(pattern: String, ignore_case: bool) -> Self {
        if pattern.is_empty() {
            return Regexp {
                pattern,
                ignore_case,
                match_start: false,
                match_end: false,
                groups: vec![Group::default()],
            };
        }

        let mut inner_pattern = &pattern[..];

        let mut match_start = inner_pattern.starts_with('^');
        if match_start {
            inner_pattern = &inner_pattern[1..];
        }
        if inner_pattern.starts_with('*') {
            match_start = false;
            inner_pattern = &inner_pattern.trim_start_matches('*');
        }

        let mut match_end = inner_pattern.ends_with("$");
        if match_end {
            inner_pattern = &inner_pattern[..inner_pattern.len() - 1];
        }
        if inner_pattern.ends_with('*') && !inner_pattern.ends_with("\\*") {
            match_end = false;
            while inner_pattern.ends_with('*') && !inner_pattern.ends_with("\\*") {
                inner_pattern = &inner_pattern[..inner_pattern.len() - 1];
            }
        }

        let mut groups = Vec::new();
        let mut group = Group::default();
        let mut word = String::new();
        let mut prev_char = '\0';
        for c in inner_pattern.chars() {
            if prev_char == '\\' {
                word.pop();
                word.push(c);
                prev_char = c;
                continue;
            }
            if c == '*' {
                if !word.is_empty() {
                    group.push(std::mem::take(&mut word));
                }
                if !group.is_empty() {
                    groups.push(std::mem::take(&mut group));
                }
                prev_char = '\0';
            } else if c == '?' {
                group.push(std::mem::take(&mut word));
                prev_char = '\0';
            } else {
                word.push(c);
                prev_char = c;
            }
        }

        if !word.is_empty() {
            group.push(word);
        }

        if groups.is_empty() || !group.is_empty() {
            groups.push(group);
        }

        Regexp {
            pattern,
            ignore_case,
            match_start,
            match_end,
            groups,
        }
    }

    pub fn pattern(&self) -> &str {
        &self.pattern
    }

    pub fn ignore_case(&self) -> bool {
        self.ignore_case
    }

    pub fn matches(&self, mut text: &str) -> bool {
        let mut groups = &self.groups[..];
        if self.match_start {
            let Some(first_group) = groups.first() else {
                return false;
            };
            if !first_group.is_prefix_of(text) {
                return false;
            }
            groups = &groups[1..];
            text = &text[first_group.len..];
        }

        if self.match_end {
            let Some(last_group) = groups.last() else {
                return text.is_empty();
            };
            if !last_group.is_suffix_of(text) {
                return false;
            }
            groups = &groups[..groups.len() - 1];
            text = &text[..text.len() - last_group.len];
        }

        if groups.is_empty() && !text.is_empty() {
            return false;
        }

        'outer: while !groups.is_empty() {
            let group = &groups[0];
            groups = &groups[1..];
            while text.len() >= group.len {
                if group.is_prefix_of(text) {
                    text = &text[group.len..];
                    continue 'outer;
                }
                text = &text[1..];
            }
            return false;
        }
        true
    }
}

struct Group {
    words: Vec<String>,
    len: usize,
}

impl Group {
    fn is_empty(&self) -> bool {
        self.words.is_empty()
    }

    fn push(&mut self, word: String) {
        let len = word.len();
        self.words.push(word);
        if self.words.len() > 1 {
            self.len += 1;
        }
        self.len += len;
    }

    fn is_prefix_of(&self, mut text: &str) -> bool {
        if self.words.is_empty() {
            return true;
        }
        if self.len > text.len() {
            return false;
        }
        let first_word = &self.words[0];
        if !text.starts_with(first_word) {
            return false;
        }
        text = &text[first_word.len()..];
        for word in self.words.iter().skip(1) {
            if text.is_empty() {
                return false;
            }
            text = &text[1..];
            if !text.starts_with(word) {
                return false;
            }
            text = &text[word.len()..];
        }
        true
    }

    fn is_suffix_of(&self, mut text: &str) -> bool {
        if self.words.is_empty() {
            return true;
        }
        if self.len > text.len() {
            return false;
        }
        let last_word = &self.words[self.words.len() - 1];
        if !text.ends_with(last_word) {
            return false;
        }
        text = &text[..text.len() - last_word.len()];
        for word in self.words.iter().rev().skip(1) {
            if text.is_empty() {
                return false;
            }
            text = &text[..text.len() - 1];
            if !text.ends_with(word) {
                return false;
            }
            text = &text[..text.len() - word.len()];
        }
        true
    }
}

impl Default for Group {
    fn default() -> Self {
        Group {
            words: Vec::new(),
            len: 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Regexp;
    use test_case::test_case;

    #[test_case("", false, "", true; "empty_pattern_empty_text")]
    #[test_case("", false, "abc", true; "empty_pattern_ascii")]
    #[test_case("", false, "Привет", true; "empty_pattern_unicode")]
    #[test_case("cat", false, "", false; "literal_empty_text")]
    #[test_case("cat", false, "cat", true; "literal_exact")]
    #[test_case("cat", false, "cats", true; "literal_prefix")]
    #[test_case("cat", false, "a cat", true; "literal_suffix")]
    #[test_case("cat", false, "a cat naps", true; "literal_middle")]
    #[test_case("cat", false, "ca", false; "literal_too_short")]
    #[test_case("cat", false, "dog", false; "literal_absent")]
    #[test_case("aab", false, "aaab", true; "literal_partial_retry")]
    #[test_case("cat", false, "Cat", false; "literal_case_sensitive")]
    #[test_case("a.[b](c)+|{2}", false, "a.[b](c)+|{2}", true; "literal_regex_punctuation")]
    #[test_case("a.[b](c)+|{2}", false, "axbcc", false; "literal_no_regex_syntax")]
    #[test_case("a^b$c", false, "--a^b$c--", true; "literal_internal_anchors")]
    #[test_case("a\nb", false, "--a\nb--", true; "literal_newline")]
    #[test_case("a\0b", false, "--a\0b--", true; "literal_nul")]
    #[test_case("*", false, "", true; "star_empty_text")]
    #[test_case("*", false, "abc", true; "star_ascii")]
    #[test_case("*", false, "Привет", true; "star_unicode")]
    #[test_case("***", false, "", true; "repeated_stars_empty")]
    #[test_case("***", false, "abc", true; "repeated_stars_text")]
    #[test_case("ab*cd", false, "abcd", true; "star_zero_characters")]
    #[test_case("ab*cd", false, "abXcd", true; "star_one_character")]
    #[test_case("ab*cd", false, "--abXYZcd--", true; "star_many_characters")]
    #[test_case("ab*cd", false, "ab\ncd", true; "star_newline")]
    #[test_case("ab*cd", false, "ab", false; "star_missing_suffix")]
    #[test_case("ab*cd", false, "cdab", false; "star_wrong_order")]
    #[test_case("ab*bc", false, "abc", false; "star_groups_do_not_overlap")]
    #[test_case("ab*bc", false, "abbc", true; "star_adjacent_groups")]
    #[test_case("a*b*c", false, "a--b--c", true; "star_multiple_groups")]
    #[test_case("a*b*c", false, "acb", false; "star_multiple_groups_wrong_order")]
    #[test_case("**ab***cd**", false, "--ab--cd--", true; "star_repeated_and_boundary")]
    #[test_case("*abc", false, "--abc", true; "star_leading")]
    #[test_case("abc*", false, "abc--", true; "star_trailing")]
    #[test_case("ab*bc", false, "abxbXbc", true; "star_retry_later_group")]
    #[test_case("?", false, "", false; "question_empty_text")]
    #[test_case("?", false, "x", true; "question_single_character")]
    #[test_case("?", false, "xyz", true; "question_substring")]
    #[test_case("a?b", false, "aXb", true; "question_middle")]
    #[test_case("a?b", false, "a b", true; "question_space")]
    #[test_case("a?b", false, "a\nb", true; "question_newline")]
    #[test_case("a?b", false, "a\0b", true; "question_nul")]
    #[test_case("a?b", false, "ab", false; "question_missing_character")]
    #[test_case("a?b", false, "aXYb", false; "question_excess_characters")]
    #[test_case("?ab", false, "Xab", true; "question_leading")]
    #[test_case("?ab", false, "ab", false; "question_leading_missing")]
    #[test_case("ab?", false, "abX", true; "question_trailing")]
    #[test_case("ab?", false, "ab", false; "question_trailing_missing")]
    #[test_case("a??b", false, "aXYb", true; "question_consecutive")]
    #[test_case("a??b", false, "aXb", false; "question_consecutive_too_short")]
    #[test_case("a??b", false, "aXYZb", false; "question_consecutive_too_long")]
    #[test_case("ab?*cd", false, "abXcd", true; "question_before_star")]
    #[test_case("ab?*cd", false, "abcd", false; "question_before_star_missing")]
    #[test_case("ab*?cd", false, "abXcd", true; "question_after_star")]
    #[test_case("ab*?cd", false, "abcd", false; "question_after_star_missing")]
    #[test_case("*?*", false, "", false; "question_between_stars_empty")]
    #[test_case("*?*", false, "abc", true; "question_between_stars_text")]
    #[test_case("^abc", false, "abc", true; "start_anchor_exact")]
    #[test_case("^abc", false, "abcd", true; "start_anchor_prefix")]
    #[test_case("^abc", false, "xabc", false; "start_anchor_wrong_position")]
    #[test_case("^abc", false, "", false; "start_anchor_empty")]
    #[test_case("abc$", false, "abc", true; "end_anchor_exact")]
    #[test_case("abc$", false, "xabc", true; "end_anchor_suffix")]
    #[test_case("abc$", false, "abcx", false; "end_anchor_wrong_position")]
    #[test_case("abc$", false, "", false; "end_anchor_empty")]
    #[test_case("^abc$", false, "abc", true; "both_anchors_exact")]
    #[test_case("^abc$", false, "xabc", false; "both_anchors_extra_prefix")]
    #[test_case("^abc$", false, "abcx", false; "both_anchors_extra_suffix")]
    #[test_case("^", false, "", true; "start_anchor_only_empty")]
    #[test_case("^", false, "abc", true; "start_anchor_only_text")]
    #[test_case("$", false, "", true; "end_anchor_only_empty")]
    #[test_case("$", false, "abc", true; "end_anchor_only_text")]
    #[test_case("^$", false, "", true; "both_anchors_only_empty")]
    #[test_case("^$", false, "abc", false; "both_anchors_only_text")]
    #[test_case("^ab*cd", false, "ab--cd--", true; "start_anchor_multiple_groups")]
    #[test_case("^ab*cd", false, "xabcd", false; "start_anchor_multiple_groups_wrong_prefix")]
    #[test_case("ab*cd$", false, "--ab--cd", true; "end_anchor_multiple_groups")]
    #[test_case("ab*cd$", false, "abcdx", false; "end_anchor_multiple_groups_wrong_suffix")]
    #[test_case("^a*b$", false, "ab", true; "both_anchors_star_empty_gap")]
    #[test_case("^a*b$", false, "aXYZb", true; "both_anchors_star_nonempty_gap")]
    #[test_case("^a*b*c$", false, "a--b--c", true; "both_anchors_three_groups")]
    #[test_case("^ab*bc$", false, "abc", false; "both_anchors_overlapping_groups")]
    #[test_case("^*$", false, "", true; "both_anchors_star_only_empty")]
    #[test_case("^*$", false, "abc", true; "both_anchors_star_only_text")]
    #[test_case("^*abc*$", false, "--abc--", true; "anchored_boundary_stars")]
    #[test_case("^abc*$", false, "abc--", true; "anchored_trailing_star")]
    #[test_case("^*abc$", false, "--abc", true; "anchored_leading_star")]
    #[test_case("^?$", false, "X", true; "anchored_question_exact")]
    #[test_case("^?$", false, "", false; "anchored_question_empty")]
    #[test_case("^?$", false, "XY", false; "anchored_question_too_long")]
    #[test_case("^ab?$", false, "abX", true; "anchored_trailing_question")]
    #[test_case("^ab?$", false, "ab", false; "anchored_trailing_question_missing")]
    #[test_case("^ab??$", false, "abXY", true; "anchored_trailing_questions")]
    #[test_case("^ab??$", false, "abX", false; "anchored_trailing_questions_too_short")]
    #[test_case("^abc", false, "x\nabc", false; "start_anchor_is_not_multiline")]
    #[test_case("abc$", false, "abc\nx", false; "end_anchor_is_not_multiline")]
    #[test_case("abc$", false, "abc\n", false; "end_anchor_rejects_final_newline")]
    #[test_case(r"a\*b", false, "a*b", true; "escaped_star_literal")]
    #[test_case(r"a\*b", false, "aXYZb", false; "escaped_star_not_wildcard")]
    #[test_case(r"a\?b", false, "a?b", true; "escaped_question_literal")]
    #[test_case(r"a\?b", false, "aXb", false; "escaped_question_not_wildcard")]
    #[test_case(r"\*abc\*", false, "*abc*", true; "escaped_boundary_stars")]
    #[test_case(r"\*abc\*", false, "abc", false; "escaped_boundary_stars_required")]
    #[test_case(r"\?", false, "", false; "escaped_question_empty")]
    #[test_case(r"\^abc", false, "--^abc", true; "escaped_start_anchor")]
    #[test_case(r"\^abc", false, "abc", false; "escaped_start_anchor_required")]
    #[test_case(r"abc\$", false, "--abc$--", true; "escaped_end_anchor")]
    #[test_case(r"abc\$", false, "abc", false; "escaped_end_anchor_required")]
    #[test_case(r"\a", false, "a", true; "escaped_ordinary_character")]
    #[test_case(r"a\", false, "a\\", true; "trailing_backslash_literal")]
    #[test_case(r"a\", false, "a", false; "trailing_backslash_required")]
    #[test_case(r"a\\b", false, "a\\b", true; "escaped_backslash")]
    #[test_case(r"a\\b", false, "ab", false; "escaped_backslash_required")]
    #[test_case(r"a\\*b", false, "a\\XYZb", true; "escaped_backslash_before_star")]
    #[test_case(r"a\\*b", false, "a*b", false; "escaped_backslash_before_star_required")]
    #[test_case(r"^a\\?b$", false, "a\\Xb", true; "escaped_backslash_before_question")]
    #[test_case(r"a\\$", false, "a\\", true; "escaped_backslash_before_end_anchor")]
    #[test_case(r"a\\$", false, "a\\x", false; "escaped_backslash_before_end_anchor_position")]
    #[test_case("Cat", true, "Cat", true; "ignore_case_exact")]
    #[test_case("Cat", true, "cat", true; "ignore_case_lower")]
    #[test_case("Cat", true, "CAT", true; "ignore_case_upper")]
    #[test_case("Cat", true, "a cAt naps", true; "ignore_case_substring")]
    #[test_case("Cat", true, "dog", false; "ignore_case_mismatch")]
    #[test_case("^A?B*C$", true, "axB--c", true; "ignore_case_wildcards")]
    #[test_case("^A?B*C$", false, "axB--c", false; "case_sensitive_wildcards")]
    #[test_case(r"\A", true, "a", true; "ignore_case_escaped_character")]
    #[test_case("кот", false, "кот", true; "unicode_literal_exact")]
    #[test_case("кот", false, "котик", true; "unicode_literal_prefix")]
    #[test_case("кот", false, "aкот", true; "unicode_literal_after_ascii")]
    #[test_case("кот", false, "мой кот", true; "unicode_literal_after_unicode")]
    #[test_case("кот", false, "собака", false; "unicode_literal_absent")]
    #[test_case("a", false, "яa", true; "unicode_before_ascii_match")]
    #[test_case("a", false, "яя", false; "unicode_before_ascii_mismatch")]
    #[test_case("^кот$", false, "кот", true; "unicode_exact_anchored")]
    #[test_case("^кот$", false, "котик", false; "unicode_anchored_extra_text")]
    #[test_case("a?b", false, "aяb", true; "unicode_question_middle")]
    #[test_case("?b", false, "яb", true; "unicode_question_prefix")]
    #[test_case("a?b$", false, "aяb", true; "unicode_question_suffix_anchor")]
    #[test_case("^?$", false, "🐈", true; "unicode_question_emoji")]
    #[test_case("^?$", false, "яя", false; "unicode_question_two_characters")]
    #[test_case("^??$", false, "я🐈", true; "unicode_consecutive_questions")]
    #[test_case("a*b", false, "aкотb", true; "unicode_star")]
    #[test_case("^a*b$", false, "aкотb", true; "unicode_star_anchored")]
    #[test_case(r"\я", false, "я", true; "unicode_escaped_literal")]
    #[test_case("КОТ", true, "кот", true; "unicode_ignore_case")]
    #[test_case("КОТ", false, "кот", false; "unicode_case_sensitive")]
    #[test_case("É", true, "é", true; "unicode_ignore_case_accent")]
    fn test_matches_pattern(pattern: &str, ignore_case: bool, text: &str, expected: bool) {
        let regexp = Regexp::new(pattern.to_owned(), ignore_case);
        assert_eq!(
            regexp.matches(text),
            expected,
            "pattern: {pattern:?}, ignore_case: {ignore_case}, text: {text:?}",
        );
    }
}

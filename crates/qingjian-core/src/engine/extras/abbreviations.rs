//! 短缩写识别：参考随包词的原始大小写，另补小写缩写/单位，不按长度压低正常单词。

use qingjian_dictionary::WordList;
use std::collections::BTreeSet;
use std::sync::OnceLock;

pub(super) fn is_short(key: &str, display: &str, builtin: Option<&WordList>) -> bool {
    if !(2..=3).contains(&key.len()) || !key.bytes().all(|c| c.is_ascii_lowercase()) {
        return false;
    }
    abbreviation_case(display)
        || builtin
            .and_then(|words| words.get(key))
            .is_some_and(abbreviation_case)
        || supplements().contains(key)
}

fn abbreviation_case(word: &str) -> bool {
    word.bytes().all(|c| c.is_ascii_uppercase())
        || word.bytes().skip(1).any(|c| c.is_ascii_uppercase())
}

fn supplements() -> &'static BTreeSet<&'static str> {
    static KEYS: OnceLock<BTreeSet<&'static str>> = OnceLock::new();
    KEYS.get_or_init(|| {
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../assets/lexicon/english-short-abbreviations.txt"
        ))
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .collect()
    })
}

#[cfg(test)]
mod tests {
    use super::{is_short, supplements};
    use qingjian_dictionary::WordList;

    #[test]
    fn known_short_forms_survive_lowercase_personal_spelling() {
        let builtin = WordList::parse("UI\tui\t3600\ndB\tdb\t3700\n").unwrap();
        for (key, word) in [("ui", "ui"), ("db", "db")] {
            assert!(is_short(key, word, Some(&builtin)));
        }
        for word in ["UI", "dB", "API", "CPU", "GPU", "iOS", "pH", "kg", "cm"] {
            assert!(is_short(&word.to_ascii_lowercase(), word, None), "{word}");
        }
    }

    #[test]
    fn complete_words_and_long_names_are_not_short_acronyms() {
        for word in [
            "to", "in", "go", "Go", "May", "hello", "obsidian", "Rust", "HTTP", "ID4",
        ] {
            assert!(!is_short(&word.to_ascii_lowercase(), word, None), "{word}");
        }
        assert!(
            supplements()
                .iter()
                .all(|key| (2..=3).contains(&key.len())
                    && key.bytes().all(|c| c.is_ascii_lowercase()))
        );
    }
}

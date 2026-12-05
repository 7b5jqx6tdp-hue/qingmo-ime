//! 固定镜像规则的可行按键集合；只用于排除绝不可能完成的组，不替代音节解码。

use std::collections::HashSet;
use std::sync::OnceLock;

use super::mapping;

const LETTERS: &str = "abcdefghijklmnopqrstuvwxyz";

pub(super) fn can_complete(raw: &str) -> bool {
    static PREFIXES: OnceLock<HashSet<u32>> = OnceLock::new();
    mask(raw).is_some_and(|keys| PREFIXES.get_or_init(prefixes).contains(&keys))
}

fn mask(raw: &str) -> Option<u32> {
    let mut keys = 0;
    for ch in raw.bytes() {
        let index = match ch {
            b'a'..=b'z' => ch - b'a',
            b';' => 26,
            _ => return None,
        };
        let bit = 1u32 << index;
        if keys & bit != 0 {
            return None;
        }
        keys |= bit;
    }
    (keys != 0).then_some(keys)
}

fn prefixes() -> HashSet<u32> {
    // 一个输出键来自普通单键或镜像替换；完整组最多两个输出键、四个物理键。
    let mut left: Vec<String> = LETTERS.chars().map(|c| c.to_string()).collect();
    left.extend(mapping::LEFT.iter().map(|(raw, _)| (*raw).to_owned()));
    let mut right: Vec<String> = LETTERS.chars().map(|c| c.to_string()).collect();
    right.extend(mapping::RIGHT.iter().map(|(raw, _)| (*raw).to_owned()));
    let mut prefixes = HashSet::new();
    for first in &left {
        for last in &right {
            let raw = format!("{first}{last}");
            let Some(keys) = mask(&raw) else {
                continue;
            };
            if mapping::translate(&raw).is_none() {
                continue;
            }
            // 并击不限定按下顺序，因此每个非空子集都是可能的暂存状态。
            let mut subset = keys;
            while subset != 0 {
                prefixes.insert(subset);
                subset = (subset - 1) & keys;
            }
        }
    }
    prefixes
}

#[cfg(test)]
mod tests {
    use super::{can_complete, mapping};

    #[test]
    fn all_letters_can_start_a_chord_and_partial_groups_keep_their_extensions() {
        for c in 'a'..='z' {
            assert!(can_complete(&c.to_string()), "{c}");
        }
        for raw in ["ji", "ni", "afnk", "ge", "eg", "aeg", "bjk", "xul", "zji"] {
            assert!(can_complete(raw), "{raw}");
        }
        for raw in ["", "bx", "xb", "xz", "bz", "abcd", ",", "aa"] {
            assert!(!can_complete(raw), "{raw}");
        }
    }

    #[test]
    fn every_explicit_mapping_and_its_possible_press_prefixes_remain_collectable() {
        let alphabet = b"abcdefghijklmnopqrstuvwxyz;";
        // 穷举所有最多四键的不同按键集合，防止生成表漏掉单侧替换或普通另一侧。
        for a in 0..alphabet.len() {
            for b in a + 1..alphabet.len() {
                let mut groups = vec![vec![alphabet[a], alphabet[b]]];
                for c in b + 1..alphabet.len() {
                    groups.push(vec![alphabet[a], alphabet[b], alphabet[c]]);
                    for d in c + 1..alphabet.len() {
                        groups.push(vec![alphabet[a], alphabet[b], alphabet[c], alphabet[d]]);
                    }
                }
                for group in groups {
                    let raw = String::from_utf8(group.clone()).unwrap();
                    if mapping::translate(&raw).is_none() {
                        continue;
                    }
                    for bits in 1..1usize << group.len() {
                        let prefix: String = group
                            .iter()
                            .enumerate()
                            .filter(|(i, _)| bits & (1 << i) != 0)
                            .map(|(_, c)| char::from(*c))
                            .collect();
                        assert!(can_complete(&prefix), "{raw}: {prefix}");
                    }
                }
            }
        }
    }
}

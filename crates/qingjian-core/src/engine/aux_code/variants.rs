//! 按候选原序寻找首个有差异的等长组；与固定版本墨奇的组选择顺序一致。

use std::collections::HashMap;

pub(super) fn variant_group(words: &[Vec<char>]) -> Option<(Vec<usize>, Vec<usize>)> {
    let mut groups: HashMap<usize, Vec<usize>> = HashMap::new();
    let mut order = Vec::new();
    for (index, word) in words.iter().enumerate() {
        if word.is_empty() {
            continue;
        }
        let group = groups.entry(word.len()).or_insert_with(|| {
            order.push(word.len());
            Vec::new()
        });
        group.push(index);
    }
    for len in order {
        let group = &groups[&len];
        if group.len() < 2 {
            continue;
        }
        let first = &words[group[0]];
        let positions: Vec<_> = (0..len)
            .filter(|&pos| group.iter().skip(1).any(|&i| words[i][pos] != first[pos]))
            .collect();
        if !positions.is_empty() {
            return Some((group.clone(), positions));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::variant_group;

    fn words(values: &[&str]) -> Vec<Vec<char>> {
        values.iter().map(|s| s.chars().collect()).collect()
    }

    #[test]
    fn first_appearing_length_with_actual_variants_wins() {
        assert_eq!(
            variant_group(&words(&["𠮷集册", "诗集", "诗记", "𠮷记册"])),
            Some((vec![0, 3], vec![1]))
        );
    }

    #[test]
    fn singletons_and_duplicate_readings_do_not_manufacture_differences() {
        assert_eq!(
            variant_group(&words(&["𠮷", "诗集", "诗集", "诗集册"])),
            None
        );
    }
}

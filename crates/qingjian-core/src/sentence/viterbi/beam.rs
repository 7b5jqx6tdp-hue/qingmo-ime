//! 多句束裁剪先合并等价路径，避免重复词边界占掉不同文本的名额。
//! 参考 librime 7bc3fb0 Poet::MakeSentences；此处另保留读音及后两词，保护对齐与上下文转移。

use std::collections::HashSet;

use super::node::Node;

pub(super) fn prune(states: &mut [Vec<Node>], position: usize, width: usize, multiple: bool) {
    let final_state = position + 1 == states.len();
    let (earlier, tail) = states.split_at_mut(position);
    let current = &mut tail[0];
    current.sort_by(|a, b| b.score.total_cmp(&a.score));
    if multiple {
        let mut seen = HashSet::new();
        current.retain(|node| {
            let mut chain = vec![node];
            let mut previous = node;
            while previous.start > 0 {
                previous = &earlier[previous.start][previous.back];
                chain.push(previous);
            }
            let text: String = chain.iter().rev().map(|node| node.text.as_str()).collect();
            let reading: Vec<String> = chain
                .iter()
                .rev()
                .flat_map(|node| node.syllables.iter().cloned())
                .collect();
            // 终点没有后续转移；中间状态只有前文也相同时才可合并。
            let context: Vec<String> = if final_state {
                Vec::new()
            } else {
                chain.iter().take(2).map(|node| node.text.clone()).collect()
            };
            seen.insert((text, reading, context))
        });
    }
    current.truncate(width);
}

//! 全拼多个合法切分共用一个重排池；双拼已给出明确边界，仍只走原切分。

use std::collections::HashSet;

use super::search::SearchPaths;
use crate::engine::{Engine, RESCORE_PATHS};
use crate::parser::Segmentation;

impl Engine {
    pub(super) fn segmented_sentence_paths(
        &self,
        segmentations: &[Segmentation],
        typos: bool,
        want: usize,
    ) -> SearchPaths {
        let Some(first) = segmentations.first() else {
            return SearchPaths::new(Vec::new());
        };
        let mut paths = self.collect_sentence_paths(&first.patterns(), typos, want);
        let mut extra = Vec::new();
        let keys = first.joined("");
        for segmentation in segmentations.iter().skip(1) {
            if segmentation
                .syllables
                .iter()
                .any(|syllable| !syllable.complete)
                || segmentation.joined("") != keys
            {
                continue;
            }
            // 其他切分只补原样可读的路径，不叠一层猜错字母。
            let group = self.collect_sentence_paths(&segmentation.patterns(), false, want);
            let mut counts = [0usize; 3]; // 各种来源分别保留预算。
            for path in group.paths.iter().filter(|path| {
                !path.altered() && !path.has_placeholder() && self.scorer_supports_text(&path.text)
            }) {
                let lane = group.lane(path);
                let count = &mut counts[lane];
                if *count < 2 {
                    *count += 1;
                    extra.push((path.clone(), lane));
                }
            }
        }
        extra.sort_by(|a, b| b.0.score.total_cmp(&a.0.score));
        let mut seen: HashSet<_> = paths
            .paths
            .iter()
            .map(|p| (p.text.clone(), p.syllables.clone()))
            .collect();
        let mut counts = [0usize; 3];
        for (path, lane) in extra {
            let count = &mut counts[lane];
            if *count >= RESCORE_PATHS || !seen.insert((path.text.clone(), path.syllables.clone()))
            {
                continue;
            }
            *count += 1;
            match lane {
                2 => paths.push_replacement(path),
                1 => paths.push_added(path),
                _ => paths.paths.push(path),
            }
        }
        paths.paths.sort_by(|a, b| b.score.total_cmp(&a.score));
        // 收齐后统一评分；后台缺分时所有读法都保留同一静态尺度。
        self.rescore_paths(&mut paths.paths, &keys);
        paths
    }
}

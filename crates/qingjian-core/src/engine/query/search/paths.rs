//! 路径采集结果及补充来源；标签与路径一起传递，不从诊断记录反推。

use std::collections::HashSet;

use crate::sentence::Conversion;

pub(in crate::engine) struct SearchPaths {
    pub paths: Vec<Conversion>,

    added: HashSet<(String, Vec<String>)>,

    replacements: HashSet<(String, Vec<String>)>,
}

impl SearchPaths {
    pub fn new(paths: Vec<Conversion>) -> Self {
        Self {
            paths,
            added: HashSet::new(),
            replacements: HashSet::new(),
        }
    }

    pub fn push_added(&mut self, path: Conversion) {
        self.added
            .insert((path.text.clone(), path.syllables.clone()));
        self.paths.push(path);
    }

    pub fn push_replacement(&mut self, path: Conversion) {
        self.replacements
            .insert((path.text.clone(), path.syllables.clone()));
        self.push_added(path);
    }

    /// 原路径、原有搜索/边界补充、新增同音词替换各有独立预算。
    pub fn lane(&self, path: &Conversion) -> usize {
        let key = (path.text.clone(), path.syllables.clone());
        if self.replacements.contains(&key) {
            2
        } else {
            usize::from(self.added.contains(&key))
        }
    }

    pub fn limits(&self, wanted: usize) -> [usize; 3] {
        [
            wanted,
            usize::from(wanted > 1 && self.added.len() > self.replacements.len()) * 2,
            usize::from(wanted > 1 && !self.replacements.is_empty()),
        ]
    }
}

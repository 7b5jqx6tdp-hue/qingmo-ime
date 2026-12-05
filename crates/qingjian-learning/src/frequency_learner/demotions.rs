//! 显式候选降权的独立文件，不改系统词频或个人动态学习表。
use super::FrequencyLearner;
use crate::LearningError;
use qingjian_core::storage::{read_text_lossy, write_atomic};
use std::io::Write;
use std::path::Path;
const FILE: &str = "user-demotions.tsv";
impl FrequencyLearner {
    pub(super) fn load_demotions(&mut self, path: &Path) -> Result<(), LearningError> {
        if let Some(text) = read_text_lossy(&path.with_file_name(FILE))? {
            for line in text.lines().filter(|line| !line.starts_with('#')) {
                let parts: Vec<_> = line.split('\t').collect();
                if let [input, text, count] = parts.as_slice()
                    && !input.is_empty()
                    && !text.is_empty()
                    && let Ok(count) = count.parse::<u32>()
                    && count > 0
                {
                    self.demotions
                        .entry((*input).into())
                        .or_default()
                        .insert((*text).into(), count);
                }
            }
        }
        Ok(())
    }

    pub(super) fn flush_demotions(&mut self, path: &Path) {
        if !self.demotions_dirty {
            return;
        }
        let path = path.with_file_name(FILE);
        match write_atomic(&path, |file| {
            writeln!(file, "# 青墨候选后移：输入码\\t候选\\t后移次数")?;
            for (input, entries) in &self.demotions {
                for (text, amount) in entries {
                    writeln!(file, "{input}\t{text}\t{amount}")?;
                }
            }
            Ok(())
        }) {
            Ok(()) => self.demotions_dirty = false,
            Err(error) => tracing::warn!(%error, "候选降权保存失败"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::FrequencyLearner;
    use qingjian_core::{Engine, Learner};
    use qingjian_dictionary::Dictionary;
    #[test]
    fn explicit_demotion_round_trips_without_touching_word_frequency() {
        let dir = std::env::temp_dir().join(format!(
            "qingmo-demotions-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("user.tsv");
        let mut learner = FrequencyLearner::from_path(&path).unwrap();
        learner.demote("kaifa", "开发");
        learner.demote("kaifa", "开发");
        assert_eq!(learner.weight("开发"), 0);
        learner.flush();
        let mut loaded = FrequencyLearner::from_path(&path).unwrap();
        assert_eq!(loaded.demotion("kaifa", "开发"), 2);
        assert_eq!(loaded.demotion("kf", "开发"), 0);
        assert!(loaded.undemote("kaifa", "开发"));
        loaded.flush();
        assert_eq!(
            FrequencyLearner::from_path(path)
                .unwrap()
                .demotion("kaifa", "开发"),
            0
        );
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn ranking_moves_one_place_and_custom_positions_remain_fixed() {
        let dict =
            Dictionary::parse("开发\tkai fa\t9000\n开罚\tkai fa\t8000\n开阀\tkai fa\t7000\n")
                .unwrap();
        let mut engine = Engine::new(dict).with_learner(Box::new(FrequencyLearner::default()));
        engine.set_input("kaifa");
        let first = engine.query().unwrap().candidates.items[0].clone();
        assert_eq!(first.text, "开发");
        engine.set_learning(false);
        engine.demote(&first);
        let shifted = engine.query().unwrap();
        assert_eq!(shifted.candidates.items[1].text, "开发");
        engine
            .set_custom_phrases(vec![qingjian_core::CustomPhrase {
                code: "kaifa".into(),
                text: "固定短语".into(),
                position: 1,
                enabled: true,
            }])
            .unwrap();
        assert_eq!(engine.query().unwrap().candidates.items[0].text, "固定短语");
        assert!(engine.undemote(&first));
        engine.set_private(true);
        engine.demote(&first);
        assert_eq!(engine.demotion(&first), 0);
    }
}

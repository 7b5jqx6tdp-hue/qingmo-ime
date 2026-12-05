//! 拼音侧的候选生成：切分、拼写纠错、词级查找与排序，再补上整句、英文、快捷与 emoji 候选。

use super::{Query, chinese_candidate, join_marked_typed};
use crate::AuxMatchMode;
use crate::candidate::{CandidateKind, CandidateList};
use crate::correction;
use crate::engine::{
    Engine, Learner, MAX_CANDIDATES, Timings, abbreviated_count, pattern_key,
    segment_longest_prefix,
};
use crate::parser::{self, ParseError, Segmentation};
use crate::ranking::{self, Scored};
use qingjian_dictionary::Match;
use std::collections::HashMap;
use std::time::{Duration, Instant};

impl Engine {
    /// 拼音侧（全拼 / 双拼 / 注音）的候选生成：整段作用域是一串读音。
    pub(super) fn query_phonetic(
        &self,
        keys: &str,
        rest: String,
        start: Instant,
    ) -> Result<Query, ParseError> {
        // 双拼先解成全拼（音节间已用 `'` 连好，切分没有歧义），之后与全拼同路；解不动的键当尾巴
        let decoded = self.decode(keys);
        let scope: &str = decoded.as_ref().map_or(keys, |d| d.pinyin());
        // 末尾是英文词（`woxiangxuehaorust`）：拼音候选与整句只按头段算，尾段整个跟在整句后面。
        // 整段也能读成拼音时（`database`、`…rust` 当简拼）两种读法比分，英文赢了才按头段算，
        // 输了整段按拼音读、英文读法排在拼音整句后面
        let english_tail = if decoded.is_none() {
            self.split_english_tail(keys)
        } else {
            None
        };
        let head_wins = english_tail
            .as_ref()
            .is_some_and(|t| !t.competes || self.mixed_beats_plain(keys, t));
        let parsed = match (&decoded, &english_tail) {
            (Some(d), _) => d
                .segmentation()
                .map(|s| (vec![s], d.tail()))
                .ok_or(ParseError::NoSegmentation),
            (None, Some(tail)) if head_wins => {
                parser::segment(&keys[..tail.head_len]).map(|s| (s, ""))
            }
            _ => segment_longest_prefix(keys),
        };
        // 连第一个字母都切不动（`impor`）：拼音这边没戏，但英文词 / 补全、快捷候选还可以有
        let (segmentations, tail) = match parsed {
            Ok(parsed) => parsed,
            Err(error) => {
                let mut items = Vec::new();
                self.insert_english(&mut items, true, false);
                self.insert_shortcuts(&mut items, keys);
                if items.is_empty() {
                    return Err(error);
                }
                return Ok(Query {
                    held: String::new(),
                    segmentations: Vec::new(),
                    candidates: CandidateList { items },
                    tail: keys.to_owned(),
                    text: self.composition.text().to_owned(),
                    cursor: self.composition.cursor(),
                    rest,
                    decoded_keys: self.shuangpin.is_some() || self.zhuyin,
                    shuangpin_raw_preedit: self.shuangpin.is_some() && self.shuangpin_raw_preedit,
                    key_preedit: None,
                    typed_display: decoded.as_ref().map(|d| d.marked()),
                    correction: None,
                    aux: None,
                    positioned_aux: None,
                    timings: Timings {
                        parse: start.elapsed(),
                        lookup: Duration::ZERO,
                        rank: Duration::ZERO,
                    },
                });
            }
        };
        let unlikely = correction::unlikely_pinyin(segmentations.first(), tail)
            || correction::trailing_single_letter(segmentations.first());
        let parse = start.elapsed();
        let start = Instant::now();
        let (mut scored, mut reliable) =
            self.phonetic_hits(&segmentations, decoded.is_some(), tail, false);
        // 先核对原始的全部切分；原样已有可靠词时不进入整段纠错。
        let correction = if unlikely && !reliable {
            self.active_correction(scope)
        } else {
            None
        };
        let (mut segmentations, tail): (Vec<Segmentation>, &str) = match &correction {
            Some(c) => {
                let corrected = vec![c.segmentation.clone()];
                (scored, reliable) = self.phonetic_hits(&corrected, decoded.is_some(), "", true);
                (corrected, "")
            }
            None => (segmentations, tail),
        };
        let lookup = start.elapsed();

        let start = Instant::now();
        // 再往后翻也翻不到的候选不必再造：单字母简拼能命中两万个词，排完序只留前面这些。
        // 同输入串（候选覆盖的那段字母）下选过的优先；上下文是上一个上屏的词（句首为 None）：
        // `ba` 在「做了」后面出 吧、句首出 把
        ranking::rank_phonetic(&mut scored, MAX_CANDIDATES, |item| {
            self.language_model
                .log_prob(self.chain.context().previous, item.hit.text)
                .unwrap_or(0.0)
        });
        let dictionaries = self.all_dictionaries();
        if let Some(snapshot) = self.last_query.borrow_mut().as_mut() {
            snapshot.reliable_match = reliable;
            snapshot.words = scored
                .iter()
                .map(|item| {
                    let entry = ranking::EntryScore::new(item.hit.frequency, item.user_weight);
                    ranking::WordEvidence {
                        text: item.hit.text.to_owned(),
                        reading: item.hit.pinyin.to_owned(),
                        source: dictionaries[item.source].metadata().map_or_else(
                            || format!("词库 {}", item.source + 1),
                            |m| m.name.clone(),
                        ),
                        frequency: item.hit.frequency,
                        system_weight: entry.system,
                        user_weight: entry.user,
                        context: item.score + item.penalty - entry.value(),
                        spelling_penalty: item.penalty,
                        score: item.score,
                        exact: item.hit.exact,
                        corrected: item.corrected,
                        full_last: item.full_last,
                        coverage: item.coverage,
                        abbreviated: item.abbreviated,
                    }
                })
                .collect();
        }
        let aux_code = self.aux_filter();
        let mut items: Vec<_> = scored
            .iter()
            .map(|item| chinese_candidate(item, None, None))
            .collect();
        if aux_code.is_none() {
            // 中文优先：整句先进去占第一，英文词紧跟其后（第二）；关掉时英文词先进、整句排在开头的英文后面
            if self.chinese_first {
                self.insert_sentence(
                    &mut items,
                    &segmentations,
                    correction.is_none(),
                    english_tail.as_ref().filter(|_| correction.is_none()),
                    head_wins,
                    reliable,
                );
                if !self.has_positioned_aux() {
                    self.insert_english(&mut items, unlikely, reliable);
                }
            } else {
                if !self.has_positioned_aux() {
                    self.insert_english(&mut items, unlikely, reliable);
                }
                self.insert_sentence(
                    &mut items,
                    &segmentations,
                    correction.is_none(),
                    english_tail.as_ref().filter(|_| correction.is_none()),
                    head_wins,
                    reliable,
                );
            }
            // 快捷候选按敲的键认（`rq` 日期），双拼下也是
            if !self.has_positioned_aux() {
                self.insert_shortcuts(&mut items, keys);
                self.insert_emoji(&mut items);
            }
        } else if self.aux_match_mode != AuxMatchMode::Word {
            // 先保留原词库候选供整句去重/准入判断，再统一筛选；不拿筛空后的列表重新组句。
            self.insert_sentence(
                &mut items,
                &segmentations,
                correction.is_none(),
                english_tail.as_ref().filter(|_| correction.is_none()),
                head_wins,
                reliable,
            );
        }
        let items = self.aux_candidates(items);
        let rank = start.elapsed();

        // 按头段算时英文尾段不参与拼音候选，显示上跟在切分后面：`wo'xiang'xue'hao'rust`
        let tail = english_tail
            .as_ref()
            .filter(|_| head_wins)
            .map_or(tail, |t| &keys[t.head_len..]);
        if let Some(first) = items.first()
            && first.kind == CandidateKind::Sentence
            && let Some(index) = segmentations.iter().position(|segmentation| {
                segmentation.syllables.len() == first.syllables.len()
                    && segmentation
                        .patterns()
                        .iter()
                        .zip(&first.syllables)
                        .all(|(pattern, syllable)| pattern.accepts(syllable))
            })
        {
            segmentations.swap(0, index);
        }
        let typed_display = decoded.as_ref().map(|d| d.marked()).or_else(|| {
            // 中文模式下 Shift 敲的大写：匹配按小写算，拼音行仍按敲的样子显示（`Cpan`）
            (correction.is_none() && self.composition.has_shifted())
                .then(|| join_marked_typed(&self.composition.typed_scope(), &segmentations, tail))
        });
        Ok(Query {
            held: String::new(),
            segmentations,
            candidates: CandidateList { items },
            tail: tail.to_owned(),
            text: self.composition.text().to_owned(),
            cursor: self.composition.cursor(),
            rest,
            decoded_keys: self.shuangpin.is_some() || self.zhuyin,
            shuangpin_raw_preedit: self.shuangpin.is_some() && self.shuangpin_raw_preedit,
            key_preedit: None,
            typed_display,
            correction,
            aux: self.aux_segment(),
            positioned_aux: None,
            timings: Timings {
                parse,
                lookup,
                rank,
            },
        })
    }
    fn phonetic_hits<'a>(
        &'a self,
        segmentations: &[Segmentation],
        decoded: bool,
        tail: &str,
        corrected: bool,
    ) -> (Vec<Scored<'a>>, bool) {
        let mut scored = Vec::new();
        let mut reliable = false;
        let position_filter = crate::engine::aux_code::positioned::PositionFilter::new(self);
        // 不同切分共享很多前缀（`zh g d o…` 的各种切法前几段一样），同一次查询里同一个模式只查一遍
        let mut memo: HashMap<String, Vec<(usize, Match<'_>)>> = HashMap::new();
        for segmentation in segmentations {
            let mut patterns = segmentation.patterns();
            let count = patterns.len();
            let last = &segmentation.syllables[count - 1];
            // 最后一个音节即使打完了也可能还没打完（`xia` 可能是 `xiang` 的前缀），按前缀查；双拼两键就是定局
            if last.complete && !decoded && parser::is_syllable_prefix(&last.text) {
                patterns[count - 1].complete = false;
            }
            // 词级候选只按敲的原样与模糊音查，敲错变体只进整句词图（它的候选从那边插进来）：
            // 词级排序把音节数对得上的排最前，敲错命中的词（`kaif` → 咖啡）会把更长的原样词挤到后面
            let expanded = self.phonetic_spellings(&patterns);
            let positions = expanded.positions();
            let abbreviated = abbreviated_count(&patterns);
            // 没有替代写法时每条命中都是敲的原音节，`penalty` 直接给 0（单字母简拼能命中几万条）
            let hits = self.lookup_all(&positions);
            let last_equivalent = self.equivalent_pattern(count - 1, patterns[count - 1]);
            scored.reserve(hits.len());
            for (source, hit) in hits {
                if self.has_positioned_aux() {
                    let length = hit.syllables().count();
                    if !position_filter.covers(length) || !position_filter.word(0, hit.text, length)
                    {
                        continue;
                    }
                }
                let full_last = last.complete
                    && hit.syllables().nth(count - 1).is_some_and(|syllable| {
                        syllable == patterns[count - 1].text
                            || last_equivalent.as_deref() == Some(syllable)
                    });
                let item = Scored {
                    source,
                    corrected,
                    user_weight: self.learner.dynamic_weight(hit.text, hit.pinyin),
                    score: 0.0,
                    hit,
                    full_last,
                    coverage: segmentation.letters(),
                    abbreviated,
                    weight: 0,
                    penalty: expanded.penalty(hit.syllables()),
                };
                reliable |= tail.is_empty() && item.reliable_for(segmentation.letters());
                scored.push(item);
            }
            // 输入的前缀也出候选（`kaifazhe` → 开发、开），否则长句没法逐词上屏。
            // 只收音节数正好等于前缀长度的词，更长的词会与输入后面的音节冲突。
            // 前缀不含最后一个位置，因此可复用上面的扩展结果。
            for prefix_len in (1..count).rev() {
                let prefix = &patterns[..prefix_len];
                let prefix_letters: usize = prefix.iter().map(|p| p.text.len()).sum();
                let hits = memo
                    .entry(pattern_key(prefix))
                    .or_insert_with(|| self.lookup_exact_all(&positions[..prefix_len]));
                let abbreviated = abbreviated_count(prefix);
                for (source, hit) in hits.iter().copied() {
                    if !position_filter.covers(prefix_len)
                        || !position_filter.word(0, hit.text, prefix_len)
                    {
                        continue;
                    }
                    scored.push(Scored {
                        source,
                        corrected,
                        user_weight: self.learner.dynamic_weight(hit.text, hit.pinyin),
                        score: 0.0,
                        // 对整个输入来说它不是精确命中，只是覆盖了前面一部分
                        hit: Match {
                            exact: false,
                            ..hit
                        },
                        full_last: true,
                        coverage: prefix_letters,
                        abbreviated,
                        weight: 0,
                        penalty: expanded.penalty(hit.syllables()),
                    });
                }
            }
        }
        (scored, reliable)
    }
}

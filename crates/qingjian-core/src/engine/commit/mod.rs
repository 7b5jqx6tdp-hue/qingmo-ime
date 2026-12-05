//! 上屏：译词标注、按候选消耗缓冲区、对齐音节、学习与撤销、自动造词。

use super::alignment::Alignment;
use super::annotation::AnnotationReport;
use super::input_log::InputSource;
use super::learning::{EntryUpdate, Learner};
use super::{EXPLICIT_TRANSITION_WEIGHT, Engine, choice_key};
use crate::candidate::{Candidate, CandidateKind, CandidateList, Language};
use crate::correction::typo;
use crate::{parser, sentence};
use qingjian_dictionary::Dictionary;
use std::time::Instant;

mod chain;
mod intent;
mod last;
mod phonetic;
mod retraction;
mod spelling;
mod transition;

pub(super) use chain::CommitChain;
pub use intent::CommitIntent;
pub use last::LastCommit;
pub use spelling::InputSpelling;
pub use transition::Transition;

impl Engine {
    /// 给候选补上译文。与 [`Self::query`] 分开调用，平台层可以先画候选再补画译文。
    pub fn annotate(&self, list: &mut CandidateList) -> AnnotationReport {
        let start = Instant::now();
        let mut hits = 0;
        for candidate in &mut list.items {
            let mut text = candidate.text.as_str();
            let traditional_map = self.traditional_map.borrow();
            if self.traditional
                && let Some(simp) = traditional_map.get(text)
            {
                text = simp.as_str();
            }
            candidate.translation = match candidate.kind {
                CandidateKind::Custom(_) => None,
                // 英文候选按敲的大小写显示（Company / COMPANY），释义表键是小写
                CandidateKind::English => self.english_translator.translate(text).or_else(|| {
                    self.english_translator
                        .translate(&text.to_ascii_lowercase())
                }),
                _ => self.translator.translate(text).map(|mut translation| {
                    self.mark_fresh(&mut translation);
                    translation
                }),
            };
            if !self.translation_pos
                && let Some(translation) = &mut candidate.translation
            {
                for sense in translation.senses_mut() {
                    sense.part_of_speech = None;
                }
            }
            hits += usize::from(candidate.translation.is_some());
        }
        AnnotationReport {
            total: list.items.len(),
            hits,
            elapsed: start.elapsed(),
        }
    }

    /// 上屏：记入学习，从缓冲区消耗掉该候选对应的拼音，返回要提交给应用的文本。
    ///
    /// 上屏候选的译文而不是候选本身（壳里修饰键 + 数字）：学习、拼音消耗都和选了这个候选一样，
    /// 返回第 `sense` 条释义的译文（0 是第一条，日文不带注音）。候选没有那么多条释义时不动，返回 `None`。
    pub fn commit_translation(&mut self, candidate: &Candidate, sense: usize) -> Option<String> {
        if !self.positioned_receipt_valid(candidate) {
            return None;
        }
        let text = candidate
            .translation
            .as_ref()
            .and_then(|t| t.senses().get(sense))
            .map(|s| s.text.clone())?;
        let held = self.take_held();
        let lead = self.auto_space_before(&text);
        self.commit_with(
            candidate,
            InputSource::Translation,
            Some(sense),
            CommitIntent::Explicit,
        );
        let text = if lead { format!(" {text}") } else { text };
        // 应用里收到的是译文：退格计数与自动空格的上文都按译文算
        if let Some(last) = self.recent_commits.last_mut() {
            last.chars = text.chars().count();
            last.tail = text.chars().last();
        }
        Some(held + &text)
    }

    /// 候选比输入短时（`kaifazhe` 选了 开发），剩余拼音留在缓冲区，壳应接着 [`Self::query`]。
    /// 候选的最后一个音节比输入长时（`kaif` 选了 开发），把输入吃完。
    /// 开了自动空格（[`Self::set_auto_space`]）时与上文、候选内部的中西文交界都补好空格。
    pub fn commit(&mut self, candidate: &Candidate) -> String {
        self.commit_with_intent(candidate, CommitIntent::Explicit)
    }

    /// 默认确认仍提交相同文本，但不据此强化拼音候选或创建用户词。
    pub fn commit_default(&mut self, candidate: &Candidate) -> String {
        self.commit_with_intent(candidate, CommitIntent::Implicit)
    }

    pub fn commit_with_intent(&mut self, candidate: &Candidate, intent: CommitIntent) -> String {
        if self.positioned_aux_menu_active() || !self.positioned_receipt_valid(candidate) {
            return String::new();
        }
        if !self.held.is_empty() && !self.candidate_consumes_input(candidate) {
            return String::new();
        }
        let intent = if self.aux_filter().is_some_and(|code| !code.is_empty()) {
            CommitIntent::Explicit
        } else {
            intent
        };
        if self.hold_candidate(candidate, intent) {
            return String::new();
        }
        let held = self.take_held();
        held + &self.commit_immediate(candidate, intent)
    }

    pub(super) fn commit_immediate(
        &mut self,
        candidate: &Candidate,
        intent: CommitIntent,
    ) -> String {
        self.panel = None;
        let lead = self.auto_space_before(&candidate.text);
        let text = self.commit_with(candidate, InputSource::from(candidate.kind), None, intent);
        if lead { format!(" {text}") } else { text }
    }

    /// [`Self::commit`] 的内部形式：`source` 写进输入日志（上屏译词时不是候选本身），
    /// `used_sense` 是直接打出去的那条译词的序号（词汇记录里算「用过」）。
    pub(super) fn commit_with(
        &mut self,
        candidate: &Candidate,
        source: InputSource,
        used_sense: Option<usize>,
        intent: CommitIntent,
    ) -> String {
        if !self.candidate_consumes_input(candidate) {
            return String::new();
        }
        let traditional_text = candidate.text.clone();
        let mut candidate_owned = candidate.clone();
        if self.traditional
            && let Some(simp) = self.traditional_map.borrow().get(&candidate_owned.text)
        {
            candidate_owned.text = simp.clone();
        }
        let candidate = &candidate_owned;
        // 整句不是一个词，不记词频；按路径上的词逐条记转移（喂个人 n-gram），路径取自查询时保存的结果
        let sentence_words = (candidate.kind == CandidateKind::Sentence)
            .then(|| self.sentence_words(candidate))
            .flatten();
        let learn = intent == CommitIntent::Explicit || !self.phonetic;
        let mut updates = if learn {
            self.phonetic_updates(candidate, sentence_words.as_deref())
        } else {
            Vec::new()
        };
        // 一段拼音里的第一个词：记下整段的学习键，整段分几次选完时合起来看（见 [`Self::finish_buffer`]）；
        // `split` 表示这次上屏接在同一段拼音里前一次上屏之后
        let split = self.chain.same_buffer();
        if !split {
            let (_, key) = self.whole_scope();
            self.chain.begin_buffer(key);
        }
        if learn {
            self.chain.note_explicit();
        }
        let mut typos = Vec::new();
        let (consumed, input) = match candidate.kind {
            CandidateKind::Chinese => {
                let (consumed, input) = self.consumed_by(candidate);
                if learn {
                    self.learner.record(candidate);
                    self.learner.record_choice(&input, &candidate.text);
                    typos = self.accepted_typos(candidate);
                }
                (consumed, input)
            }
            // 形码的候选没有音节，对不上拼音；编码是整段一起敲的，上屏吃掉整个作用域
            CandidateKind::Code => {
                self.learner.record(candidate);
                let (consumed, input) = self.whole_scope();
                self.learner.record_choice(&input, &candidate.text);
                (consumed, input)
            }
            // 英文词带出的 emoji、颜文字、符号没有音节，和英文词一样对应整段作用域
            kind if kind.follows_word() && candidate.syllables.is_empty() => self.whole_scope(),
            CandidateKind::Sentence => {
                if learn {
                    typos = self.accepted_typos(candidate);
                }
                self.consumed_by(candidate)
            }
            // emoji、颜文字、符号按它对应词的音节消耗拼音，不记学习
            CandidateKind::Emoji | CandidateKind::Kaomoji | CandidateKind::Symbol => {
                self.consumed_by(candidate)
            }
            // 云端词是针对整段作用域要的（拼音可能有错，按音节对不上），上屏吃掉整段；词库里没有的记成用户词
            CandidateKind::Cloud => {
                let (consumed, input) = self.whole_scope();
                if learn {
                    self.learner.record(candidate);
                    self.learner.record_choice(&input, &candidate.text);
                }
                (consumed, input)
            }
            // 模型直接生成的整句没有音节对齐（`yongdockerbushuhenfangbian` 的 `docker` 不是拼音），
            // 按音节消耗拼音对不上，吃掉整段作用域；也因此没法拆成词记学习
            CandidateKind::Generated => self.whole_scope(),
            // 英文词与快捷候选对应整段作用域；选中的英文词记次数并进个人英文词表，下次同样的前缀它靠前
            CandidateKind::English | CandidateKind::Shortcut | CandidateKind::Custom(_) => {
                if candidate.kind == CandidateKind::English {
                    self.learner.record(candidate);
                    self.learner.learn_english(&candidate.text);
                }
                self.whole_scope()
            }
        };
        let spelling = matches!(
            candidate.kind,
            CandidateKind::Chinese | CandidateKind::Sentence | CandidateKind::Cloud
        )
        .then(|| self.input_spelling(consumed))
        .flatten();
        if matches!(
            candidate.kind,
            CandidateKind::Chinese | CandidateKind::Sentence
        ) {
            self.chain.record_choice_key(
                &input,
                self.adopts_equivalence(&candidate.syllables),
                spelling.clone(),
            );
        }
        self.apply_retraction(&input, &candidate.text, spelling.as_ref());
        self.forget_span_cache();
        self.recording.clear();
        for (typed, intended) in &typos {
            tracing::debug!(typed, intended, "记录敲错");
            self.learner.record_typo(typed, intended);
        }
        let mut keys =
            self.composition.scope()[..consumed.min(self.composition.scope().len())].to_owned();
        // 输入日志按实际敲键原样记：辅码态把触发键与码段接在拼音后面（"kaifa;kf"），
        // replay 逐键重喂时不需要任何特殊逻辑
        if let Some(code) = &self.aux_code
            && self.positioned.stage.is_none()
        {
            keys.push(self.aux_code_key);
            keys.push_str(code);
        }
        let log_id = self.log_commit(&keys, &candidate.text, source, Some(intent));
        if matches!(
            candidate.kind,
            CandidateKind::Chinese | CandidateKind::Sentence
        ) {
            self.chain.note_commit(log_id);
        }
        self.meter_commit(&candidate.text, source, false);
        // 上屏带译词的中文候选：那一刻用户看着这条译词，记进词汇（英文候选的中文释义不是学习语言，不记）
        if !self.private
            && candidate.kind != CandidateKind::English
            && let Some(translation) = &candidate.translation
        {
            for (index, sense) in translation.senses().iter().enumerate() {
                self.vocabulary.record_commit(
                    translation.language,
                    &sense.text,
                    used_sense == Some(index),
                );
            }
        }
        // 词库里有、释义表里没有的词：交给释义兜底在后台问云端，写进个人释义表，下次就有译词；私密输入中不问
        if matches!(
            candidate.kind,
            CandidateKind::Chinese | CandidateKind::Cloud | CandidateKind::Code
        ) && self.gloss_filler.is_enabled()
            && !self.private
            && self.translator.language() != Language::Chinese
            && self.translator.translate(&candidate.text).is_none()
        {
            self.gloss_filler
                .request(self.translator.language(), &candidate.text);
        }
        self.positioned_rebase(0..consumed, 0);
        self.composition.drain_prefix(consumed);
        // 上屏即收尾：码段清空、回初始态（数字键与「标点先上屏」都走这里）
        self.aux_code = None;
        let buffer_left = !self.composition.is_empty();
        match candidate.kind {
            CandidateKind::Chinese | CandidateKind::Cloud | CandidateKind::Code => {
                // 形码没有音节，`record_word` 里按音节数做的整段造词自然不会触发
                self.record_word(
                    &candidate.text,
                    &candidate.syllables,
                    if learn { EXPLICIT_TRANSITION_WEIGHT } else { 0 },
                    buffer_left,
                );
            }
            CandidateKind::Sentence => match sentence_words {
                Some(words) => {
                    // 句末的英文词（我想学好rust 的 rust）记进个人英文词表，和英文候选上屏一样
                    if let Some(word) = words.last().filter(|w| is_english_word(w)) {
                        self.learner.learn_english(&word.text);
                    }
                    // 紧接着同一段拼音里自选的词（`jidiaole` 选了 挤，剩下的 掉了 走整句）：接缝是用户自己定的，
                    // 第一个词的转移按自选记双份。不参与两词造词：我 + 的… 这种接缝太常见、转移计数早就够了，
                    // 会把 我的 一类造成用户词；整段合成词由 [`Self::finish_buffer`] 管
                    let junction = self.chain.same_buffer() && self.chain.previous().is_some();
                    let last = words.len() - 1;
                    for (index, word) in words.iter().enumerate() {
                        let times = if !learn {
                            0
                        } else if index == 0 && junction {
                            EXPLICIT_TRANSITION_WEIGHT
                        } else {
                            1
                        };
                        self.record_word(
                            &word.text,
                            &word.syllables,
                            times,
                            buffer_left || index < last,
                        );
                    }
                }
                None => self.chain.reset(),
            },
            CandidateKind::English
            | CandidateKind::Shortcut
            | CandidateKind::Custom(_)
            | CandidateKind::Emoji
            | CandidateKind::Kaomoji
            | CandidateKind::Symbol
            | CandidateKind::Generated => self.chain.reset(),
        }
        // 一次整句上屏里的几个词不算分段选，只有这段拼音经过至少两次上屏才合起来看
        let phrase = if split && !buffer_left && self.chain.buffer_explicit() {
            self.finish_buffer(&mut updates)
        } else {
            None
        };
        // 合成输入锚定第一个提交；整段重打换选时可一起退回所有片段和最后的合成词事件。
        if phrase.is_some()
            && let Some(start) = self.chain.first_commit()
            && let Some(combined) = self.chain.spelling().filter(|s| s.is_ambiguous()).cloned()
            && let Some(first) = self.recent_commits.iter_mut().find(|c| c.log_id == start)
        {
            first.spelling = Some(combined);
            first.group_end = Some(log_id);
        }
        let dynamic_event = self.learner.record_phonetic(&updates);
        self.punctuation.note_committed(&candidate.text);
        self.history.record(&candidate.text);
        let learned = matches!(
            candidate.kind,
            CandidateKind::Chinese
                | CandidateKind::Code
                | CandidateKind::Cloud
                | CandidateKind::Sentence
        );
        // 自动空格补在上屏文本里，退格撤销按补过空格的字数数；自定义短语与快捷候选是用户 / 规则给定的原文，不改
        let verbatim = matches!(
            candidate.kind,
            CandidateKind::Custom(_) | CandidateKind::Shortcut
        );
        let text = if self.auto_space && !verbatim {
            crate::spacing::space_inner(&traditional_text)
        } else {
            traditional_text
        };
        let commit = if learned {
            LastCommit {
                text: candidate.text.clone(),
                chars: text.chars().count(),
                tail: text.chars().last(),
                input,
                spelling,
                group_end: None,
                chosen: (learn
                    && matches!(
                        candidate.kind,
                        CandidateKind::Chinese | CandidateKind::Code | CandidateKind::Cloud
                    ))
                .then(|| candidate.text.clone()),
                transitions: std::mem::take(&mut self.recording),
                typos,
                erased: 0,
                log_id,
                phrase,
                dynamic_event,
            }
        } else {
            let mut plain = LastCommit::plain(&candidate.text);
            plain.chars = text.chars().count();
            plain.tail = text.chars().last();
            plain
        };
        self.remember_commit(commit);
        text
    }

    /// 同一输入缓冲区分次确认的完整答案；不把跨缓冲区相邻词自动拼起来。
    pub(super) fn finish_buffer(
        &mut self,
        updates: &mut Vec<EntryUpdate>,
    ) -> Option<(String, String)> {
        let words = self.chain.buffer_words();
        if words.len() < 2 {
            return None;
        }
        let text: String = words.iter().map(|(t, _)| t.as_str()).collect();
        let syllables: Vec<String> = words.iter().flat_map(|(_, s)| s.iter().cloned()).collect();
        let pinyin = syllables.join(" ");
        let key = self
            .chain
            .derived_key()
            .filter(|key| !key.is_empty())
            .unwrap_or_else(|| self.chain.buffer_key())
            .to_owned();
        if key.is_empty() || !EntryUpdate::valid(&text, &pinyin) {
            return None;
        }
        self.learner.record_choice(&key, &text);
        let candidate = Candidate {
            text: text.clone(),
            kind: CandidateKind::Chinese,
            syllables,
            reading: None,
            translation: None,
            aux_code: None,
            aux_hint: None,
        };
        updates.push(EntryUpdate {
            text: text.clone(),
            pinyin,
            commits: 1,
            new_word: !self.knows_word(&candidate),
        });
        Some((key, text))
    }

    /// 这个候选上屏算接受了哪些音节级敲错：词图里靠敲错变体对上的音节，加上整段纠错落在的那个音节（吃到了编辑处才算）。
    /// 双拼不记（键与全拼对不上）。
    pub(super) fn accepted_typos(&self, candidate: &Candidate) -> Vec<(String, String)> {
        let keys = self.composition.scope();
        if self.decode(keys).is_some() {
            return Vec::new();
        }
        match self
            .displayed_correction()
            .unwrap_or_else(|| self.active_correction(keys))
        {
            Some(c) => {
                let alignment = self.align(&c.corrected, &candidate.syllables);
                let mut typos = alignment.typos;
                typos.extend(c.typo_pair(alignment.consumed));
                typos
            }
            None => self.align(keys, &candidate.syllables).typos,
        }
    }

    /// 只使用展示候选时保存的路径，候选过期或来自生成模型时不猜测分词。
    pub(super) fn sentence_words(
        &self,
        candidate: &Candidate,
    ) -> Option<Vec<sentence::SentenceWord>> {
        self.sentence_evidence(candidate).map(|path| path.words)
    }

    /// 候选消耗多少作用域字节，以及按输入串记学习用的键（候选覆盖的那段全拼字母）。
    /// 纠错生效时按纠正后的拼音算，再按那处编辑换算回原串；双拼按解出的全拼算，再换算回键数。
    pub(super) fn consumed_by(&self, candidate: &Candidate) -> (usize, String) {
        let keys = self.composition.scope();
        if let Some(decoded) = self.decoded_for_reading(keys, &candidate.syllables) {
            let pinyin_len = self.align(decoded.pinyin(), &candidate.syllables).consumed;
            return (
                decoded.keys_for(pinyin_len),
                choice_key(decoded.pinyin(), pinyin_len),
            );
        }
        let consumed = match self
            .displayed_correction()
            .unwrap_or_else(|| self.active_correction(keys))
        {
            Some(c) => c
                .edit
                .to_original(self.align(&c.corrected, &candidate.syllables).consumed)
                .min(keys.len()),
            None => self.align(keys, &candidate.syllables).consumed,
        };
        (consumed, choice_key(keys, consumed))
    }

    /// 候选的音节逐个对到输入上：每个音节按原样 / 规范写法、模糊音或敲错变体（长的在前）、没打完的前缀消耗输入，
    /// 先找能把**每个音节都对上**的对齐（带回溯：`pingyin` 对 拼音 时 `pin` 原样只吃三个字母会剩下 `gyin`，
    /// 退回来按敲错变体 `ping` → `pin` 吃四个），找不到才退回逐个贪心对、对不上的地方停下。
    pub(super) fn align(&self, input: &str, syllables: &[String]) -> Alignment {
        let mut typos = Vec::new();
        self.align_full(input, 0, syllables, &mut typos)
            .unwrap_or_else(|| self.align_greedy(input, syllables))
    }

    /// 从 `pos` 起把剩下的音节全对上的第一种对齐（按每步的优先级深度优先）；对不上返回 `None`。
    fn align_full(
        &self,
        input: &str,
        pos: usize,
        syllables: &[String],
        typos: &mut Vec<(String, String)>,
    ) -> Option<Alignment> {
        let Some((syllable, remaining)) = syllables.split_first() else {
            return Some(Alignment {
                consumed: pos,
                typos: typos.clone(),
            });
        };
        let (rest, start) = self.rest_at(input, pos);
        for (len, typo) in self.syllable_steps(rest, syllable) {
            // 消耗完输入后还有音节没对：不算全对上（候选比敲的长）
            if start + len == input.len() && !remaining.is_empty() {
                continue;
            }
            if typo {
                typos.push((rest[..len].to_owned(), syllable.clone()));
            }
            let found = self.align_full(input, start + len, remaining, typos);
            if typo {
                typos.pop();
            }
            if found.is_some() {
                return found;
            }
        }
        None
    }

    /// 逐个贪心对：每个音节取第一种能对上的消耗，都对不上就取公共前缀，公共前缀也没有就停。
    fn align_greedy(&self, input: &str, syllables: &[String]) -> Alignment {
        let mut alignment = Alignment::default();
        let mut pos = 0;
        for syllable in syllables {
            let (rest, start) = self.rest_at(input, pos);
            if let Some((len, typo)) = self.syllable_steps(rest, syllable).into_iter().next() {
                if typo {
                    alignment
                        .typos
                        .push((rest[..len].to_owned(), syllable.clone()));
                }
                pos = start + len;
                continue;
            }
            let common = syllable
                .bytes()
                .zip(rest.bytes())
                .take_while(|(a, b)| a == b)
                .count();
            if common == 0 {
                break;
            }
            pos = start + common;
        }
        alignment.consumed = pos;
        alignment
    }

    /// `pos` 处这个音节能看到的输入段（到下一个 `'` 为止）与它的起点（跳过开头的 `'`）。
    fn rest_at<'a>(&self, input: &'a str, pos: usize) -> (&'a str, usize) {
        let start = if input[pos..].starts_with('\'') {
            pos + 1
        } else {
            pos
        };
        let rest = &input[start..];
        let rest = &rest[..rest.find('\'').unwrap_or(rest.len())];
        (rest, start)
    }

    /// 一个音节可以怎么消耗输入段 `rest`：(消耗字节数, 是否靠敲错变体)，按优先级排：
    /// 原样或规范写法（`lue` / `lve`）、模糊音或敲错变体（长的在前）、整段是这个音节没打完的前缀。
    fn syllable_steps(&self, rest: &str, syllable: &str) -> Vec<(usize, bool)> {
        let mut steps = Vec::new();
        let exact = rest.get(..syllable.len()).is_some_and(|typed| {
            typed == syllable
                || qingjian_dictionary::canonical_syllable(typed)
                    == qingjian_dictionary::canonical_syllable(syllable)
        });
        if exact {
            steps.push((syllable.len(), false));
        }
        // 没打完排在变体前面：`shijia` 选 时间 是 jian 没敲完，不是把 jian 敲成了 jia
        if !rest.is_empty() && rest.len() < syllable.len() && syllable.starts_with(rest) {
            steps.push((rest.len(), false));
        }
        for len in (1..=rest.len().min(parser::MAX_SYLLABLE_LEN)).rev() {
            if exact && len == syllable.len() {
                continue;
            }
            let typed = &rest[..len];
            if self.fuzzy.is_variant(typed, syllable) {
                steps.push((len, false));
            } else if typo::is_variant(typed, syllable) {
                steps.push((len, true));
            }
        }
        steps
    }

    /// 整段作用域对应的候选（英文词、云端词、快捷候选）：吃掉全部键，学习键是整段全拼。
    pub(super) fn whole_scope(&self) -> (usize, String) {
        let keys = self.composition.scope();
        let input = match self.decode(keys) {
            Some(decoded) => choice_key(decoded.pinyin(), decoded.pinyin().len()),
            None => choice_key(keys, keys.len()),
        };
        (keys.len(), input)
    }

    pub(super) fn input_spelling(&self, consumed: usize) -> Option<InputSpelling> {
        if !self.phonetic
            || self.code_scheme().is_some()
            || self.english_mode()
            || self.is_zhuyin_mode()
        {
            return None;
        }
        let layout = self.shuangpin.as_deref()?;
        if !layout.has_equivalences()
            && !self
                .chain
                .spelling()
                .is_some_and(InputSpelling::is_ambiguous)
            && !self
                .recent_commits
                .iter()
                .any(|c| c.spelling.as_ref().is_some_and(InputSpelling::is_ambiguous))
        {
            return None;
        }
        let raw = self.composition.scope();
        InputSpelling::capture(
            layout,
            &raw[..consumed.min(raw.len())],
            self.fuzzy,
            self.application(),
        )
    }

    /// 一个词上屏后保留兼容 ngram 记录并推进链；不在这里拼接相邻词。
    pub(super) fn record_word(
        &mut self,
        text: &str,
        syllables: &[String],
        times: u32,
        buffer_left: bool,
    ) {
        if times > 0 {
            self.learner
                .record_transition(self.chain.context(), text, times);
            self.recording
                .push(Transition::new(self.chain.context(), text, times));
        }
        self.chain.advance(text, syllables, buffer_left);
    }

    /// 主词库或用户词里是否已有这个词（同音节）。
    pub(super) fn knows_word(&self, candidate: &Candidate) -> bool {
        let syllables: Vec<&str> = candidate.syllables.iter().map(String::as_str).collect();
        if syllables.is_empty() {
            return true;
        }
        let known = |dictionary: &Dictionary| {
            dictionary
                .lookup(&syllables, false)
                .iter()
                .any(|hit| hit.exact && hit.text == candidate.text)
        };
        self.all_dictionaries().into_iter().any(known)
    }
}

/// 整句路径上的词是英文词（`woxiangxuehaorust` 的 rust）：不是占位音节、全是字母。
fn is_english_word(word: &sentence::SentenceWord) -> bool {
    !word.placeholder && !word.text.is_empty() && word.text.bytes().all(|b| b.is_ascii_alphabetic())
}

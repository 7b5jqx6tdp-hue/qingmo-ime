//! 词图上的最优路径：bigram Viterbi + 束搜索。
//!
//! 状态只按前一个词分（束宽内），个人三元要的前二词取前驱节点的回指（它那条最优路径上的前一个词）：
//! 不扩状态，代价是三元上下文是近似的，个人数据量下够用。

mod beam;
mod node;
use node::Node;

use qingjian_dictionary::{Dictionary, Match, SyllablePattern};

use crate::ranking::{EntryScore, dynamics::GRAMMAR_FALLBACK};
use crate::sentence::{
    ABBREVIATED_SPAN_CANDIDATES, BEAM_WIDTH, Context, Conversion, LanguageModel,
    MAX_WORD_SYLLABLES, MIN_PARTIAL_LETTERS, NoLanguageModel, Personal, SPAN_CANDIDATES,
    SentenceWord, SpanCache, SpanConstraint, SpanWord, transition_log_prob,
};

/// 词库里没有的孤立音节（罕见音节没有单字）按这个 log 概率兜底，让路径总能走通。
const UNKNOWN_LOG_PROB: f64 = -30.0;

/// 多句搜索保留三倍前驱余量，但不能随请求数量无限增大。
const MAX_MULTI_PATH_BEAM: usize = 48;

/// 把音节序列转成最可能的词序列。`positions` 每个位置是若干写法（第一种是敲的，其余是模糊音 / 敲错变体），
/// `cost(位置, 命中的音节)` 是那个位置命中这种写法要扣的分（敲的原样 0），
/// `weight` 是完整读音对应的动态词条权重，`personal` 是个人 n-gram 与插值参数（没有个人数据就传 [`Personal::NONE`]），`cache` 是格子候选的缓存
/// （调用方保证它与词库、`weight`、`personal`、`cost` 一致，这些一变就清）。
///
/// 简拼位置（`w x q`）按前缀取词：每个格子的候选会多得多，由语言模型在路径上分辨。
/// 全拼句子末尾的前缀太短时不算它（多半是没打完的音节）；前面已有简拼的句子里末尾单字母就是一个音节。
pub fn convert(
    dictionaries: &[&Dictionary],
    positions: &[Vec<SyllablePattern<'_>>],
    model: &dyn LanguageModel,
    personal: Personal<'_>,
    weight: impl Fn(&str, &str) -> Option<f64>,
    cost: impl Fn(usize, &str) -> f64,
    cache: &mut SpanCache,
) -> Option<Conversion> {
    convert_with(
        dictionaries,
        positions,
        false,
        model,
        personal,
        weight,
        cost,
        cache,
    )
}

/// 同 [`convert`]，但全拼句子末尾的单字母也当一个音节读（`huo z…` → 或者）：
/// 给「整段拼音读法」与别的读法比分用，比分要两边覆盖同样多的字母。
pub fn convert_whole(
    dictionaries: &[&Dictionary],
    positions: &[Vec<SyllablePattern<'_>>],
    model: &dyn LanguageModel,
    personal: Personal<'_>,
    weight: impl Fn(&str, &str) -> Option<f64>,
    cost: impl Fn(usize, &str) -> f64,
    cache: &mut SpanCache,
) -> Option<Conversion> {
    convert_with(
        dictionaries,
        positions,
        true,
        model,
        personal,
        weight,
        cost,
        cache,
    )
}

/// [`convert`] 与 [`convert_whole`] 的共同实现，`keep_partial` 选哪种；只要最优的一条。
#[allow(clippy::too_many_arguments)]
pub fn convert_with(
    dictionaries: &[&Dictionary],
    positions: &[Vec<SyllablePattern<'_>>],
    keep_partial: bool,
    model: &dyn LanguageModel,
    personal: Personal<'_>,
    weight: impl Fn(&str, &str) -> Option<f64>,
    cost: impl Fn(usize, &str) -> f64,
    cache: &mut SpanCache,
) -> Option<Conversion> {
    convert_paths(
        dictionaries,
        positions,
        keep_partial,
        1,
        model,
        personal,
        weight,
        cost,
        cache,
    )
    .into_iter()
    .next()
}

/// 得分最高的前 `k` 条路径（最多束宽条，按得分降序，文本相同的只留一条）：给重打分用。
#[allow(clippy::too_many_arguments)]
pub fn convert_paths(
    dictionaries: &[&Dictionary],
    positions: &[Vec<SyllablePattern<'_>>],
    keep_partial: bool,
    k: usize,
    model: &dyn LanguageModel,
    personal: Personal<'_>,
    weight: impl Fn(&str, &str) -> Option<f64>,
    cost: impl Fn(usize, &str) -> f64,
    cache: &mut SpanCache,
) -> Vec<Conversion> {
    convert_paths_constrained(
        dictionaries,
        positions,
        keep_partial,
        k,
        model,
        personal,
        weight,
        cost,
        cache,
        None,
    )
}

/// 与普通词图相同，但在格子截断之前应用约束。缓存签名只包括格子内相对位置。
#[allow(clippy::too_many_arguments)]
pub fn convert_paths_constrained(
    dictionaries: &[&Dictionary],
    positions: &[Vec<SyllablePattern<'_>>],
    keep_partial: bool,
    k: usize,
    model: &dyn LanguageModel,
    personal: Personal<'_>,
    weight: impl Fn(&str, &str) -> Option<f64>,
    cost: impl Fn(usize, &str) -> f64,
    cache: &mut SpanCache,
    constraint: Option<&dyn SpanConstraint>,
) -> Vec<Conversion> {
    let Some((last, head)) = positions.split_last() else {
        return Vec::new();
    };
    let Some(&last) = last.first() else {
        return Vec::new();
    };
    let abbreviated_head = head.iter().any(|p| p.first().is_none_or(|t| !t.complete));
    let positions = if keep_partial
        || last.complete
        || abbreviated_head
        || last.text.len() >= MIN_PARTIAL_LETTERS
    {
        positions
    } else {
        head
    };
    let n = positions.len();
    if n == 0 || k == 0 {
        return Vec::new();
    }
    let beam_width = if k > 1 {
        BEAM_WIDTH.max(k.saturating_mul(3).min(MAX_MULTI_PATH_BEAM))
    } else {
        BEAM_WIDTH
    };
    // nodes[i]：覆盖前 i 个音节、以某个词结尾的部分路径；nodes[0] 是虚拟起点
    let mut nodes: Vec<Vec<Node>> = (0..=n).map(|_| Vec::new()).collect();
    nodes[0].push(Node {
        start: 0,
        text: String::new(),
        syllables: Vec::new(),
        score: 0.0,
        static_score: 0.0,
        back: 0,
        placeholder: false,
        penalty: 0.0,
    });
    for start in 0..n {
        beam::prune(&mut nodes, start, beam_width, k > 1);
        if nodes[start].is_empty() {
            continue;
        }
        let mut any = false;
        for end in start + 1..=n.min(start + MAX_WORD_SYLLABLES) {
            let span = &positions[start..end];
            let mut key = SpanCache::key(span);
            if let Some(filter) = constraint {
                key.push_str(&filter.signature(start, end));
            }
            let hits = cache.get_or_insert_with(key, || {
                span_candidates(dictionaries, span, start, &weight, &cost, constraint)
            });
            if hits.is_empty() {
                continue;
            }
            any = true;
            for hit in hits.iter() {
                let entry = hit.entry;
                // 多句搜索不能把同一后续词的不同前半句合并掉。
                for (score, back) in predecessors(
                    &nodes,
                    start,
                    &hit.text,
                    model,
                    personal,
                    GRAMMAR_FALLBACK,
                    k > 1,
                ) {
                    let previous = &nodes[start][back];
                    let penalty = previous.penalty + hit.penalty;
                    let grammar = model
                        .log_prob((start > 0).then_some(previous.text.as_str()), &hit.text)
                        .unwrap_or(GRAMMAR_FALLBACK);
                    let static_score = previous.static_score + entry.system + grammar;
                    nodes[end].push(Node {
                        start,
                        text: hit.text.clone(),
                        syllables: hit.syllables.clone(),
                        score: score + entry.value() - hit.penalty,
                        static_score,
                        back,
                        placeholder: false,
                        penalty,
                    });
                }
            }
        }
        // 这个音节连单字都查不到：用音节本身占位，别让整句断掉
        if !any && constraint.is_none_or(|filter| filter.signature(start, start + 1).is_empty()) {
            let text = positions[start][0].text;
            let (score, back) = best_predecessor(
                &nodes,
                start,
                text,
                &NoLanguageModel,
                Personal::NONE,
                UNKNOWN_LOG_PROB,
            );
            let penalty = nodes[start][back].penalty;
            let static_score = nodes[start][back].static_score + UNKNOWN_LOG_PROB;
            nodes[start + 1].push(Node {
                start,
                text: text.to_owned(),
                syllables: vec![text.to_owned()],
                score,
                static_score,
                back,
                placeholder: true,
                penalty,
            });
        }
    }
    beam::prune(&mut nodes, n, beam_width, k > 1);
    let mut paths: Vec<Conversion> = Vec::with_capacity(k.min(nodes[n].len()));
    for index in 0..nodes[n].len() {
        if paths.len() >= k {
            break;
        }
        let conversion = backtrack(&nodes, n, index);
        if !paths.iter().any(|p| p.text == conversion.text) {
            paths.push(conversion);
        }
    }
    paths
}

/// 从 `nodes[position][index]` 回溯出整条路径。
fn backtrack(nodes: &[Vec<Node>], mut position: usize, mut index: usize) -> Conversion {
    let score = nodes[position][index].score;
    let static_score = nodes[position][index].static_score;
    let penalty = nodes[position][index].penalty;
    let mut words: Vec<SentenceWord> = Vec::new();
    while position > 0 {
        let node = &nodes[position][index];
        words.push(SentenceWord {
            text: node.text.clone(),
            syllables: node.syllables.clone(),
            placeholder: node.placeholder,
        });
        position = node.start;
        index = node.back;
    }
    words.reverse();
    let mut text = String::new();
    let mut syllables = Vec::new();
    for word in &words {
        text.push_str(&word.text);
        syllables.extend(word.syllables.iter().cloned());
    }
    Conversion {
        rescore: None,
        text,
        syllables,
        words,
        score,
        static_score,
        penalty,
    }
}

/// 格子按共享词条权重减拼写代价裁剪；动态词与静态词使用同一尺度，不叠加旧次数。
/// 去重保留读音，以免多音字的动态权重串到其他读法。
/// 格子里有简拼位置时命中的是一大片不同读音的词，多留一些让语言模型去挑。
fn span_candidates(
    dictionaries: &[&Dictionary],
    span: &[Vec<SyllablePattern<'_>>],
    start: usize,
    weight: &impl Fn(&str, &str) -> Option<f64>,
    cost: &impl Fn(usize, &str) -> f64,
    constraint: Option<&dyn SpanConstraint>,
) -> Vec<SpanWord> {
    let alternatives = span.iter().any(|p| p.len() > 1);
    let penalty_of = |m: &Match<'_>| {
        if !alternatives {
            return 0.0;
        }
        m.syllables()
            .enumerate()
            .map(|(index, syllable)| cost(start + index, syllable))
            .sum::<f64>()
    };
    // 得分先算好再排：单字母简拼的格子能命中几千条，比较器里每次查两张表会让排序占掉十几毫秒
    // 词频 0 的生僻字不进词图，用户自己选过的除外：`keneng` 按 `ken eng` 切时有了 鞥 就会读出 肯鞥，压过敲错边读出的 可能
    let mut scored: Vec<(f64, f64, Match<'_>, EntryScore)> = dictionaries
        .iter()
        .flat_map(|d| d.lookup_exact_alt(span))
        .filter(|m| constraint.is_none_or(|filter| filter.accepts(start, m.text, m.pinyin)))
        .filter_map(|m| {
            let entry = EntryScore::new(m.frequency, weight(m.text, m.pinyin));
            if m.frequency == 0 && entry.user.is_none() {
                return None;
            }
            let penalty = penalty_of(&m);
            let score = entry.value() - penalty;
            Some((score, penalty, m, entry))
        })
        .collect();
    scored.sort_by(|a, b| {
        b.0.total_cmp(&a.0)
            .then_with(|| a.2.text.cmp(b.2.text))
            .then_with(|| a.2.pinyin.cmp(b.2.pinyin))
    });
    let mut seen = std::collections::HashSet::new();
    scored.retain(|(_, _, hit, _)| seen.insert((hit.text, hit.pinyin)));
    let abbreviated = span.iter().any(|p| p.iter().any(|t| !t.complete));
    scored.truncate(if abbreviated {
        ABBREVIATED_SPAN_CANDIDATES
    } else {
        SPAN_CANDIDATES
    });
    scored
        .into_iter()
        .map(|(_, penalty, hit, entry)| SpanWord {
            text: hit.text.to_owned(),
            syllables: hit.syllables().map(str::to_owned).collect(),
            frequency: hit.frequency,
            entry,
            penalty,
        })
        .collect()
}

/// 在 `nodes[start]` 的前驱里挑让 `word` 得分最高的那条，返回 (累计得分, 前驱下标)。
/// 转移概率先问静态模型（不认识就用词库兜底值），再与个人 n-gram 插值；前二词是前驱自己的前驱（回指）。
fn best_predecessor(
    nodes: &[Vec<Node>],
    start: usize,
    word: &str,
    model: &dyn LanguageModel,
    personal: Personal<'_>,
    fallback: f64,
) -> (f64, usize) {
    let mut best = (f64::NEG_INFINITY, 0);
    for (index, previous) in nodes[start].iter().enumerate() {
        let context = predecessor_context(nodes, start, index);
        let score = previous.score + transition_log_prob(model, personal, context, word, fallback);
        if score > best.0 {
            best = (score, index);
        }
    }
    best
}

fn predecessor_context(nodes: &[Vec<Node>], start: usize, index: usize) -> Context<'_> {
    let previous = &nodes[start][index];
    if start == 0 {
        Context::START
    } else {
        Context {
            previous: Some(previous.text.as_str()),
            earlier: (previous.start > 0)
                .then(|| nodes[previous.start][previous.back].text.as_str()),
        }
    }
}

fn predecessors(
    nodes: &[Vec<Node>],
    start: usize,
    word: &str,
    model: &dyn LanguageModel,
    personal: Personal<'_>,
    fallback: f64,
    multiple: bool,
) -> Vec<(f64, usize)> {
    if !multiple {
        return vec![best_predecessor(
            nodes, start, word, model, personal, fallback,
        )];
    }
    nodes[start]
        .iter()
        .enumerate()
        .map(|(index, previous)| {
            (
                previous.score
                    + transition_log_prob(
                        model,
                        personal,
                        predecessor_context(nodes, start, index),
                        word,
                        fallback,
                    ),
                index,
            )
        })
        .collect()
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod prefix_tests;

#[cfg(test)]
mod context_tests;

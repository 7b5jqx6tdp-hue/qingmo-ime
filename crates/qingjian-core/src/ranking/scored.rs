//! 查询保留的实际词库命中与匹配证据。

use std::cmp::Reverse;

use qingjian_dictionary::Match;

/// 一条待排序的词库命中。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Scored<'a> {
    /// 词库命中，含词、拼音、词频与是否精确。
    pub hit: Match<'a>,

    /// 本次 all_dictionaries 中的真实来源下标。
    pub source: usize,

    pub corrected: bool,

    pub user_weight: Option<f64>,

    /// 最终评分入口计算的值，供证据读取，不再次计算。
    pub score: f64,

    /// 输入的最后一个音节是完整的，且与词的对应音节相同（而非前缀扩展）。
    pub full_last: bool,

    /// 词覆盖了输入开头多少个字母（不含 `'`）。按字母而不是音节算，不同切分之间才可比：
    /// `xian` 的 先（1 音节）和 西安（2 音节）覆盖同样 4 个字母。前缀词（`kaifazhe` → 开发）覆盖得少。
    pub coverage: usize,

    /// 切分里非末尾的简拼音节数（`kai f a` 是 1，`kai fa` 是 0）：越少越像用户敲的原话，
    /// 否则 `kaifa` 会因 `kai f a` 这种切法让 开放啊 排到 开放 前面。
    pub abbreviated: usize,

    /// 用户选择过的次数，来自 Learner。
    pub weight: u32,

    /// 靠模糊音 / 敲错变体命中的代价（某个音节与敲的不同；0 是敲的原样）：从上下文得分里扣掉，
    /// 预选时词频按 e^(-代价) 打折，同分排在原样命中后面。
    pub penalty: f64,
}

/// 预选键：结构项之后按有上限的学习加分与词库词频，命中太多时先用它砍到够排的量（不必算上下文得分）。
/// 打包成一个整数、越大越靠前：单字母简拼一键命中几万条，逐条比元组太慢。
/// 位从高到低：精确(1) 覆盖字母数(8) 简拼数的补(8) 末音节完整(1) 保留(32) 打折后词频(32) 原样命中(1) 字数的补(8)；
/// 与 [`SortKey`] 的前几项同序，只是不拿文本做最后的平手项（预选边界上的平手谁留下无所谓）。
pub type PreselectKey = u128;

/// 排序键，越小越靠前。元组的顺序即排序规则，见模块文档；第五项是含有界学习加分的上下文得分（保持 f64 全精度的有序整数键）。文本借自词库，键可以脱离 `Scored` 存放。
pub type SortKey<'a> = (
    Reverse<bool>,
    Reverse<usize>,
    usize,
    Reverse<bool>,
    Reverse<bool>,
    Reverse<i64>,
    bool,
    usize,
    &'a str,
    Reverse<u32>,
    usize,
    &'a str,
);

impl<'a> Scored<'a> {
    /// 命中不是敲的原样（模糊音或敲错变体）。
    pub fn altered(&self) -> bool {
        self.corrected || self.penalty > 0.0
    }

    /// 完整编码覆盖当前作用域且没有纠错；简拼和模糊音不冒充纠错。
    pub fn reliable_for(&self, letters: usize) -> bool {
        self.hit.exact && self.coverage == letters && !self.corrected
    }

    pub(super) fn preselect_key(&self) -> PreselectKey {
        let system = f64::from(self.hit.frequency);
        let frequency = (self
            .user_weight
            .map_or(system, |user| (user.exp() * 1e8).max(system))
            * (super::weight_bonus(self.weight) - self.penalty).exp())
        .min(f64::from(u32::MAX)) as u32;
        let chars = u128::from(u8::try_from(self.hit.text.chars().count()).unwrap_or(u8::MAX));
        let coverage = u128::from(u8::try_from(self.coverage).unwrap_or(u8::MAX));
        let abbreviated = u128::from(u8::try_from(self.abbreviated).unwrap_or(u8::MAX));
        (u128::from(self.hit.exact) << 90)
            | (coverage << 82)
            | ((0xFF - abbreviated) << 74)
            | (u128::from(self.full_last) << 73)
            | (u128::from(self.user_weight.is_some() && !self.corrected) << 41)
            | (u128::from(frequency) << 9)
            | (u128::from(!self.altered()) << 8)
            | (0xFF - chars)
    }

    /// `score` 是上下文得分（log 概率，已含有界学习加分与模糊音 / 敲错扣分）。
    pub(super) fn key(&self, score: f64) -> SortKey<'a> {
        (
            Reverse(self.hit.exact),
            Reverse(self.coverage),
            self.abbreviated,
            Reverse(self.full_last),
            Reverse(self.user_weight.is_some() && !self.corrected),
            // 与 f64::total_cmp 相同的单调整数键，保留毫分以下的词权重差异。
            Reverse({
                let bits = score.to_bits() as i64;
                bits ^ (((bits >> 63) as u64 >> 1) as i64)
            }),
            self.altered(),
            self.hit.text.chars().count(),
            self.hit.text,
            Reverse(self.hit.frequency),
            self.source,
            self.hit.pinyin,
        )
    }
}

//! 词图格子在裁剪前使用的硬约束，以及相对位置缓存签名。
pub trait SpanConstraint {
    fn signature(&self, start: usize, end: usize) -> String;
    fn accepts(&self, start: usize, text: &str, pinyin: &str) -> bool;
}

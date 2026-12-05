//! 词码规则：从单字码按 Rime 风格公式推导词码。

mod formula;
mod pick;
mod rules;
pub use rules::WordRules;
#[cfg(test)]
mod tests;

//! 同一张辅码表的附加拆分描述；不参与码查询、词码推导和排序。

mod decomposition;
mod table;

pub use table::HintedTable;

#[cfg(test)]
mod tests;

//! 候选窗口的排布：emoji 连续放在每页末尾，云联想只补进第一页。
//!
//! 云端词晚到几百毫秒到一秒。以前它插在本地候选第二位，用户看着 2 号按下去的一瞬间 2 号被云端词顶掉，选错。
//! 普通候选每页最多三个 emoji，从最后一格往前连续排列；短页按实际末尾放，固定短语占住页尾时 emoji 顺延。
//! 云端词填在第一页 emoji 之前，普通字词顺延到后页；`cloud_insertion_start` 给出可能变化的最早格，壳据此避开正在选择的候选。
//! 符号面板走 `for_panel`，保留分类顺序。普通候选与云端词都不预留空位，只有固定短语可能留下空格。
//! 这是展示规则不是排序规则，但 CLI 与各平台壳都要用同一套，所以放在 Core。

mod candidate_layout;
mod cell;
mod grid;

pub use candidate_layout::CandidateLayout;
pub use cell::Cell;
pub use grid::{GRID_ROWS, Grid, MAX_CELL_EMS};

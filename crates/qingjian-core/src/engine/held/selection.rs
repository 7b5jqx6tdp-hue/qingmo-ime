//! 一次尚未确认的分段选择及当时的查询证据。

use crate::Language;
use crate::candidate::Candidate;
use crate::composition::Composition;
use crate::correction::Correction;
use crate::engine::commit::{CommitChain, CommitIntent};
use crate::engine::query::QuerySnapshot;

#[derive(Clone)]
pub(in crate::engine) struct HeldSelection {
    pub candidate: Candidate,

    pub intent: CommitIntent,

    pub shuangpin: Option<std::sync::Arc<crate::shuangpin::Layout>>,

    pub zhuyin: bool,

    pub phonetic: bool,

    pub traditional: bool,

    pub stored_text: Option<String>,

    pub keys: Composition,

    pub before: Composition,

    pub chain: CommitChain,

    pub snapshot: Option<QuerySnapshot>,

    pub correction: Option<(String, Option<Correction>)>,

    pub aux: Option<String>,

    pub positioned: crate::engine::aux_code::positioned::PositionedState,

    pub displayed: Vec<(Language, String)>,
}

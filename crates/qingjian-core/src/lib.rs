//! 青简输入法内核。
//!
//! 平台无关：词库、拼音解析、候选生成、排序、学习与翻译的接口全部在这里。
//! 平台层（IMK / TSF / IBus-Fcitx）只负责把按键喂给 [`Engine`]、把候选画出来。
//! 判断标准：换掉 IMK 换成 TSF，不应该需要改这里的任何一行。

pub mod candidate;
pub mod chord;
pub mod code_scheme;
pub use code_scheme::CodeScheme;
pub mod composition;
pub mod correction;
pub mod custom_phrase;
pub mod emoji;
pub mod engine;
pub mod english;
pub mod fuzzy;
pub mod history;
pub mod panel;
pub mod parser;
pub mod punctuation;
pub mod ranking;
pub mod root_chart;
pub mod sentence;
pub mod shortcut;
pub mod shuangpin;
pub mod spacing;
pub mod storage;
pub mod zhuyin;

pub use custom_phrase::CustomPhrase;

pub use candidate::{
    AuxHintMode, Candidate, CandidateKind, CandidateLayout, CandidateList, Cell, GRID_ROWS, Grid,
    Language, MAX_CELL_EMS, PartOfSpeech, Sense, Translation,
};
pub use composition::Composition;
pub use correction::Correction;
pub use emoji::EmojiTable;
pub use engine::{
    AnnotationReport, AuxMatchMode, AuxSegment, BOOKS, Book, CloudWord, CommitEntry, CommitIntent,
    DEFAULT_AUX_CODE_KEY, DynamicEntry, Engine, EngineSession, EntryUpdate, FRESH_UNTIL,
    FilledGloss, FlykeyFeedback, Forgotten, GlossFiller, INPUT_LOG_VERSION, InputLogEntry,
    InputLogger, InputSource, Learner, LevelCount, LocalAuxConstraint, MarkedKind, MarkedSegment,
    ModeKeys, NEURAL_MARGIN, NEURAL_WEIGHT, NoGlossFiller, NoInputLogger, NoLearner, NoPredictor,
    NoTranslator, NoUsageMeter, NoVocabularyTracker, PositionedAuxEvidence, PositionedAuxKeys,
    PositionedAuxView, Prediction, PredictionKind, PredictionPolicy, PredictionRequest, Predictor,
    QUESTION_PREFIX, Query, RESCORE_CONTEXT_CHARS, RawPreedit, SearchEvidence, SurroundingText,
    Timings, Translator, Usage, UsageMeter, UsageSummary, VocabularySummary, VocabularyTracker,
    book_scale, is_valid_aux_code_key,
};
pub use fuzzy::FuzzyRules;
pub use history::InputHistory;
pub use panel::{PANEL_COLUMNS, PanelGroup, PanelSection, SymbolPanel};
pub use parser::{ParseError, Segmentation};
pub use punctuation::Punctuation;
pub use qingjian_dictionary as dictionary;
pub use shuangpin::{Layout as ShuangpinLayout, Scheme as ShuangpinScheme};

mod traditional_variant;
pub use traditional_variant::TraditionalVariant;

//! 报告必须保留真实候选和分词证据，不能因评估写入选择或覆盖已有文件。

use super::run;
use crate::args::Args;
use clap::Parser;
use qingjian_core::{AuxMatchMode, Engine, ShuangpinScheme};
use qingjian_dictionary::{AuxCodeTable, Dictionary};
use std::{
    fs,
    sync::Arc,
    time::{SystemTime, UNIX_EPOCH},
};

#[test]
fn report_requires_explicit_inputs_and_configuration() {
    assert!(Args::try_parse_from(["cli", "--query-output", "out.jsonl", "ni"]).is_err());
    assert!(
        Args::try_parse_from([
            "cli",
            "--query-output",
            "out.jsonl",
            "--config",
            "isolated.toml"
        ])
        .is_err()
    );
    assert!(
        Args::try_parse_from([
            "cli",
            "--query-output",
            "out.jsonl",
            "--config",
            "isolated.toml",
            "--predict",
            "ni"
        ])
        .is_err()
    );
}

#[test]
fn report_uses_aux_input_and_retains_actual_sources_without_committing() {
    let root = std::env::temp_dir().join(format!(
        "qingmo-query-report-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&root).unwrap();
    let output = root.join("result.jsonl");
    let mut engine = Engine::new(
        Dictionary::parse("我\two\t9000\n想\txiang\t9000\n去\tqu\t9000\n公园\tgong yuan\t8000\n")
            .unwrap(),
    )
    .with_aux_codes(vec![Arc::new(
        AuxCodeTable::parse("公\tbs\n园\tky\n").unwrap(),
    )]);
    engine.set_aux_enabled(true);
    engine.set_aux_match_mode(AuxMatchMode::AnyChar);
    engine.set_shuangpin(Some(ShuangpinScheme::Ziranma));
    run(
        &mut engine,
        &["woxdqugsyr;ky".into(), "wo|xd".into()],
        &output,
        9,
    )
    .unwrap();
    let raw = fs::read_to_string(&output).unwrap();
    let rows: Vec<serde_json::Value> = raw
        .lines()
        .map(|s| serde_json::from_str(s).unwrap())
        .collect();
    assert_eq!(rows[0]["candidates"][0]["candidate"]["text"], "我想去公园");
    assert_eq!(rows[0]["candidates"][0]["candidate"]["kind"], "Sentence");
    assert_eq!(
        rows[0]["candidates"][0]["sentence"]["words"]
            .as_array()
            .unwrap()
            .len(),
        4
    );
    assert_eq!(rows[1]["candidates"][0]["candidate"]["text"], "我");
    assert!(!engine.composition().is_empty());
    assert!(run(&mut engine, &["wo".into()], &output, 9).is_err());
    assert_eq!(fs::read_to_string(&output).unwrap(), raw);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn search_experiment_requires_a_reranker_and_rejects_replacement_modes() {
    assert!(Args::try_parse_from(["cli", "--search-model", "lm.qj"]).is_err());
    assert!(
        Args::try_parse_from(["cli", "--search-model", "lm.qj", "--neural", "model.qjm"]).is_ok()
    );
    assert!(
        Args::try_parse_from([
            "cli",
            "--search-model",
            "lm.qj",
            "--neural",
            "model.qjm",
            "--legacy-model"
        ])
        .is_err()
    );
}

#[test]
fn dictionary_search_requires_a_reranker_and_keeps_primary_model_separate() {
    assert!(Args::try_parse_from(["cli", "--dictionary-search"]).is_err());
    assert!(Args::try_parse_from(["cli", "--dictionary-search", "--neural", "model.qjm"]).is_ok());
    assert!(
        Args::try_parse_from([
            "cli",
            "--dictionary-search",
            "--neural",
            "model.qjm",
            "--legacy-model"
        ])
        .is_err()
    );
}

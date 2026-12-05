//! 资源优先级、加载成功/失败和关闭时的迟到结果隔离。

use super::{CandidateSearch, SearchState, find_candidate_search};
use crate::BigramModel;
use qingjian_core::Engine;
use qingjian_dictionary::Dictionary;
use qingjian_format::Metadata;
use std::path::PathBuf;
use std::time::{Duration, Instant};

fn directory(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("qingmo-search-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn engine() -> Engine {
    Engine::new(Dictionary::parse("我\two\t10000\n").unwrap())
}

fn settle(search: &mut CandidateSearch, engine: &mut Engine) {
    let started = Instant::now();
    while search.loading() {
        search.poll(engine);
        assert!(started.elapsed() < Duration::from_secs(2));
        std::thread::sleep(Duration::from_millis(1));
    }
}

#[test]
fn resource_choice_prefers_user_and_does_not_reuse_the_primary_language_model() {
    let dir = directory("paths");
    let user = dir.join("user");
    let bundled = dir.join("bundled-models");
    std::fs::create_dir_all(&user).unwrap();
    std::fs::write(user.join("lm.qj"), b"old primary").unwrap();
    assert_eq!(find_candidate_search(Some(&user), &bundled), None);
    let package = bundled.join("candidate-search/lm.qj");
    let personal = user.join("models/candidate-search/lm.qj");
    for path in [&package, &personal] {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, b"fixture").unwrap();
    }
    assert_eq!(find_candidate_search(Some(&user), &bundled), Some(personal));
    assert_eq!(find_candidate_search(None, &bundled), Some(package));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn background_loading_is_optional_and_can_be_unloaded() {
    let dir = directory("valid");
    let file = dir.join("lm.qj");
    BigramModel::parse("我\t100\n", "<s>\t我\t100\n")
        .unwrap()
        .write_qj(&file, &Metadata::default())
        .unwrap();
    let mut engine = engine();
    let mut search = CandidateSearch::default();
    search.configure(&mut engine, false, true, Some(file.clone()));
    assert!(!engine.has_search_model());
    assert!(!search.loading());
    search.configure(&mut engine, true, true, Some(file.clone()));
    assert_eq!(search.state(), &SearchState::Loading);
    settle(&mut search, &mut engine);
    assert_eq!(search.state(), &SearchState::Ready);
    assert!(engine.has_search_model());
    search.configure(&mut engine, false, true, Some(file));
    assert!(!engine.has_search_model());
    assert_eq!(search.state(), &SearchState::Disabled);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn missing_and_corrupt_resources_leave_the_engine_available() {
    let dir = directory("corrupt");
    let file = dir.join("lm.qj");
    std::fs::write(&file, b"invalid resource").unwrap();
    let mut engine = engine();
    let mut search = CandidateSearch::default();
    search.configure(&mut engine, true, true, None);
    assert_eq!(search.state(), &SearchState::Missing);
    search.configure(&mut engine, true, true, Some(file));
    settle(&mut search, &mut engine);
    assert!(matches!(search.state(), SearchState::Failed(_)));
    assert!(!engine.has_search_model());
    engine.set_input("wo");
    assert_eq!(engine.query().unwrap().candidates.items[0].text, "我");
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn disabling_while_loading_rejects_the_old_result() {
    let dir = directory("cancel");
    let file = dir.join("lm.qj");
    BigramModel::default()
        .write_qj(&file, &Metadata::default())
        .unwrap();
    let mut engine = engine();
    let mut search = CandidateSearch::default();
    search.configure(&mut engine, true, true, Some(file.clone()));
    search.configure(&mut engine, false, true, Some(file));
    assert!(!search.poll(&mut engine));
    assert!(!engine.has_search_model());
    assert_eq!(search.state(), &SearchState::Disabled);
    // 工作线程可能仍在映射，文件由临时目录管理，不提前删除。
}

#[test]
fn dictionary_only_needs_no_resource_and_is_fully_disabled_by_the_switch() {
    let mut engine = engine();
    let mut search = CandidateSearch::default();
    search.configure(
        &mut engine,
        true,
        false,
        Some(PathBuf::from("unused-resource")),
    );
    assert_eq!(search.state(), &SearchState::DictionaryReady);
    assert!(engine.dictionary_sentence_search_enabled());
    assert!(!engine.has_search_model());
    assert!(!search.loading());
    search.configure(&mut engine, false, false, None);
    assert!(!engine.dictionary_sentence_search_enabled());
    assert!(!engine.has_search_model());
    assert_eq!(search.state(), &SearchState::Disabled);
}

#[test]
fn changing_to_dictionary_only_drops_an_in_flight_order_model() {
    let dir = directory("source-switch");
    let file = dir.join("lm.qj");
    BigramModel::parse("我\t100\n", "<s>\t我\t100\n")
        .unwrap()
        .write_qj(&file, &Metadata::default())
        .unwrap();
    let mut engine = engine();
    let mut search = CandidateSearch::default();
    search.configure(&mut engine, true, true, Some(file.clone()));
    search.configure(&mut engine, true, false, Some(file.clone()));
    assert!(!search.poll(&mut engine));
    assert_eq!(search.state(), &SearchState::DictionaryReady);
    assert!(engine.dictionary_sentence_search_enabled());
    assert!(!engine.has_search_model());
    search.configure(&mut engine, true, true, Some(file));
    assert!(!engine.dictionary_sentence_search_enabled());
    settle(&mut search, &mut engine);
    assert_eq!(search.state(), &SearchState::Ready);
    assert!(engine.has_search_model());
    search.configure(&mut engine, false, true, None);
    assert!(!engine.dictionary_sentence_search_enabled());
    assert!(!engine.has_search_model());
}

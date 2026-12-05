//! 普通 CLI 查询的结构化输出；使用真实 Core 候选/证据，不提交答案或落盘学习。

mod error;
#[cfg(test)]
mod tests;

pub use error::ReportError;

use crate::{display, rescoring};
use qingjian_core::Engine;
use serde_json::json;
use std::fs::OpenOptions;
use std::io::{BufWriter, Write};
use std::path::Path;
use std::time::Instant;

#[cfg(test)]
pub fn run(
    engine: &mut Engine,
    inputs: &[String],
    output: &Path,
    limit: usize,
) -> Result<(), ReportError> {
    run_positioned(engine, inputs, output, limit, &[])
}

pub fn run_positioned(
    engine: &mut Engine,
    inputs: &[String],
    output: &Path,
    limit: usize,
    constraints: &[String],
) -> Result<(), ReportError> {
    if !constraints.is_empty() && inputs.len() != 1 {
        return Err(ReportError::PositionedAux("--aux-at 只支持单条查询".into()));
    }
    let file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(output)?;
    let mut writer = BufWriter::new(file);
    for (index, input) in inputs.iter().enumerate() {
        // 每条是独立诊断：已有学习可读，但前一案例不提供上下文或选择。
        engine.clear();
        engine.break_chain();
        engine.history_mut().clear();
        engine.set_rescoring_context(None);
        display::prepare(engine, input);
        display::apply_positioned(engine, constraints).map_err(ReportError::PositionedAux)?;
        let start = Instant::now();
        let result = engine.query();
        let result = if result.is_ok() && rescoring::settle(engine) {
            engine.query()
        } else {
            result
        };
        let elapsed_ms = start.elapsed().as_secs_f64() * 1000.0;
        let mut row = json!({"schema":1,"index":index,"input":input,"query_ms":elapsed_ms,
            "scheme":engine.shuangpin().map(|s| s.key()).unwrap_or("pinyin"),
            "neural":engine.has_sentence_scorer(),"query_error":null,
            "all_texts":[],"candidates":[],"total_candidates":0});
        match result {
            Ok(query) => {
                row["all_texts"] = json!(
                    query
                        .candidates
                        .items
                        .iter()
                        .map(|c| &c.text)
                        .collect::<Vec<_>>()
                );
                row["total_candidates"] = json!(query.candidates.items.len());
                row["marked"] = json!(query.marked_text());
                row["segmentations"] = json!(
                    query
                        .segmentations
                        .iter()
                        .map(ToString::to_string)
                        .collect::<Vec<_>>()
                );
                row["tail"] = json!(query.tail);
                row["positioned_aux"] = json!(engine.positioned_aux_constraints());
                row["reliable"] = json!(engine.has_reliable_match());
                row["timings_ms"] = json!({"parse":query.timings.parse.as_secs_f64()*1000.0,
                    "lookup":query.timings.lookup.as_secs_f64()*1000.0,"rank":query.timings.rank.as_secs_f64()*1000.0});
                row["candidates"] = json!(query.candidates.items.iter().take(limit).map(|candidate| {
                    json!({"candidate":candidate,"word":engine.word_evidence(candidate),"sentence":engine.sentence_evidence(candidate),"search":engine.sentence_search_evidence(candidate),"positioned_aux":engine.positioned_aux_evidence(candidate)})
                }).collect::<Vec<_>>());
            }
            Err(error) => row["query_error"] = json!(error.to_string()),
        }
        serde_json::to_writer(&mut writer, &row)?;
        writeln!(writer)?;
    }
    writer.flush()?;
    println!(
        "已输出 {} 条查询诊断：{}；未提交候选，未落盘学习",
        inputs.len(),
        output.display()
    );
    Ok(())
}

//! 异步模型任务串行执行，只计算最新排队输入。

use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread::JoinHandle;

use crate::engine::rescoring::batch::{ScoreBatch, ScoredBatch};
use crate::sentence::SentenceScorer;

use super::{GENERATE_BEAM, GENERATE_MAX_CHARS};

mod job;
mod scored;

use job::Job;
pub(crate) use scored::Scored;

/// 后台打分线程：模型前向要几十毫秒，不能放在按键回调里。
/// 任务排队时只算最新的一条（旧的对应已经过去的输入状态）；线程随本结构一起结束。
pub(crate) struct RescoreWorker {
    jobs: Sender<Job>,
    results: Receiver<Scored>,
    handle: Option<JoinHandle<()>>,

    model_name: String,
}

impl RescoreWorker {
    pub fn spawn(scorer: Box<dyn SentenceScorer>) -> Self {
        let model_name = scorer.name().to_owned();
        let (jobs, job_rx) = channel::<Job>();
        let (result_tx, results) = channel::<Scored>();
        let handle = std::thread::Builder::new()
            .name("qingjian-rescore".to_owned())
            .spawn(move || {
                while let Ok(mut job) = job_rx.recv() {
                    // 攒了好几条只算最后一条
                    while let Ok(newer) = job_rx.try_recv() {
                        job = newer;
                    }
                    let started = std::time::Instant::now();
                    let mut batches = Vec::new();
                    for batch in job.batches {
                        if job.submitted.elapsed() > job.max_delay {
                            break;
                        }
                        let texts: Vec<&str> = batch.texts.iter().map(String::as_str).collect();
                        let scores = scorer.score(&job.context, &batch.keys, &texts);
                        batches.push(ScoredBatch {
                            request: batch,
                            scores,
                        });
                    }
                    tracing::debug!(
                        groups = batches.len(),
                        context_chars = job.context.chars().count(),
                        ms = started.elapsed().as_millis(),
                        "神经重打分完成"
                    );
                    let generated = job
                        .generate
                        .filter(|_| job.submitted.elapsed() <= job.max_delay)
                        .map(|keys| {
                            let started = std::time::Instant::now();
                            let texts = scorer.generate(&keys, GENERATE_BEAM, GENERATE_MAX_CHARS);
                            tracing::debug!(
                                keys = keys.len(),
                                got = texts.len(),
                                ms = started.elapsed().as_millis(),
                                "整句生成完成"
                            );
                            (keys, texts)
                        });
                    let done = Scored {
                        id: job.id,
                        context: job.context,
                        batches,
                        generated,
                        submitted: job.submitted,
                        max_delay: job.max_delay,
                    };
                    if result_tx.send(done).is_err() {
                        break;
                    }
                }
            })
            .ok();
        if handle.is_none() {
            tracing::warn!("起不了神经重打分线程，本次不用模型");
        }
        Self {
            jobs,
            results,
            handle,
            model_name,
        }
    }

    pub fn model_name(&self) -> &str {
        &self.model_name
    }

    pub fn is_alive(&self) -> bool {
        self.handle.is_some()
    }

    pub fn submit(
        &self,
        id: u64,
        context: String,
        batches: Vec<ScoreBatch>,
        generate: Option<String>,
        max_delay: std::time::Duration,
    ) {
        if self
            .jobs
            .send(Job {
                id,
                context,
                batches,
                generate,
                submitted: std::time::Instant::now(),
                max_delay,
            })
            .is_err()
        {
            tracing::warn!("神经重打分线程已退出");
        }
    }

    /// 取一条打好的分；没有就 `None`。
    pub fn poll(&self) -> Option<Scored> {
        self.results.try_recv().ok()
    }
}

impl Drop for RescoreWorker {
    fn drop(&mut self) {
        // 关掉任务通道线程就会退出；不等它（模型可能正算到一半）
        let _ = self.handle.take();
    }
}

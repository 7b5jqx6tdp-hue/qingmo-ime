"""汇总人工诊断集；公开报告只展示冷启动候选，个人学习细节留在隔离目录。"""

import json
import statistics
from pathlib import Path


def load(path):
    return [json.loads(s) for s in Path(path).read_text(encoding="utf-8").splitlines() if s]


def analyze(cases, rows):
    if len(cases) != len(rows):
        raise ValueError("missing query rows")
    results = []
    for case, row in zip(cases, rows):
        if case["input"] != row["input"]:
            raise ValueError("query ordering mismatch")
        candidates = row["all_texts"]
        details = row["candidates"]
        language = [r["candidate"]["text"] for r in details if r["candidate"]["kind"] in ["Chinese", "Sentence", "English", "Generated"]]
        ranks = [language.index(t) + 1 for t in case["acceptable"] if t in language]
        rank = min(ranks, default=None)
        english = case.get("english")
        # 普通分页只把 Emoji 移到页尾；短缩写的位置回归与语言指标分别计算。
        normal_cells = [r["candidate"]["text"] for r in details if r["candidate"]["kind"] != "Emoji"]
        english_rank = normal_cells.index(english) + 1 if english in normal_cells else None
        results.append({"id":case["id"], "input":case["input"], "rank":rank,
                        "raw_rank":min((candidates.index(t) + 1 for t in case["acceptable"] if t in candidates), default=None),
                        "scored":bool(case["acceptable"] and case["score_top1"]),
                        "top5":language[:5], "acceptable":case["acceptable"],
                        "english_rank":english_rank,
                        "regression_ok":english_rank == case["english_rank"] if english else None,
                        "query_ms":row["query_ms"]})
    return results


def summarize(output):
    manifest = json.loads((output / "manifest.json").read_text(encoding="utf-8"))
    cases = load(output / manifest.get("cases_file", "cases.jsonl"))
    extra_cases = load(output / "additional-cases.jsonl") if (output / "additional-cases.jsonl").exists() else []
    results = {}
    summary = []
    for name in manifest["dictionaries"]:
        coverage = load(output / f"coverage-{name}.jsonl")
        for state in ["cold", "learned"]:
            root = output / f"{name}-{state}"
            if not root.exists():
                continue
            values = []
            for scheme in ["pinyin", "ziranma"]:
                selected = [c for c in cases if c["scheme"] == scheme]
                values.extend(analyze(selected, load(root / f"{scheme}.jsonl")))
                extra = [c for c in extra_cases if c["scheme"] == scheme]
                if extra:
                    values.extend(analyze(extra, load(root / f"additional-{scheme}.jsonl")))
            results[name, state] = values
            scored = [r for r in values if r["scored"]]
            summary.append({"dictionary":name, "state":state,"cases":len(scored),
                            "top1":sum(r["rank"] == 1 for r in scored),
                            "top5":sum(r["rank"] is not None and r["rank"] <= 5 for r in scored),
                            "text_coverage":sum(r["dictionary_text"] for r in coverage),
                            "coverage":sum(r["dictionary_reading"] for r in coverage),
                            "coverage_total":len(coverage),
                            "median_ms":round(statistics.median(r["query_ms"] for r in values),3)})
    (output / "summary.json").write_text(json.dumps(summary,ensure_ascii=False,indent=2),encoding="utf-8")
    lines = ["# P5a 词库、排序与学习对照\n",
             "本轮仅离线评估，没有部署词库或改变正在使用的输入法。四个组合均使用同一青墨 Rust 引擎；这不是原版墨奇 Rime 的完整行为对照。\n",
             "- ice-current：安装包里的六份雾凇表，包含腾讯扩展。\n- ice-core：去掉腾讯扩展的五表基线。\n- moqi-core：固定 c7c6de7 的五份墨奇基础表；不含 GB18030、领域表、用户表或专用简码。\n",
             "- moqi-inputmethod：在同一墨奇基础表后单独加入 inputmethod 小表，观察输入法术语的定向收益；仍不含其他领域表及专用简码。\n",
             "模型、云和旧静态语言模型关闭；既有学习只读隔离副本。输入来自人工诊断集，偏向开发/输入法场景，目标首选率不能当作整体输入准确率。歧义观察项不计首选分数。\n",
             "语料校验：自然码固定输入已用解码结果核对。原先将句尾‘哟’写为 you 的条目保留作错拼观察、不计分，并按字表读音 yo 补测；补测与原查询均保留，未改引擎结果。\n",
             "语言候选指标排除表情、符号和工具项，使用报告前 20 项中的中文词/整句及英文；完整原始列表仍保留。UI/db 的第五位单独按普通分页去除页尾 Emoji 后核对。没有模拟原生界面和云端占位。\n",
             "| 词库 | 学习状态 | 目标首选 | 目标前五 | 文字覆盖 | 给定读音覆盖 | 查询中位数 ms |\n|---|---|---:|---:|---:|---:|---:|\n"]
    for row in summary:
        lines.append(f"| {row['dictionary']} | {row['state']} | {row['top1']}/{row['cases']} | {row['top5']}/{row['cases']} | {row['text_coverage']}/{row['coverage_total']} | {row['coverage']}/{row['coverage_total']} | {row['median_ms']} |\n")
    lines.append("\n文字/读音覆盖只统计静态字词表，学习组可以另用个人词，但未计入这一列；不将整句未作为词条收录当作缺词。时间是本机 CLI 单轮完整查询值，含附加候选、缓存和首轮差异，不等同纯词库耗时、实体按键或 GUI 延迟。\n\n## 相同输入的冷启动差异\n\n| 输入 | 目标/可接受结果 | 雾凇核心前五 | 墨奇核心前五 |\n|---|---|---|---|\n")
    left = {r["id"]:r for r in results["ice-core","cold"]}
    differences = []
    for right in results["moqi-core","cold"]:
        old = left[right["id"]]
        if old["top5"] != right["top5"]:
            differences.append({"case":right["id"], "input":right["input"], "ice":old, "moqi":right})
    for pair in differences[:20]:
        a,b = pair["ice"],pair["moqi"]
        lines.append(f"| `{pair['input']}` | {' / '.join(a['acceptable']) or '歧义观察'} | {'、'.join(a['top5'])} | {'、'.join(b['top5'])} |\n")
    lines.append("\n## 判断边界\n\n词表内容、收词范围和原始权重同时不同，不能把差异全部归因于排序算法。墨奇原配置还包含 Grammar、翻译器优先级及过滤器，本轮没有复刻这些规则。暂不据此替换词库；下一步应针对退化项核对完整词条、读音、分词路径和权重，再确定最小修改。\n\n个人学习组的详细候选只保存在本地隔离目录；本报告只列汇总计数，避免带出个人词。模型升级/影响强度、自动上屏和顶屏均不在本轮。\n")
    (output / "cold-differences.json").write_text(json.dumps(differences,ensure_ascii=False,indent=2),encoding="utf-8")
    (output / "REPORT.md").write_text("".join(lines),encoding="utf-8")

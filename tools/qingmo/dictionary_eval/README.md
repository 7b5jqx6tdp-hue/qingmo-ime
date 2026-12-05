# P5a 隔离词库对照

用同一青墨 Rust CLI 比较静态词库，不部署词库、不改正在运行的输入法，也不调用云服务。默认关闭本地模型、旧静态语言模型、模糊音与个人短语；不测试并击物理时序、Tab 专用词或原生窗口。

从仓库根目录运行：

```bash
python3 -m tools.qingmo.dictionary_eval --output data/evaluations/p5a-new
```

输出目录必须是新目录。固定源文件缓存可复用，下载先验证字节数与 Git blob；`sources.json` 固定为墨奇 c7c6de7。源体积约 77 MB，缓存在忽略提交的 `data/` 下。不会运行上游 Lua/YAML 配置。

可选 `--learning-copy <独立学习副本目录>` 与 `--settings-copy <配置副本>`。必须先把个人文件复制到独立目录；脚本拒绝把实际青墨用户目录作为学习输入，也拒绝把运行时目录作为输出/缓存。只提取配置中的查询相关选项，不序列化 API key、个人短语或应用状态。每个词库的学习组另复制一套文件，并检查查询前后没有写入；详细候选可能含个人词，只保留本地、不要提交或对外发布。

## 四个组合

- `ice-current`：已安装青墨资源目录里的六份雾凇表；没有安装包时读取已生成资源。当前仅支持无额外禁用/领域定制的主库快照。
- `ice-core`：相同快照去掉腾讯扩展。
- `moqi-core`：8105、41448、base、ext、others；不含 GB18030、大领域词库、用户表或专用简码。
- `moqi-inputmethod`：同一墨奇基础表后只增加原 `inputmethod` 小表，观察术语的定向收益。不能将它称为完整默认墨奇。

音形词表逐音节取分号前第 0 列为全拼，原词频（含 0）保留；同词同规范读音按文件顺序取第一份。规范化映射从当前 Rust `canonical_syllable` 的显式规则提取并记录哈希。原文件头、统计、来源和许可引用保留；大表及临时包只用于本机研究，不进入安装包。

## 指标与边界

`cases.jsonl` 是公开人工诊断集，偏开发、游戏和输入法场景，不是整体输入准确率测试。明显歧义或错拼观察项不计首选分数；目标不会用于生成候选。输入均固定，切换词库不会重新转写拼音。单独用原 `--eval-cold` 查询词条文字/读音覆盖。

普通矩阵复用 CLI `--query-output`，保留完整原始候选文字、前 20 项类型/音节、真实词级证据与整句路径。语言名次排除表情和工具项，UI/db 的位置另按普通分页规则核对；这不等同原生窗口验收。原始 JSONL 拒绝覆盖；`REPORT.md` / `summary.json` 是可重新生成的汇总。运行时间含首次和缓存差异，只用于排查，不能据此宣布 GUI 性能提升。

```bash
tools/qingmo/cargo.sh run --locked -q -p qingjian-cli -- \
  --dict data/evaluations/p5a-new/ice-current/qingmo-dict.qj \
  --config data/evaluations/p5a-new/ice-current-cold/ziranma.toml \
  --limit 20 --query-output data/evaluations/probe-new.jsonl ui db
```

`--query-output` 必须显式给配置和输入，不提交候选，也跳过 CLI 末尾的学习 flush。结构化模式不补译文、不请求预测。一般终端查询和回放保持原入口。

检查：

```bash
python3 -m unittest tools.qingmo.dictionary_eval.tests -v
tools/qingmo/cargo.sh test --locked -p qingjian-cli
```

2026-10-24 首次结果、补测与人工结论见 `data/evaluations/p5a-20261024/` 和 `docs/notes/p5a-dictionary-evaluation.md`。针对六条建议词的试验与主矩阵分开，只验证局部可行性，不把定向修补成绩包装成整体命中率提升。

# 墨奇 Tab 快捷词与二/三码超级简拼

从 gaboolic/rime-shuangpin-fuzhuma 的 `cn_dicts_common/jian.dict.yaml` 提取：仅保留单字母、权重为 2 的 26 条；按编码排序为青墨 TSV，不包含其他备选、两三键简码或斜线规则。

固定提交：`c7c6de782c14c27541f7a8ce12be900f1f046f43`；上游文件 Git blob：`4d5d4a577f2c29e3efd3c8830cb4d3325f754abc`。

来源：[上游原文件](https://github.com/gaboolic/rime-shuangpin-fuzhuma/blob/c7c6de782c14c27541f7a8ce12be900f1f046f43/cn_dicts_common/jian.dict.yaml)；作者 gaboolic；此文件未列独立许可，沿用仓库根 MIT，原文见本目录 LICENSE。此判断只涉及这份短码表，不代表墨奇其他词库与数据都使用同一许可。

青墨仅在内置自然码、单字母中文输入时提供 Tab 动作，个人同码短语优先；不导入个人短语配置，不参与常规候选排序、空格选择或学习调频。由 Core 提供候选，经既有提交入口上屏。


## P3b：二码超级简拼

新增 super-two.tsv 来自同一固定提交的 [custom_phrase/custom_phrase_super_2jian.txt](https://github.com/gaboolic/rime-shuangpin-fuzhuma/blob/c7c6de782c14c27541f7a8ce12be900f1f046f43/custom_phrase/custom_phrase_super_2jian.txt)，Git blob c0ef7b16b70a86ad13db48334293ebc10bd69df9。忽略注释，要求每行两列、编码为两个小写字母加末尾 /；去掉该 /，调换列为编码、词语并排序，保留全部 669 个不同编码。/ 是原方案专用选择序列的一部分，青墨用原生 Tab 动作表达，不回放模拟按键。

原文件只说明由 deal_super_2jian.py 生成，没有额外许可证声明，沿用同仓库根 MIT。本目录的 LICENSE 同时随新增表打包；其内容不代表其他墨奇数据的许可。

一码表保持原样，二码独立开关。正向查询和反向提示共用同一静态索引，个人同码短语按位置覆盖后再核实实际输出，字形转换使用青墨现有 OpenCC。未复制 moqi/jianma_show.lua；该脚本的反查依赖与许可来源不作为本功能的运行时依赖。


## P3c：三码超级简拼

super-three.tsv 来自同一固定提交的 [custom_phrase/custom_phrase_super_3jian.txt](https://github.com/gaboolic/rime-shuangpin-fuzhuma/blob/c7c6de782c14c27541f7a8ce12be900f1f046f43/custom_phrase/custom_phrase_super_3jian.txt)，Git blob 为 17d6ef0cb45e844dcbff1d118ae1c11f5e91d367。忽略注释，要求每行两列、编码为三个小写字母加末尾 /，去后缀、调换列并排序，完整保留 14,607 个不同编码。原表含 14,596 条三字项和 11 条二字项；三码描述编码长度，不按词长另行筛删。

原文件注释使用 deal_super_3jian.py 生成，没有额外许可证声明，沿用仓库根 MIT，并保留本目录 LICENSE。具体输出 SHA256 与选择规则写入 SOURCE.json。新功能独立开关，默认关闭，不改普通词库或排序，本段记录的三码阶段未含四码；四码接入见下段，长词简码与出简让全另行推进。正反查使用同一索引，启用时预建三码索引，复用既有提交及个人覆盖逻辑。

说明册按首字母拆成 26 份 Markdown 子表，避免一次打开上万行表格；各子表链接回来源与许可说明。

四码表来源：固定同一提交的 custom_phrase/custom_phrase_super_4jian_no_conflict.txt，Git blob ec9cba806537a21a38e292d0821675ba73637e23。tools/qingmo/import-super-four.py严格核验原字节与唯一四字/四码，交换列并排序，共109510条；6个同词异码全部保留。只供显式Tab，不混入主词库。原名“无冲突”不代表自然码下的操作或重码承诺；许可保留本目录MIT。

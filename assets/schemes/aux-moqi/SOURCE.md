# 墨奇辅码与拆分提示

来源：[墨奇音形](https://github.com/gaboolic/rime-shuangpin-fuzhuma/tree/c7c6de782c14c27541f7a8ce12be900f1f046f43)，固定提交 `c7c6de782c14c27541f7a8ce12be900f1f046f43`。
原方案作者为 gaboolic，原始拆字资料另见 [moqima-tables](https://github.com/gaboolic/moqima-tables)。

- 单字码：`cn_dicts/8105.dict.yaml` 优先，`cn_dicts/41448.dict.yaml` 补缺；取分号分隔的第 2 列（零基索引 1），与该版本 `moqi_speller.yaml` 的 `moqi_aux` 一致。保留同字异码，去重，非法码不转成猜测编码。
- 首末部件：`opencc/moqi_chaifen.txt` 的单字、编码、部件三列。
- 完整拆分：`opencc/moqi_chaifen_all.txt` 的单字、拆分两列。
- 仅保留当前辅码表中同字同码的提示，共 40586 条。37 条异码没有匹配拆分，保留编码，提示为空。`SOURCE.json` 列出所有缺失项、输入文件的 Git blob / SHA256 和输出哈希。
- 基础表「斤」的 `iT` 不合法，跳过后使用扩展表的 `il`，与该版拆分表一致；不改成 `it`。
- 词码采用青墨规则：二字各取首码，三字各取首码，四字以上取前三字与末字的首码。不声称等同于墨奇的词辅、简码、顶屏或排序。
- 提示仅作用于单字候选。完整拆分中的 `{一}` 等括号标记照原资料保留，不自行解释或清洗。

复现：将上游检出至固定提交，在青墨仓库运行 `python3 tools/qingmo/import-moqi.py /path/to/rime-shuangpin-fuzhuma`。转换器不访问个人数据；不会安装上游主词库、词频、Rime 配置、Lua 或 OpenCC 运行时。

## 许可

上游仓库根许可证为 MIT，Copyright (c) 2024 gaboolic，见 `LICENSE-UPSTREAM-MIT.txt`。OpenCC 拆分文本没有独立许可证声明，按该快照仓库根许可保留其署名。这里仅转换静态数据，不复制 OpenCC 程序。

基础字表引用雾凇及其他原始资料，保留 `LICENSE-BASE-DATA-GPL-3.0.txt` 和原文件头 `SOURCE-HEADERS.md`。Wiktionary、Unihan、汉典与字频出处见该文件；根 MIT 不能被解读为对所有引用数据的重新授权。完整字表文件可按 `SOURCE.json` 的固定提交与路径取得。

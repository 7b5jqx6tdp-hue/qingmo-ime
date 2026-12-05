# 青墨第三方来源

- 代码基线：[qingjian-team/qingjian v0.2.1](https://github.com/yenharvey/qingjian/tree/f65ea74c9d631f9a7fd47b8725415a88577f80d2)，GPL-3.0-or-later，原作者与贡献者版权保持不变。青墨是独立的个人修改版本。
- 中文字词数据：[iDvel/rime-ice](https://github.com/iDvel/rime-ice)，GPL-3.0-only；原文位于 `assets/rime-ice/LICENSE`，各字词表保留原来源注释。数据不被重新声明为青墨自有数据。
- 算法参考：[librime](https://github.com/rime/librime/tree/7bc3fb0005a03aff1c086611e4d52bb7f6444fdd)，BSD-3-Clause。参考 `dict/user_dictionary.cc`、`algo/dynamics.h`、`gear/grammar.h` 与 `gear/poet.cc` 中的动态词频和路径评分机制；青墨保留 Rust 实现与现有数据结构，未接入 librime 运行时。原许可保存在 `assets/licenses/librime-LICENSE`。
- 英文词表：沿用青简的 ESDB / CSpell / typos 数据，许可与原文位于 `assets/lexicon/05_english/`。
- 释义：沿用青简对应语言的机器生成释义表，分别保留 `assets/glossary/README.md` 中的来源与许可。英文、日文、英中表原标识 MIT；西、越、德表原标识 GPL-3.0-or-later。数据许可不统一改写为代码许可。
- emoji：Unicode CLDR，Unicode License v3，原文位于 `assets/emoji/LICENSE-unicode.txt`。
- 词汇等级与五笔：沿用 `assets/levels/README.md`、`assets/wubi/LICENSE` 的许可和来源。
- 青墨主题：用户现有个人主题，GPL-3.0-or-later；字体由用户系统提供，仓库不重新分发字体。

青简原名称与 logo 不作为青墨产品品牌使用。保留上游代码标识符与历史文档，不代表本项目是官方青简版本。

## 青简 v0.3.0 输入方案实现与五笔字根

本次双拼键位、自定义方案、形码按键规则、辅码词码规则与键位提示的数据结构参考并移植自 qingjian-team/qingjian 的 v0.3.0（[ae89370e](https://github.com/yenharvey/qingjian/commit/ae89370e9f6fdd77754785b99e2d761f78c1ba5e)），沿用 GPL-3.0-or-later；青墨保留自己的排序、学习与原生设置窗口。

五笔86字根轮廓来自 Adobe Source Han Sans SC Regular，© 2014–2025 Adobe，按 SIL Open Font License 1.1 提供。轮廓及字根整理来自上述青简版本；字体许可证原文位于 `assets/schemes/wubi86/LICENSE-font`，随应用一同分发。原五笔编码的 Apache-2.0 许可证位于同目录 `LICENSE`。

## 墨奇镜像并击

镜像键位移植自 [gaboolic/rime-shuangpin-fuzhuma 的 bingji](https://github.com/gaboolic/rime-shuangpin-fuzhuma/tree/c7c6de782c14c27541f7a8ce12be900f1f046f43/bingji)，固定提交 `c7c6de782c14c27541f7a8ce12be900f1f046f43`，MIT，© 2024 gaboolic。原 schema 作者字段同时保留佛振与 gaboolic；参考原文、MIT 许可与适配说明保存在 `assets/chord/moqi/`。事件收集参考上述 BSD-3-Clause 的 librime `gear/chord_composer.cc`，由 Rust 实现，不链接 librime。

macOS 兼容并击的时间窗口参考 [rime/squirrel 的 SquirrelInputController.swift](https://github.com/rime/squirrel/blob/46962d2efae5be70389c778d0a6c52f669072827/sources/SquirrelInputController.swift) 中 `updateChord` / `onChordTimer`，固定提交 `46962d2efae5be70389c778d0a6c52f669072827`，GPL v3，保留 Leo Liu 等原作者署名。参考原文和许可证位于 `assets/chord/squirrel/`；由 Rust 适配实现，不编译 Swift 参考文件。

本分支在 2026-10-23 进一步参考青简 v0.3.1（[53be80d](https://github.com/yenharvey/qingjian/commit/53be80d5f88ed19347f6ba2a7af476626f4ce11d)）的候选管理与日期输入实现，继续遵循 GPL-3.0-or-later；日期输入的上游社区贡献者为 ROM4n2。青墨的分段暂存按照自身的动态学习事务和查询证据接口适配；设置继续使用 macOS 原生控件。详细对照见 docs/notes/qingmo-upstream-absorption.md。

## 墨奇辅码与拆分提示（P1）

`assets/schemes/aux-moqi/` 从 gaboolic/rime-shuangpin-fuzhuma 固定提交 `c7c6de782c14c27541f7a8ce12be900f1f046f43` 转换单字辅码及 OpenCC 拆分文本，不包含 OpenCC 程序、Rime/Lua 运行时或主词库。上游根 MIT 许可（Copyright 2024 gaboolic）原文、基础字表 GPL-3.0 及原文件头分别保存在该目录。具体路径、Git blob、输入输出 SHA256、转换规则与 37 条无对应拆分的异码见 `SOURCE.md` 和 `SOURCE.json`。根 MIT 不表示所有引用的原始数据被重新授权。

## 墨奇自然码飞键（P2a）

`assets/flykeys/moqi/` 按同一固定提交 README 的 `derive/^([yh])j/$1q/` 以及小鹤顶屏版的飞键段和注释规则，转换为 14 条自然码无冲突别名，保留 gaboolic 的 MIT 许可。代码以 Rust 实现有限两键映射，不执行任意 Rime 配置；固定版本、参考文件 blob / SHA256、转换方向与边界见该目录 SOURCE 文件。

`ziranma-equivalences.tsv`另外提供独立默认关闭的两组合法双读：README的qie附加qw，以及小鹤注释jiao附加jv在自然码下的适配（原码换为jc）。保留qw的qia与jv的ju主读法。来源仍为上述固定提交及MIT许可；输入输出对应、资源SHA256和开关范围分别记录于SOURCE.json的optional_equivalences，不把上游注释规则称为墨奇默认启用。

## 墨奇单字母 Tab 快捷词（P3a）

`assets/shortcuts/moqi/` 从同一固定提交的 `cn_dicts_common/jian.dict.yaml` 提取单字母、权重 2 的 26 条词语。作者 gaboolic，原表未另列许可，沿用仓库根 MIT，并随包保留 LICENSE 和来源记录。仅适配自然码单字母 Tab 选择，不等同于移植墨奇全部超级简拼或词库。

## 墨奇二码 Tab 超级简拼（P3b）

同目录 `super-two.tsv` 从固定提交 `c7c6de782c14c27541f7a8ce12be900f1f046f43` 的 `custom_phrase/custom_phrase_super_2jian.txt` 转换 669 条：调换词语/编码列、移除编码末尾用于专用选择的 `/` 并按编码排序。作者 gaboolic，沿用仓库根 MIT，原许可与来源哈希随包保留。反向学习提示使用该表及青墨现有个人短语原生实现，未复制依赖其他项目反查词典的 Lua 提示脚本。


## 墨奇三码 Tab 超级简拼（P3c）

assets/shortcuts/moqi/super-three.tsv 从同一固定提交 c7c6de782c14c27541f7a8ce12be900f1f046f43 的 custom_phrase/custom_phrase_super_3jian.txt 转换，完整保留 14,607 个三码。作者 gaboolic，沿用仓库根 MIT；来源、Git blob、输出 SHA256、转换方式和原许可证位于同目录。只用于独立开启的 Tab 专用选择及有效简码提示，不进入普通候选排序。


## 墨奇任意字辅码筛选行为（P4a）

Rust 筛选规则参考 gaboolic/rime-shuangpin-fuzhuma 固定提交 `c7c6de782c14c27541f7a8ce12be900f1f046f43` 的 [`lua/aux_lookup_filter.lua`](https://github.com/gaboolic/rime-shuangpin-fuzhuma/blob/c7c6de782c14c27541f7a8ce12be900f1f046f43/lua/aux_lookup_filter.lua)，Git blob `6388aaf6cb904bc75efd14c276976ec9df84fa4e`。上游采用 MIT（Copyright 2024 gaboolic），许可原文保留于 `assets/schemes/aux-moqi/LICENSE-UPSTREAM-MIT.txt`；青墨用 Rust 重写所需行为，保留自身分号语法、完整码段和旧整词筛选，不引入 Lua/Rime 运行时。字码与拆分数据仍分别遵循上方资源条款。


## 可选游戏开发与输入法术语

assets/supplements/dev-input/ 是青墨整理的五条试点。关卡设计和关卡编辑器的词频沿用已锁定雾凇同词条，增加 ka 兼容读法，原 qia 读法保留。其余为本项目整理的常用术语。以 GPL-3.0-only 提供，来源说明、上游快照哈希与许可证原文同目录保存；安装时附对应 SOURCE.md 与许可证。

## 可选词序候选补充资源

从青简官方data-v8的`data/generated/lm.qj`原样取用，SHA256为`38e1ae670952700d66cc8565741a6bdec0d8a68948b4800d473d7177ed9060b4`。仅在用户开启实验开关后补充整句路径，不替换雾凇词库或主语言模型。原文件元数据许可为`CC-BY-SA-4.0 AND MIT`，署名为中文维基百科（CC BY-SA 4.0）与LCCC（清华大学CoAI，MIT）。本地资源目录保存SOURCE.md及许可说明，不将它误标为神经模型的GPL许可。来源：https://github.com/qingjian-team/qingjian/releases/tag/data-v8 。

## 墨奇四码 Tab 短语（P3d）

`assets/shortcuts/moqi/super-four.tsv`来自同一固定提交的`custom_phrase/custom_phrase_super_4jian_no_conflict.txt`，原Git blob为`ec9cba806537a21a38e292d0821675ba73637e23`。由`tools/qingmo/import-super-four.py`核对原字节后转换为编码/词语两列，共109510个唯一四键编码，保留6个同词异码。作者gaboolic，沿用仓库根MIT；原许可、输入和输出哈希随同目录保留。只用于独立开启的Tab固定目标和提示，不导入主词库，不宣称原“无冲突”命名在青墨自然码中等同完整行为兼容。

## 青墨公开源码快照

2026-12-05 发布准备。青墨修改了青简的词库生成、候选排序、个人词学习、输入方案和平台设置界面。上游作品和贡献者保留原有权利与署名。

- `cosmic-text` 光学字号补丁沿用固定提交 [9cf0d65a](https://github.com/pop-os/cosmic-text/commit/9cf0d65a5e4db381e34907103326673386096be3)。该提交提供 MIT 或 Apache-2.0 许可。

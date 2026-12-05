# 各 crate 的实现要点

依赖安全补丁、来源与移除条件见 [dependency-maintenance.md](dependency-maintenance.md)。

## 青墨第一阶段覆盖项

本分支基于 v0.2.1。以下上游记录中的产品默认值，遇到这些条目时以青墨行为为准：

- `tools/qingmo/build-data.py` 校验锁定的已注音快照，再调用 `qingjian-dict-convert merge`，输出 `data/generated/qingmo-dict.qj`、`rime-ice/` 六份完整字词表和逐表去重统计；发布元数据重写为可移植来源与许可，原快照不改写。
- Mac 的六份雾凇字词表默认全开，偏好设置显示用途名称、内容说明、原始 ID 与条数；来源及许可证放在悬停详情。`[dictionaries] rime_disabled` 与导入词库开关独立。全选直接映射 `qingmo-dict.qj`，其他组合通过 `Dictionary::merge_ordered` 按 8105、41448、base、ext、tencent、others 优先级重组，同词同读音取先出现的权重；全部关闭得到空主词库，个人词和其他功能独立保留。
- macOS 运行时词库重组使用独立后台线程与 0.2 秒轮询；连续勾选只接纳最新配置，完成前保留旧词库，失败显示提示；`Engine::set_dictionary` 保留输入与学习数据并清除格子、纠错及神经重排缓存。Windows / Linux 目前仍使用全选合并路径，未交付同等设置界面。旧静态 LM 不自动接入；CLI 可显式使用 `--legacy-model` 对照。
- 中文拼音（含双拼、注音）使用 `ranking::EntryScore`：系统权重 `log(raw_weight) - log(1e8)`，有完整读音对应的动态记录则使用其权重；不叠加旧 `weight_bonus`、`choice_bonus` 或个人 ngram 插值。旧入口保留给五笔和独立研究 API。
- `engine/query/phonetic.rs::phonetic_hits` 在全部可用切分的原始命中上判定可靠完整编码，先于预选和整段纠错。有可靠词时不额外组句，规则适用于所有长度；删除了短句专用比较与阈值。英文尾段有独立混输边界，不能因头段已有整词而被挡掉。
- `sentence/viterbi/` 复用现有词图搜索，预选和路径都消费共享词条权重。无 Grammar 时每词加 `-13.815510557964274`；可选 `LanguageModel` 提供 Grammar。青墨的编辑模型每处纠错额外支付一个 Grammar 基准，混输英文词也支付成词基准；完整英文尾优先于内部简拼读法，末音节前缀仍数值比较。
- `ranking/dynamics.rs` 与 `engine/learning/dynamic.rs` 转写固定 librime 提交的动态公式和词项更新。`FrequencyLearner` 保存 `user-dynamics-v1.tsv`（完整读音、文本、signed commits、tick、activity），一个上屏事件可撤销；纯单字组句不抬成分字，含多音节词的路径成分以 0 更新，整词以 1 更新。同缓冲区分段完成即保存合成词，跨缓冲区不再自动拼接。
- 旧选择按完整读音消歧后单次种子迁移，只使用 `user-choices.tsv` 原始次数，不再累加 `user.tsv`。全局 tick 为有效种子次数和（至少 1），每项 tick=0、activity=0 表示缺少历史活跃度，避免上游淘汰阈值立即删除种子。多义/缺词记录保留旧表，等待真实确认。旧表与 ngram 继续保留；三十天衰减不进入新中文评分。
- `QuerySnapshot` 保存实际获选 `WordEvidence` 和句子路径；`Engine::word_evidence`、CLI `--explain` 和上屏读取同一份结果。作用域与 revision 校验阻止过期学习证据；异步分数、上下文、词库与学习变化统一使证据失效，不在上屏或诊断时重搜候选。
- CLI `--user-dict <user.tsv> --export-legacy <新目录>` 提供独立旧版兼容导出，拒绝覆盖已有目录。导出保留词和可表示的确认次数，不表示旧版具有 tick、活跃度及多读音动态隔离；操作细节与对照证据见 [rime-rust-engine.md](rime-rust-engine.md)。
- `tools/qingmo/bundle-macos.sh` 构建 Qingmo.app，包含青墨主题、交互模板和独立图标，不包含旧中文主词库、领域词库或模型。应用数据与日志目录使用 Qingmo，首次启动只创建缺失的定制文件。
- `assets/branding/mark.svg` 为「墨山留白」矢量母版；`tools/qingmo/icon.swift` 用系统 AppKit 生成应用 ICNS 的 iconset 与 22×16pt 透明单色 `qingmo-menu.pdf`。Info.plist 的输入源、菜单与面板图标统一指向 PDF，保留 `TISIconIsTemplate=true`。PNG 调试导出先按像素绘制再设置逻辑尺寸，避免 Retina CTM 重复缩放；预览读取最终 PDF，而非另画一套路径。生成及系统验收边界见 `assets/branding/README.md`。

完整实施、对照和未解决项见 [qingmo-phase1.md](qingmo-phase1.md)。

CLAUDE.md 只保留目录地图与规则，每个 crate / app / tool 的实现细节收在这里：入口类型、数据文件、常数、生成命令。
改了实现要同步改这里；与代码冲突时以代码为准。

## crates/qingjian-dictionary

词库（TSV 解析或 `.qj` mmap），键按字节序排好，查询逐音节位置二分收窄（简拼位置按音节块跳扫），
`lookup_pattern`（≥ 模式长度）与 `lookup_exact`（正好等长）同一套实现。词库键以 `v` 表示 ü，
TSV 解析、查询与生成工具把 `lue` / `nue` 统一成 `lve` / `nve`。
旧 `.qj` 含这些键时，加载器建立规范化的内存词库。新 `.qj` 继续使用 mmap。
辅码码表（`aux_code_table/`，`AuxCodeTable` = `Kind::AuxCodeTable` 的 `.qj`）是另一套存储：`TEXT` 词 arena + `CODE` 码 arena +
`ENTR` 条目（12 字节，词字节序升序、同词相邻）+ `HASH` 词 → 条目区间起点（`qingjian_format::hash`）。查询只有
`AuxCodeLookup::code_with_prefix` 一个方法：候选词逐个问「有没有以当前码段开头的码」。导入 `import_aux_code_table`
解析 Rime `.dict.yaml` 的 `columns`（缺省 text / code / weight）与 `import_tables`（相对主文件目录合表），
「有词无码」与非法码进统计返回、不静默跳过；一个可用条目都没有时报 `NoCodeEntries`。

`CodeTable` 是形码码表（五笔），与词库并列的另一类查表：键是编码本身（`ggll`），不是拼音音节序列，
格式 `词\t编码\t词频`（`assets/wubi/wubi86.tsv`，8.9 万条），按 `(编码, 词频降序)` 排好、`lookup` 二分定位前缀区间。
编码打全的词（`exact`）排在同前缀的更长编码词前面，这就是一级 / 二级简码的取法，不需要另做简码表。
与词库的一处关键差别：码表没有 `.qj` 容器，只读 TSV。

## crates/qingjian-core

`punctuation::converts` 与 `Punctuation::convert` 同步维护可转换的标点集合；反引号（`` ` ``）对应间隔号 `·`，沿用全角标点开关与组句时的 `punct_commits` 分流。

`Engine::set_emoji_limit` / `set_kaomoji_limit` / `set_symbol_limit` 控制单次查询插入的 emoji、颜文字、符号数，各自 0–3（缺省 3 / 1 / 1）、0 关闭、越界值按 3 处理；每词 emoji 与符号最多两个、颜文字一个，普通候选相对顺序不变。三端读 `[general] emoji` / `kaomoji` / `symbols`（`qingjian_platform::EmojiCount`，旧配置 emoji 的 `true` / `false` 读成 3 / 0），CLI 用 `--emoji-limit <0..3>`。
普通候选的 `CandidateLayout::new` 把 emoji 收到每页连续尾段，每页最多 3 个，从最后一格往前占；不足一页按实际末尾放，不补占位。字词、颜文字与符号的相对顺序不变，固定短语位置优先，放不下的 emoji 顺延到后页。云端候选放在第一页 emoji 之前，`capacity` 扣除 emoji 槽位，`cloud_insertion_start` 标出异步结果可能改变的最早格。独立符号面板用 `CandidateLayout::for_panel` 保留全部条目与分类顺序；Engine 查询结果仍保留原始匹配关系与音节，上屏消耗不变。
`with_emoji` 带上 CLDR 表时用 `emoji::is_emoji`（Unicode `Emoji` 属性，BMP 码位表取自 emoji-data.txt 15.0）筛掉 `≈` `¥` `«` 这类普通符号，并上 `crates/qingjian-core/data/emoji.tsv` 的口语叫法，同时启用同目录编进程序的 `kaomoji.tsv`、`symbols.tsv`（一行一条 `词\t条目`），以及 `words.tsv`（这些词里词库没有的，带读音，排在附加词库之后、用户词之前一起查）。符号表的中文词只收两个字以上的（有测试守着）。
符号面板在 `panel/`：`SymbolPanel` 管分组与分类切换，`Engine::open_symbol_panel` 拿当前前 12 个候选词查 `keywords.tsv`、emoji 表与内置符号 / 颜文字表当搜索结果；
条目是 `Emoji` / `Kaomoji` / `Symbol` 种类、`reading` 为中文名的候选，上屏走 `commit`（没有音节，吃掉整段）并关掉面板。格子移动复用 `Grid`。
macOS 面板一律系统绘制（青简渲染器还没有面板），`candidates/view/panel.rs`；开着时云端词与模型重排不往格子里写。
一行几格由 `PanelSection::columns` 按最宽条目定（`PANEL_COLUMNS` = 10，颜文字 6 或 4）。Windows 的面板状态在 Server 的 `dispatch/panel/`（格子 `PanelGrid`，按键 `dispatch/key/panel.rs`），
窗口在 `ui/panel/`，用 Direct2D DC 渲染目标画在分层窗口合成器的 DIB 上（GDI 画不出彩色 emoji）。没在组句时从菜单打开：协议 `Frame::symbol_panel` 让空缓冲也不算空帧，
`IndicatorState::symbol_panel` 随 `ModeSync` 让 DLL 进组句态吃键；老 DLL（协议 < 9）收到的颜文字 / 符号候选降级成 `Emoji`。
双拼解码由 `Engine::decode` 传入当前模糊音规则：先取普通合法音节，失败时才保留能由模糊音补成合法音节的声韵组合（如 `suang` → `shuang`）。查询沿用带代价的模糊音展开，上屏沿用原读音与按键的消耗换算；不修改无模糊音时的 `Scheme::decode` 行为。

模块：`composition`（缓冲区与光标；中文模式下 Shift+字母按小写进 `buffer` 参与匹配、大写记在 `shifted`，`typed_text` 还原后用于原样上屏）/ `parser` / `correction`（拼写纠错：整段一处编辑的候选纠正 + `typo` 音节级敲错变体表，后者进整句词图当带代价的边）/
`candidate` / `ranking` / `shortcut` / `sentence` / `fuzzy` / `shuangpin`（双拼：七套方案键位表、键 → 全拼解码与消耗换算）/ `zhuyin`（大千注音：键 → 注音符号 → 拼音，`[general] zhuyin` 开关，声调只判音节完整不进查询）/ `emoji` /
`english`（英文模式候选）/ `engine`（`query::EnglishTail`：句末英文词并入整句，`woxiangxuehaorust` → 我想学好rust，尾段也像拼音时按分数与拼音读法比）。
辅码（`engine/aux_code/`）：`Engine.aux_code: Option<String>` 是码段（`None` 拼音态，`Some("")` 刚触发或删空停在辅码态——`Engine.aux_keep_empty`，配置 `[general] aux_code_keep_empty` 缺省开），
不进 `Composition`；`aux_trigger`（配的触发键 + 光标在段尾 + 作用域能完整切分 + 双拼韵母键优先）、`enter_aux`、
`push_aux_code`（只收 a-z）、`clear_aux`；退格在辅码态内部分派（删码；删空按 `aux_keep_empty` 停在辅码态或回拼音态，空码段再退格退出），`commit_with` / `take_raw` /
`punctuate` / `clear` 都收尾清码。查询在 `rank` 之后**反向过滤**：候选词逐个 `AuxCodeLookup::code_with_prefix`
（码表在 `Engine.aux_codes`，`set_aux_codes` 注入），不命中的隐藏，命中的按「完全匹配码 > 码长降序 > 原词频序」
重排（stable sort 保住原序），命中码（没在筛码时是词的首条码）写进 `Candidate.aux_code`；码段非空时跳过整句 / 英文 / 快捷 / emoji / 自定义短语
与云联想。preedit 分段多出 [触发键 `Typed`][码段 `MarkedKind::AuxCode`]，见 `Query::marked_segments`。

双拼 `Scheme::syllable` 优先解出键位表里的合法音节；解不出且该韵母键含 `v` 时，j / q / x / y + ü 规范化为 ju / qu / xu / yu。只补此前无效的组合，不覆盖微软 `jv` → jue 等既有解码。

形码（五笔）在 `engine::query::code`。`Engine` 上有两个开关：`set_code_table`（码表）与 `set_phonetic`（拼音侧参不参与），
在 `query_inner` 进切分之前按这两个分派——只有拼音 / 只有形码（`query_code`）/ **两边都开（`query_mixed`，混输）**。
编码按前缀查表，`CandidateKind::Code` 的候选 `syllables` 为空、上屏吃掉整段作用域（`whole_scope`）。
混输是「拼音那条 Query 前面插上形码候选」：拼音读不出来时（`ggll`）整个按形码走，两边都空才算错；
按文本去重，编码打全的形码词在前、拼音居中、只命中前缀的形码词垫后（一律形码在前的话 `kai` 的首选会变成编码 `kaik` 的词）；混输下模式键同双拼换成大写，四码以内不做拼写纠错，且五笔码最长 4 位、第 5 个字母起自然只剩拼音。
拼音那套在纯形码下全部不适用，靠 `modes()` 返回 `ModeKeys::LETTERLESS` 与 `active_correction` 直接返回 `None` 关掉；
译词标注、生词记录、输入日志、用户选择学习与个人 n-gram 仍照常工作。
`Engine` 是对外唯一门面，`Translator` / `Learner` trait 在 `engine` 模块；词库是「主词库 + 附加词库（`set_extra_dictionaries`）+ 用户词」的列表；繁体输出（`traditional` 开关与 `traditional_map` 映射）依赖 `ferrous-opencc`（`s2tw`）在出候选与上屏边界转换，内部保持简体。
- 中英混输的英文词位置：`Engine::set_chinese_first`（配置 `[general] chinese_first`，缺省关）关着时拼音不像话的输入英文排第一（`extras/english::insert_english`，
  用户老选中文词时仍让中文在前），开着时整句先插、英文词紧随其后排第二（`query_inner` 里两步的先后按开关掉转）；句末英文词并入整句（`EnglishTail`）不受它影响。
  缺省关是回放定的（9241 词 / 269 条英文上屏：缺省开英文首选 82.5% → 7.1%）。
- 中西文自动空格（`spacing` 判交界，`engine/spacing.rs` 判上文；配置 `[general] auto_space`，缺省关）：`commit` / `take_raw` 自己补前导空格并把它记成一次直通，
  候选内部的交界在 `commit_with` 里补、`LastCommit.chars` 按补后的字数记；直通字符由壳先问 `auto_space_before`。上文取最近一条没退格的上屏末字，
  还没上屏过时用组句首键读到的应用前文（`rescoring_before`），删了一半或焦点离开后不知道上文就不补。
- `custom_phrase::merge_replacements` 把平台给的「输入码 → 短语」表（macOS 系统文本替换）并进配置里的自定义短语：每条占该码最靠前的空位（1–9），
  输入码不是小写字母、已有同码同文本、九位都满的跳过；Core 不管数据从哪来。
- 拼写纠错（`correction`）：整段一处编辑的变体里相邻换位允许末尾音节没敲完（`loose_segmentation`，`mignt` → `ming t…`；
  有「每个音节都完整、末尾不是落单单字母」的变体时残尾变体不参与，免得 `keyyi` 的 可以 被 `ke yi y…` 抢走），
  纠正之间比较时换位减 `TypoCosts::correction_transpose_discount`（1 nat，CLI `--tune correction-transpose=`），与原样比不减；
  2026-09-15 回放 283 词 / 23 句：词首选 89.0%、整句 82.6%，与改前持平（折扣若也用在与原样比，`zhongwne` 会误纠成 中文，整句掉一条）。

`EngineSession` 保存可挂起的组句、标点、历史与学习链，`Engine::swap_session` 在同一个引擎里交换输入状态，共用词库与落盘服务。切换上下文时清除查询及异步预测缓存，并由平台恢复各自私密状态。

`Engine::raw_preedit()`（`engine/raw/`）只读返回 `RawPreedit { text, cursor_bytes }`：完整未上屏组合及 UTF-8 字节光标，与随后 `take_raw()` 共用文本生成，保留大小写、显式分隔符及光标后的剩余内容，不包含待处理辅码；不运行候选查询、不学习、不记日志、统计、历史或展示回报。
注音继续输出符号；光标按解码单元内按键前缀产生的符号数映射到完整单元的同序字符边界，轻声先敲时采用逻辑位置，一声空格不占显示字符。未知键仍按原解码规则聚到尾串，其光标跟随输出位置而可能不单调；首位固定 0，末位固定完整文本长度。`take_raw()` 的提交和清理顺序不变。

`Engine::discard_input` / `EngineSession::discard_input` 用于隐私能力变化时无痕清理输入，包括透传缓冲、学习链和暂存词汇曝光；`set_private` 只切换写入开关，保留已输入的组句。

## crates/qingjian-translate

`Glossary`，本地 TSV 释义表（词性 + 译文）；`LevelTable`，词汇等级表（`assets/levels/levels-{en,ja}.tsv`，CEFR A1–C2 / JLPT N5–N1，
`uv run tools/corpus/levels.py` 从 `data/levels/` 的原始 CSV 生成，来源与许可见 `assets/levels/README.md`），「统计」页按级数词汇用，不进候选。

## crates/qingjian-learning

- `FrequencyLearner`：用户选择次数（`user.tsv`）、按输入串记的兼容选择（`user-choices.tsv`，五笔/回退保留，中文动态迁移只读一次）、用户词（`user-words.tsv`，主词库同格式，
  Engine 与主词库一起查）、个人英文词（`user-english.tsv`，回车原样上屏的英文词与选过的英文候选，与随包英文词表一起出候选且在前；
  原样上屏的串要像一个词才学：`MIN_ENGLISH_WORD_LETTERS` = 2 到 `MAX_ENGLISH_WORD_LETTERS` = 15 个字母、切不成完整拼音、
  也不能读成「拼音头 + 英文尾」——打不出来时整串上屏的失败拼音学进去会反过来堵住混输那条路，越打不出来学得越多）、
  个人敲错表（`user-typos.tsv`，接受过的 (敲的, 要的) 音节对，词图敲错边与整段纠错的代价按它打折）与个人 n-gram（`user-ngram.tsv`，Core `sentence::UserNgram`，
  二元 + 三元在线计数，保留给兼容与显式上下文研究接口，不进入中文主排序；Tab 接受的云端整句按 `sentence::segment_text` 切词后也记；
  新动态状态使用 `user-dynamics-v1.tsv`，整词确认与成分更新分开，只有同一缓冲区的完整对齐答案形成合成词）。
- `InputLog`：输入日志（`input-log.jsonl`，每次上屏一行：敲的键、切分、看到的前几个候选、选了第几个、来源、纠错、撤销，
  Core `InputLogger` trait 的落盘实现，`[general] input_log` 缺省开，只写本机，给离线回归评测与个人模型用）。
- `UsageStats`：输入统计（`usage.tsv`，按天记汉字 / 中文词 / 英文词 / 上屏次数，Core `UsageMeter` trait 的实现，Engine 每次上屏 `Usage::of_text` + 按来源定词数，
  整句按 `segment_text` 切词数；与输入日志无关，偏好设置「统计」页显示，`book_scale` 折成几本《某书》）。
- `VocabularyBook`：词汇记录（`user-vocab.tsv`，Core `VocabularyTracker` trait 的实现：学习语言的每条译词看到过几轮 / 上屏过 / ⌥+数字 打出过几次；Core 私密输入统一跳过曝光和提交写入，但仍可读取已有记录用于排序和生词标记；
  Engine `annotate` 据此填 `Sense::fresh`，看到轮次不到 `FRESH_UNTIL` = 3 的译词壳里画橙色；「看到」按上屏那一刻屏幕上那一页算，壳每次画完 `Engine::note_displayed` 告知当前页）。
- 各表落盘走 Core `storage::write_atomic`（临时文件 + fsync + 改名），旧表加载按行容错；动态 v1 严格检查头、元数据与记录（失败返回错误，壳退回内存且不覆盖原文件），
  壳激活期间每 60 秒 `Engine::flush_learning`；IMK 回调边界 `imk::catch_panic` 拦 panic、缓冲区字母原样上屏（见 architecture.md「崩溃不丢」）。

## crates/qingjian-predict

请求控制：默认防抖 300 ms、最短起始间隔 3000 ms。Engine 的自动入口尊重 `automatic`，显式入口 `request_manual_prediction` 跳过防抖但遵守间隔；取消通道消息清除待发输入，已发结果由序号过滤。缓存命中不受网络间隔限制。SDK 隐式重试关闭，保留模型拒绝关思考参数时的一次显式兼容重试，以及 401/402/403 暂停 10 分钟。

- `CloudPredictor`：`Predictor` trait 的网络实现（async-openai，OpenAI 兼容接口，默认 DeepSeek），后台线程防抖 / 缓存 / 超时，`submit` / `poll` 非阻塞。
  `PredictConfig` 是配置的 `[predict]` 分节。只在组句中联想，一次请求给云端词（容错校验后补进候选第一页末尾 `[predict] slots` 格，缺省 2，不预留不占位，
  前面的本地候选不挪；排布在 Core `CandidateLayout`）和整句补全（preedit 右侧，Tab）；上屏后不联想，本地历史不进请求。
  简拼（半数以上音节是缩写）的请求 `max_items = 0`，只求整句补全（`prediction::mostly_abbreviated`）：按声母凑出来的词大多是生造词，
  拼音校验又按首字母序列匹配放行缩写，拦不住；问字模式的答案不受这条限制。
- `CloudGlossFiller`：释义兜底（Core `GlossFiller` trait，与 Predictor 分开的线程与通道，攒 1.5 秒 / 8 个词发一次，问过不再问）：
  随包释义表没有的词库词 / 云端词上屏后入队，结果壳每秒 `Engine::poll_glosses` 经 `Translator::learn` 写进 `qingjian-translate::PersonalGlossary`
  （`user-glossary-<语言>.tsv`，`LayeredTranslator` 个人表优先）；随云联想开关一起开。
  云释义的系统 prompt 在 `gloss/prompt.rs` 按学习语言分派：德语臂 `GERMAN_SYSTEM_PROMPT` 要求名词带冠词 der/die/das 且首字母大写、动词用不定式；
  返回译文经 `clean_text` 按语言设限，德语臂上限 40 字符（`MAX_GERMAN_CHARS`，西语臂 32），字符白名单 `is_latin_ext_char` 为西 / 德共用
  （拉丁扩展区间 0x00C0–0x024F，汉字与西里尔字母不收）。
- 问字键（缺省 `u`）开头是问字模式（`PredictionKind::Question`，答案带读音、不校验拼音），`?` 开头要 `ModeKeys::question_mark` 开着才算（配置 `[shortcut] question_mark`，缺省关，壳用 `Engine::takes_question_mark` 决定空缓冲区的 `?` 是入口还是标点）；`PredictionKind::Translate` 是壳里快捷键触发的「翻译选中文字」
  （双向：汉字为主译成学习语言，外文译回中文，`prediction::translation_target`），译文走结果的 `sentence`。

## crates/qingjian-format

`.qj` 数据容器（`Container` mmap 读、`Writer` 写、`Table<T>` / `Text` 零拷贝视图、`hash` 可落盘哈希索引、`Metadata` 名称 / 许可证 / 署名）。
词库与语言模型都能 `write_qj` / 从 `.qj` 打开，启动 50 ms；`cargo run --release -p qingjian-dict-convert -- pack dict|lm --name … --license …`
生成 `data/generated/{dict,lm}.qj`，`bundle.sh` 在 TSV 更新时自动重打并只把 `.qj` 打进包。设计见 `docs/design/architecture.md`「数据文件：`.qj` 容器」。

## crates/qingjian-neural

candle 加载 Transformer（GPT-2 风格 decoder，导出成
`model.safetensors` + `config.json` + `vocab.json` 三件套）。features `accelerate` / `metal` 换后端，壳用 `metal`。
Metal 缺少 `MTLResidencySetDescriptor`（如 macOS 14）时改用 CPU/F32，避免 candle 创建设备时 panic；支持该类时仍用 Metal/F16。

Core 的 `sentence::SentenceScorer` 有两个实现，同一个 trait 拿到**两种条件**（`context` 光标前文、`keys` 这批路径共同解释的那段按键），各挑自己训练时的那个、忽略另一个：

- `CharScorer`（含章·知微，字级模型）用 `context`：给「前文 + 整句」按字累加 log 概率，前文的每层 K / V 缓存（`PrefixCache`），
  同一段前文只算一次，每个候选只算自己那几个字（64 字前文 × 8 条 28 ms，Metal）。
- `P2cScorer`（含章·通变，P2C 模型）用 `keys`，不看前文。**产品端整句重排用它**：冻结集 8322 句上 42.49% 对含章·知微字级模型的 41.80%
  （配对 McNemar p=0.003，留出验证 λ 未过拟合），中位延迟 18.5 对 22.0 ms，而且同一个模型还能造词。
  字级模型没有下岗，它是移动端「光标联想」那类 `P(下一段 | 前文)` 功能的基础——P2C 的 `<eos>` 明确切断上文，结构上做不了那件事。

Engine 侧在 `engine/rescoring/`：接了打分器就取 Viterbi 前 `RESCORE_PATHS` = 6 条路径按 `路径分 + λ·(神经分 − 静态二元分)` 重排（λ `NEURAL_WEIGHT` 0.5，
个人 n-gram / 用户加分 / 代价不动）。**神经分只决定名次，不写回 `Conversion::score`**：P2C 打的是 `log P(汉字 | 拼音)`，
比静态分高十几二十 nat 且抬升随句长变化，写回去会污染跨读法的比较（拼写纠错的原样 vs 纠正、混输的头段 vs 整段），
那两处的门槛都按静态尺度定；按贝叶斯展开也只在同一串按键下可比。分走「(前文, 按键) + 文本 → 神经分」缓存 `NeuralCache`（两个条件任一变了整张作废）；
按键取的是**当前这批 patterns 覆盖的字母**而不是整个作用域——英文尾巴那条只转换 head，拿整段当条件会让它凭空背上没覆盖的字母；
同步打分器（`with_sentence_scorer`，CLI 评测）当场补分，
异步的（`with_async_sentence_scorer`，后台线程 `RescoreWorker`）查询不等模型：缺分的记下来，壳停键后 `request_rescoring`、`poll_rescoring` 到了再 `query` 一次。
前文优先用壳给的应用光标前文（`set_rescoring_context`），没有用本会话最近 64 个上屏字符。CLI `--neural <导出目录>`（`--neural-weight` / `--neural-context` / `--neural-async`）。

P2C 教师强制打分 `CharScorer::score_p2c(keys, texts)`：前缀 `<eos> + 完整拼音 + <sep>`，只累加候选字符的 log 概率（不计 EOS），
共享拼音前缀 KV，候选批量前向；超过上下文时报错，不截断拼音。CLI 实验入口 `--eval-p2c data/models/hanzhang-tongbian/hanzhang-tongbian-small.qjm --eval-text data/eval/sentences.tsv`，
用 `--neural-weight` 调 λ。评测适配器与产品端 `P2cScorer` 同一条件，只是推理出错时直接终止（不静默回退到基线冒充成功）。
`--eval-details <输出.jsonl>` 为任意整句评测保存逐句首选、整句候选、全部候选与查询耗时，支持配对比较，仍不上屏、不学习。

P2C 自由生成实验：`--eval-text <集> --eval-generate data/models/hanzhang-tongbian/hanzhang-tongbian-small.qjm`（`P2c::convert` 束宽 5，不经词图不经重排），
量的是重排这层架构的上限代价；2081 句上首选 51.9% / 前五 73.5%，对比重排路径的 42.3% / 45.5%，两条路互补（只有生成对 16.5%、只有重排对 6.9%），
代价是 `O(生成字数)` 次串行前向。数字与取舍见 [neural-rescoring.md](neural-rescoring.md)。

**模型直接生成的整句**（`engine/query/generating.rs`，候选类型 `CandidateKind::Generated`）：词图只会把整段按键读成拼音，
中英混输（`yongdockerbushuhenfangbian`）与生词在它那里根本没有路径，出来的只能是把英文段硬读成拼音的废话（用的哦乘客仍不熟很方便）。
词图读不通整段时改问 `SentenceScorer::generate`（P2C 走 `P2c::convert`，字级模型返回空），生成的整句插在词图那几条前面。
「读不通」三条：最优切分里有不完整音节、切分没覆盖到末尾（`woyongvscodexiedaima` 的 `v` 起不了音节）、拼写纠错生效
（`womaileyigeiphone` 的 `phone` 被当成敲错的 `paone`）。拼音干净的输入一条都不触发，常态零成本；
异步打分器下走同一次 `request_rescoring`（`Job.generate`），按键回调不等它。
`GENERATE_BEAM` = 5、`GENERATE_MAX_CHARS` = 32、`GENERATED_CANDIDATES` = 2、`MIN_GENERATED_LETTERS` = 6；双拼 / 注音不走（按键不是模型见过的字母）。
生成的候选没有音节对齐，上屏吃掉整段作用域、不记学习。漏的是「英文词本身就是合法拼音」那种（`zhegeapihenhaoyong` 的 `api` 读成 `a pi`），
光看切分分不出来。

整句候选不止一条：`SENTENCE_CANDIDATES` = 3 条，重排后的前几条路径都进候选表，四个音节
（`ALTERNATE_MIN_SYLLABLES`）以下不给备选（那几格留给词级候选）。冻结集上前三 42.4% → 45.5%，无模型时 38.1% → 43.2%。
`Engine::sentence_paths` 的 `want` 参数控制算几条：拼写纠错对每个纠正候选都要转一次，那条路仍然只算一条。

冷启动字词实验：`--eval-cold <样本.jsonl> --cold-output <新结果.jsonl>` 强制用缺省配置与内存学习器，
与 `--config` / `--user-dict` / `--predict` / `--replay` 等冲突，不加载或删除个人数据。
每行样本字段 `id/text/keys/source/category`；按完整拼音查候选，不给上文、不上屏，解析失败也记录在分母中。
领域词库用 `--extra-dict` 显式指定，`--neural` 可测字级重排；`--cold-model` 可同时测 P2C beam 5、固定上限 16 字的生成。
实验合并策略保留原首选，将生成的新增汉字候选插在其后，再接原候选；保存全部候选、词库文本/读音覆盖及耗时。
该策略只量候选覆盖和排序代价，没有改产品行为。生成搜索不读取目标字数，候选输出拒绝覆盖已有文件。

## crates/qingjian-lm

`BigramModel`，Core `sentence::LanguageModel` trait 的实现，从 `data/generated/lm.qj`（或 `lm-unigram.tsv` / `lm-bigram.tsv`）加载
（没有这两个文件就退化为一元词频整句）。数据由 `tools/corpus/parquet_to_text.py`（uv 脚本，HF parquet → 简体纯文本）加
`cargo run --release -p qingjian-dict-convert -- bigram --phrases assets/lexicon/phrases.tsv --phrases assets/lexicon/domain_words.tsv --brand assets/lexicon/brand.tsv --brand assets/lexicon/mixed_words.tsv data/corpus/*.txt` 生成；语料在 `data/corpus/`（gitignore）。
短语层不当 token 统计（分词时摘掉、统计完按成分合成一元 / 二元，短语得分等于原来两个词的路径，见 `bigram.rs` 模块注释），品牌词按给定次数写进一元与句首二元。

## crates/qingjian-platform

输入方案是**两条独立的轴**：`Scheme`（拼音侧：全拼 / 双拼七套 / 大千注音 / 关，`[general] scheme`）
与 `[general] wubi`（形码侧：空为关 / `wubi86`）。两边都开就是**混输**（`GeneralConfig::mixed`）。
`scheme_label(pinyin, wubi)` 是状态条显示的方案名（形码在前），做成自由函数而不是存进 `RouterConfig`——
存了会与那两项冗余、手搓配置的地方就漂移（状态条那条测试正是这么发现的）。

演进：2026-09-16 之前是 `shuangpin` + `zhuyin` 两个键表达同一个维度，先并成单选的 `scheme`，
同一天又拆成两条轴（单选的 `scheme` 表达不了混输）。旧键（`shuangpin` / `zhuyin` / `scheme = "wubi86"`）
都还在读、文件不自动改写。


`Config`（TOML 配置文件，`[general]` / `[shortcut]` / `[fuzzy]` / `[dictionaries]` / `[apps]` / `[predict]` 分节，首次运行写模板，
`set_value` 用 toml_edit 原地改键保留注释；`[model] enabled` 本地整句模型开关，`LocalModelConfig`；
中英模式两项：`[shortcut] switch_mode`（`SwitchKeys`：勾选 shift / control / ctrl+alt+space，可多选，老配置的单个字符串照读）与 `[general] english_mode`（内置英文模式总开关））；
`[shortcut] toggle_appearance` 是 macOS 外观快捷键（缺省 `control+option+d`，空串禁用），复用可选 `KeyCombo` 编解码；`ShortcutConfig::appearance_keys` 在与翻译选区或数字译词 / 删候选组合冲突时返回 `None`，保留原有输入动作；
`extra_dictionaries` 列出 / 加载随包领域词库与用户 `dicts/`
（mac 壳与 Windows Server 共用，同名 `.qj` 优先于 `.tsv`）；`code_tables` 同构地列出 / 加载随包根 `codes/` 与用户 `codes/` 的码表
（`[aux_code] disabled` 是黑名单，`[general] aux_code_key` 缺省 `;` 且校验后退回缺省、`aux_code_show` 是显示码开关）；
`protocol` 模块是 Windows Server ↔ TSF DLL 的 IPC 协议类型
（`ClientMessage` / `ServerMessage` / `Frame` / `PreeditSegment`，全 serde，两端共用，见 `docs/design/architecture.md`「Windows：TSF」；
协议版本见 `PROTOCOL_VERSION`，`PreeditKind::AuxCode` 对应 Core 的 `MarkedKind::AuxCode`，`Frame.aux_code_show` 随帧下发显示码开关）。

## crates/qingjian-render

横排矩阵：视口与高亮移动在 Core `candidate::layout::Grid`（`GRID_ROWS` = 6，列宽 `Grid::column_ems` 按整份候选估、单格封顶 `MAX_CELL_EMS` = 4 字宽）。
**青简渲染器还不会画矩阵**：main 上的 `renderer/matrix.rs` 建在手算坐标的旧渲染器上，合进主题分支时随旧渲染器删了，场景树这边要另做一个矩阵窗口模板
（固定列宽、超宽截尾、网格下一行信息）；移植之前 mac 壳只在系统绘制下展开矩阵（`Host::grid_keys` 多一个 `!uses_bitmap()` 条件），`Frame::columns` / `column_ems` 渲染器暂时不读。

自绘渲染器：候选窗一帧 + 主题 → 预乘 RGBA 位图。主题是 `themes/<id>/theme.json`（内置青简绿 / 系统蓝 / 微信绿 / 樱花 / 大肥鱼 / 初音未来 / 波奇酱编进 crate；新增内置主题前先查主题仓库 qingjian-themes 有没有同名 id，加了之后同步它 `tools/check.py` 的 `RESERVED_IDS`，否则那个用户主题会被拒绝加载；图片也可以 `include_bytes!` 编进去（`BUILTINS` 的文件表），`Theme::builtin(id)` / `builtins()` 取；没写 `extends` 的主题都以青简绿为底（`theme/mod.rs` 的 `ROOT_THEME`），用户主题还能取到所继承内置主题的图片；用户主题在 `<数据目录>/themes/<id>/theme.json`，`ThemeLibrary` 合并并按目录戳热加载；`theme/file/` 是 serde 模型，`theme/jsonc.rs` 解析前去掉注释与尾逗号，格式见 `docs/design/theme.md`「格式（schema 1）」），`renderer/build/` 按模板实例化场景树（`scene/`：Taffy 布局树 + 每节点一个 `Visual`，竖排三列用 grid、其余 flex，高亮条与光标绝对定位；布局不取整，文字测量按节点缓存；表格一行里的格子按第一段文字的基线对齐，`scene/baseline.rs` 补上边距再排一遍），再按树序画（节点的投影 / 内阴影在 `scene/draw/effect.rs`：把节点自己的画面画进离屏图取 alpha，三遍盒式模糊；窗口阴影就是根节点的投影；位图按 `scene/extent.rs` 并出的画出范围开（投影、描边、负 inset 伸出窗口的装饰都在里面），壳按 `Rendered::content_*` 对齐，mac 面板关系统阴影；`Rendered::hits` 是候选与各条译词的点击区域（`renderer/hit/`，译词按义项分隔数分条，横排底下那行算高亮候选的），壳只在这些区域收鼠标、其余穿透）；过渡在 `animation/`（缓动、插值）与 `renderer/{animate,retained}.rs`：`Renderer` 留住上一帧，按节点 `id` 配对算过渡，`Rendered::next_frame` 告诉壳多久后调 `tick`（mac `candidates/animation.rs` 的 NSTimer、Windows UI 线程消息循环截 `WM_TIMER`），窗口收起调 `forget`；动画帧只重画、不重建树，效果遮罩与图片框按键缓存（`scene/cache_key.rs`）；循环动画 `animation/keyframes.rs` 求姿态，带姿态节点整棵子树画进缓存小图再变换贴上，循环帧走局部重画（`renderer/partial.rs` + `scene/split.rs` 分段模式）；tiny-skia 栅格 + cosmic-text 文字（fontdb 按平台清单只加载几个字体文件、不扫系统；
脚本字体文件要先过轮廓检查，任一面带 `glyf` / `CFF ` 才加载——macOS 26+ 的苹方换成私有 `hvgl` 可变轮廓，swash 读不出字形，
这种文件跳过，简体回退到 Songti.ttc），
自己解析 `trak` 字距表、按主题 gamma 加深笔画；主题样式的字族在 `theme/font/families.rs` 去重成字族表（样式里存序号），`TextPainter::use_families` 换主题时给每条链挑装了的字族，主题要的系统字族由壳查文件经 `Renderer::load_theme_fonts` 加载（mac 同 `bitmap/font_files.rs`、Windows 同 `system_fonts::family_files`），随主题带的字体在 `theme/assets.rs` 核路径；主题图片 `.svg` 结尾的走 `theme/svg_image.rs`（resvg 0.48，与渲染器同一个 tiny-skia，关掉 text / raster-images 与外部文件读取），画时按像素尺寸栅格并缓存；cosmic-text 打了 `opsz` 光学字号补丁（qingjian-team/cosmic-text 分支 `qingjian-opsz`，workspace `[patch.crates-io]` 钉 rev）。
`examples/preview.rs` 出 PNG 与真机截图并排比、`--measure` 与 AppKit 对宽度、`--theme <目录>` 画用户主题（系统字族在 `--font-dir` 里按名字找）。
快照测试 `tests/snapshots.rs`：`tests/scenes/` 的样例帧（与 preview 共用）逐像素比 `tests/snapshots/<os>/` 的基准，字体环境（`fingerprint.txt`）对不上或没有基准时跳过；
改了渲染就 `QINGJIAN_UPDATE_SNAPSHOTS=1 cargo test -p qingjian-render --test snapshots` 重出基准，变了的 PNG 看过再提交，失败时差异图在 `target/tmp/render-snapshots/`。mac 壳 `candidates/bitmap/` 贴位图，`[general] renderer = "system"` 切回 AppKit 绘制
（过渡期退路，偏好设置「候选窗口」页可选）；`[general] font` 是候选窗字族名（空为系统字体，`bitmap/font_files.rs` 用 CoreText 按字族名找文件只加载那几个，没装就回系统字体；
设置页 `preferences/font_picker/` 是搜索框 + 列表）。设计与验收见 `docs/design/rendering.md`。

主题预览图（`preview/`）：`preview::write_previews` 用 `sample.rs` 的 nihao 两帧把主题目录画成 2 倍的 `vertical.png` / `horizontal.png`（没锁定外观再加 `vertical-dark.png`），单张失败只记在它的 `Shot` 里；`preview::run` 是两个壳 `--theme-preview <主题目录>` 的入口（mac `main.rs`、Windows Server `main.rs`，Windows release 是 GUI 子系统，直接从 cmd 跑时先 `AttachConsole` 挂父进程控制台），写进 `<主题目录>/preview/`。主题仓库的 `tools/preview.py` 找本机装的青简调它，旧版不认参数会照常起服务，脚本 30 秒超时按版本太旧提示。

## crates/qingjian-update

检查更新（设计见 `docs/design/update.md`）：`index/` 是索引的类型、下载（`fetch.rs`，复用 workspace 的 reqwest + 单线程 tokio，20 秒超时、2 MB 上限）与验签
（`signature.rs`，`PUBLIC_KEYS` 列表，`verify_strict`）；`checker/` 是调度（`Checker::poll` 由壳的每秒定时器调，到点起一次性线程）、落盘状态 `UpdateState`（`update.json`，先写临时文件再改名）
与查到的结果 `Available`。`Version` 自己实现语义化版本比较，不引 semver。`[update]` 配置与 `UpdateChannel` 在 `qingjian-platform`。
`examples/check.rs` 手动走一遍；`tools/release-sign` 是发版侧的 keygen / sign / verify。

## apps/cli

测试工具，`cargo run -p qingjian-cli -- kaifa`。

- `--predict` 强制开云联想并等结果打印，交互模式下上屏后也联想。
- `--wubi <码表>` 用形码码表（`词\t编码\t词频` 的 TSV）替代拼音：按键当编码按前缀查表，候选不带音节，上屏吃掉整段编码。
- `--typing` 逐键计时（性能测试用 release 构建跑，目标每键 10 ms 以内）。
- `--chinese-first` 打开中文优先（`[general] chinese_first = true` 的排法），配合 `--replay` 比两种英文词位置。
- `--replay <input-log.jsonl>` 回放评测：把日志里每次上屏的键重新喂给引擎，按来源算首选 / 前五命中率、平均名次、不在候选的条数，打印没命中的例子（`--misses N`）；
  只在内存里学习不写文件，加 `--user-dict` 可带上现有学习数据。
  **按日志记的方案逐条切换**（`replay/scheme.rs` 的 `SchemeSwitcher`，读每条的 `scheme` 字段）：整份日志通常只有一套方案，
  所以只在方案串变化时才换码表（`Engine::set_code_table` 收所有权，换一次要克隆 8.9 万条）。日志里是形码但没给 `--wubi` 时，
  那部分只计数——拿拼音的读法喂形码的键会算出看着像真的、实则无意义的命中率。
  含触发键的日志行按壳那样逐键重喂（进辅码态、码段进码段），
  并多打一行「辅码选词 N 条，其中同拼音纯输入首选命中 M 条」（学习闭环的尺子）。
- `--aux-table <路径>`（可多次）装辅码码表（`.qj` 或 `词<Tab>码` TSV）；交互模式与查询模式都按壳的方式逐键喂入，
  配的触发键进辅码态、之后的字母进码段，候选行会带上命中的码。
- `--tune 名=值`（逗号分隔）覆盖个人 n-gram 插值与敲错代价的常数扫网格（名字见 `apps/cli/src/tuning.rs`，Core 侧是 `Engine::set_interpolation` / `set_typo_costs`，壳只用缺省值）。
- `--eval-text <文本>...` 装了码表（`--aux-table`）时多打一行码表覆盖率：词频前 10,000 与全库两段命中比例（与导入统计同源）。
- `--eval-text <文本>...` 整句评测：把用户自己写的中文文本按标点切句、按词库读音转成全拼，冷启动喂给引擎看整句能不能还原原句
  （首选命中率 / 字准确率 / 查询耗时；不依赖日志里当时选了什么，给整句排序与语言模型的改动当尺子），`--eval-save` 冻结成 `句子\t拼音\t上文` 三列文件，
  之后直接 `--eval-text` 它保证比的是同一份句子（本机的在 `data/eval/sentences.tsv`）。排序、整句、纠错的改动先跑它们再合。

## apps/macos

IMK 输入法，源码按 `app / host / imk / candidates / menubar / preferences` 分目录。

- 输入法菜单（状态项 + 系统输入源菜单）与偏好设置窗口都是配置文件的前端：只写 `config.toml`，`Host::apply_config` 一条通路热加载，激活期间每秒看一次文件 mtime。
  深浅色快捷键由 `imk/controller::dispatch_event` 在翻译审阅 / 符号面板之前接走，连发只消费、不重复切换；`Host::toggle_appearance` 读取候选视图实际外观，持久化相反的 `light` / `dark`，沿用 `apply_config` 并按原 `Session` 重画，不调用输入刷新或重置候选。快捷键页的录制器仅对这项启用无修饰键 Delete 清除，其他录制控件保持原行为。
  翻页键（`[general] page_keys`）走 `Session::page_target` / `can_turn_page`：选 `-=` 时 `-` / `=` **没有上一页 / 下一页就落回原语义**（英文直输段），别的翻页键翻不动照旧吃键（`imk/controller/display.rs::page_key`）。Windows / Linux 还是老行为，尚未同步。
  输入方案（`[general] scheme`）也在这里装配：双拼 / 注音设给引擎，形码额外按 `paths::code_table_path()` 挂码表
  （用户目录 `wubi/wubi86.tsv` 优先，包里 `Resources/wubi/` 兜底；找不到只警告并按拼音跑）。
- `apps/macos/scripts/bundle.sh --install` 打包安装到 `~/Library/Input Methods/`（开发用），`--pkg` 做分发用的 pkg（装 `/Library/Input Methods/`，postinstall 跑 `qingjian-macos --register`
  注册、启用并切成当前输入源；签名 / 公证靠 `QINGJIAN_SIGN_IDENTITY` / `QINGJIAN_INSTALLER_IDENTITY` / `QINGJIAN_NOTARY_PROFILE`，没设就 ad-hoc；`QINGJIAN_TARGET` 指定架构，
  成品 `target/pkg/qingjian-<版本>-macos-<arm64|x86_64>.pkg`）；`scripts/uninstall.sh` 卸载。
- 日志在 `~/Library/Logs/Qingjian/`（按天分文件留 7 天，删了会重建），用户数据与配置在 `~/Library/Application Support/Qingjian/`。
- 配置项：云联想 `[predict]`（偏好设置「云服务」页有「测试连接」按钮：`qingjian_predict::ConnectionTest` 起线程发一条最小请求，`Host` 用独立定时器 `CloudTestMonitor` 轮询结果显示到窗口底部；
  `reasoning_effort` 缺省 `none`，DeepSeek V4 默认思考，不关正文为空）；模糊音 `[fuzzy]` 默认都关；`[general]` 学习语言（`off` 不显示译文）/ 每页候选数 / 翻页键 / 外观 / 竖排横排 / 拼音显示位置 /
  英文模式候选开关 / 中文优先 `chinese_first` / 中文模式英文词 `english_in_chinese`（`Engine::set_english_in_chinese`）/ emoji 候选 `emoji`（`Engine::set_emoji_candidates`）/ 中西文自动空格 `auto_space`（直通字符经 `text.rs` 的 `pass_through`，开着时首键也读光标前文）/ 双拼方案 `shuangpin`（小鹤 / 自然码 / 微软 / 搜狗 / 智能ABC / 小浪 / 首道，空为全拼）/ 日志级别 `log_level`（缺省 info 不含敲的内容，debug 逐键记，热切换）/ 输入日志 `input_log`；
  `[shortcut]` 模式键 v / u、`question_mark`（缺省关，开了空缓冲区敲 `?` 进问字）、上屏第一 / 第二个译词的修饰键 `translation` / `translation_second`、删候选 `delete_candidate`（缺省 shift，用户词整删、词库词清学习）、翻译选中文字 `translate_selection`；
  `[apps] english_candidates_on` 按应用标识列出英文模式给候选的应用（白名单，缺省浏览器 / 聊天 / 办公 / 笔记，`*` 前缀匹配，`["*"]` 处处都给），`english_candidates_off` 从中排除；
  `[dictionaries] domains` 打开随包的领域词库（`Resources/dicts/` 11 本，缺省只开 `idioms`），`disabled` 关掉用户目录 `dicts/` 里的某本导入词库；
  偏好设置「词库」页随包的可开关、导入的可开关 / 移除，可导入 TSV / Rime yaml / .qj。
- 系统文本替换（系统设置「键盘 → 文本替换」）：`host/config/text_replacements.rs` 从 `NSUserDefaults` 全局域读 `NSUserDictionaryReplacementItems`
  （每条 `{ on, replace, with }`），激活输入法时重读，变了就经 Core `merge_replacements` 并进配置里的自定义短语再 `set_custom_phrases`；
  `[general] system_text_replacements` 开关（缺省开，「自定义短语」页勾选框），内容可能含证件号、地址，日志只记条数。
- 输入法进程由 launchd 拉起，看不到 shell 的环境变量：密钥写进配置同目录的 `.env`（`QINGJIAN_API_KEY=...`，输入法启动时 dotenvy 读入）或 `config.toml` 的 `api_key`。
- 本地整句模型：`bundle.sh` 把 `data/models/hanzhang-tongbian/`（或 `QINGJIAN_P2C_MODEL_DIR`）打进 `Resources/models/hanzhang-tongbian/`，通变优先；知微放 `Resources/models/hanzhang-zhiwei/` 作回退，用户目录的对应模型优先于随包同类模型，旧用户目录仍可读取。`host/model/mod.rs` 在后台线程加载并预热（首次 Metal 编译）后
  `set_async_sentence_scorer` 接上，`refresh` 每键先读应用光标前 64 字给 Engine 当前文、查询后 `schedule_rescoring`，`RescoreMonitor` 停键 80 ms 请求、20 ms 轮询，
  结果到了重查一次只重画当前页（翻过页 / 动过高亮不动）；「云服务」页有开关（`[model] enabled`）。
- 端到端验证可用 `osascript` 的 System Events 往 TextEdit 发按键再读回文本（终端需要辅助功能权限；输入法得在中文模式）。

## apps/windows

一个产品两个 package：`server`（Server 进程：IPC 分派 + Engine + 命名管道 + 自绘候选窗与悬浮状态条）与 `tsf`（TSF 文本服务 DLL，lib 名固定 `qingjian_tsf`），
外加 `settings`（WinUI 3 设置程序，含「辅码」页）与 `installer`（Inno Setup）。
设置的共用 `panel/controls` 使用原生主题卡片与 Grid：名称、说明自动换行，控件按内容占宽，页面限制内容宽度并统一间距；通用与云服务页按用途分组。页面按标题保留身份，切换页面重置滚动位置，同页修改保留焦点。配置读写与即时生效方式保持一致。
Server 侧辅码接线：`RouterConfig.aux_code_key` / `aux_code_show`（`apply_config` 热加载）、`assembly` 从随包 `codes/` 与用户 `codes/` 装码表
（`[aux_code] disabled` 过滤，`code_tables::load`）、按键在 `dispatch/key/input.rs` 分流（触发键进辅码态、辅码态里字母进码段、
大写（`shift_letter = "compose"`）先清码段回拼音态再进缓冲区、标点先上屏高亮候选再转全角）、候选窗 `ui/candidates/row.rs` 的 `Row.code` 把码用方括号括起来紧跟在候选词后面（不进 annotation），拼音行 `view.rs` 给码段加下划线。
热加载的 `dicts/` 与 `codes/` 目录与启动同款（修过一处传基础目录的错）。不合成一个 crate，因为 DLL 不能带 Engine 的依赖树，见 `apps/windows/README.md`；
协议类型在 `qingjian-platform::protocol`，设计见 `docs/design/architecture.md`「Windows：TSF」。

Windows 的 `dispatch/mode` 管理可选的初始英文与按应用模式记忆（`[general] default_english` /
`remember_mode_per_app`，缺省关闭）：exe 名不区分大小写，相同 exe 的会话共享；未知宿主按会话隔离。
应用记忆只驻留 Server 内存，配置中的模式策略变更时重置；模式焦点与组句焦点分开，避免切应用时丢掉待提交的输入。
`InputSettings.restore_mode` 让启用这些设置的 DLL 重连时先取 Server 状态，不用旧状态覆盖默认值；旧协议缺字段按 false 处理。
输入方案由 `[general] scheme` 一处决定，Server 启动与热加载各装配一次；形码的码表用 `dispatch::code::find_code_table` 找
（用户目录 `wubi/wubi86.tsv` 优先，随包 `assets/wubi/wubi86.tsv` 兜底——走 `assets/` 与 emoji / levels 一致，开发布局也对得上），**路径在启动时定下、热加载不重新找**。
选了形码却没有码表文件时只警告并按拼音跑——配置说五笔、引擎还在拼音是静默错位，宁可吵。
中英模式的两项设置（`[shortcut] switch_mode` 切换键：勾选 shift / control / ctrl+alt+space，`[general] english_mode` 内置英文模式开关）
由 Server 经协议下发给 DLL（`InputSettings`，见下文「按键行为设置」），改完在下一拍（约 320 ms）生效；
`ctrl+alt+space` 走 TSF 保留键登记（`com/key/preserved.rs` 的 `GUID_SWITCH_MODE`）。系统的 Ctrl + Space（「输入法/非输入法切换」）由设置页单独列项，`settings/src/panel/system_hotkey.rs` 通过 `ImmGetHotKey` / `ImmSetHotKey` 读写 `IME_CHOTKEY_IME_NONIME_TOGGLE`，不写入 `switch_mode`、不重复注册 TSF 保留键；同一项也会影响其他简体中文输入法。TSF 适配它：
它翻的「输入法开 / 关」compartment（`com/mode/sink.rs`）关 = 英文、开 = 中文，我们切模式时把开关写成一致；开关一变也作废被截走 Space 的那次「单击 Ctrl」。
模式缺省全局共享，启用按应用记忆后由 Server 按宿主保存；当前激活值在 `Router.english`。DLL 激活 / 得到焦点 / 轮询时 `SyncMode` 取回，用户切了 `ModeChanged` 报上去。会话号用线程 id（`com::session_id`）——TSF 的 client id
各进程都是同样那几个值，拿它当会话号会在 Server 那边撞号。四条切换入口都汇到
`service/mode.rs::set_english_mode` 一处拦住；状态条点击在 Server 侧（`dispatch/status/mod.rs`）按同一项拦，
设置界面在 `settings/src/panel/pages/general.rs`。

TSF 原有数字 / OEM 标点 / 空格键码按当前布局用 `ToUnicodeEx` 解析（bit 2 避免改变键盘状态），
仅接受单个非代理项 UTF-16 单元。字母、小键盘和 AltGr 处理不变，不保证组合音符输入。
没在组句的数字在 `OnTestKeyDown` 先问 Server（`key_sink::preflight_digit`）：Passthrough 则 Test 不吃、键原生进应用
（避免 `InsertTextAtSelection` 在未设 `KEYBOARD_DISABLED` 的 `IS_NUMERIC_PASSWORD` 框里倒序）；注音等 Consumed
时把结果缓进 `pending_digit`，`OnKeyDown` 再应用。拼音显示位置（`[general] preedit`）在 Windows 上分两处落地：
Server 把它读进 `RouterConfig.preedit` 并随 `Frame.preedit_mode` 下发给 DLL，DLL（`com/service/key_sink.rs`）按
`inline()` 决定要不要放行内拼音，Server（`ui/candidates/render_data.rs::window_preedit`）按 `in_window()` 决定候选窗口顶部画不画拼音行；`window` 模式没有组句范围，光标矩形改从 `com/edit/anchor.rs::caret_rect`（当前选区）量。
连不上 Server 时 DLL 自己拉起它（`tsf/src/com/service/launch.rs`）：`ShellExecuteW` 起与 DLL 同目录的 `qingjian-server.exe`
（`uiAccess=true` 的 exe 用 `CreateProcess` 报 740），进程内 5 秒冷却 + 跨进程命名互斥体防止砸出一串 Server；
起完清掉重连退避，下一键就试。Server 只在登录时由「启动」文件夹拉起，中途挂了以前只能等下次登录。

词库导入（设置「词库」页）走 `qingjian-dictionary::import` 转成 `.qj`（空词库拒绝），多选批量、成功的从 `[dictionaries] disabled` 摘掉、页面显示每个文件的结果；
Server 每次轮询比对用户 `dicts` 的路径 / mtime / 长度快照，配置没变也重载新增、同名更新与移除；配置解析失败时词库沿用上次有效的开关（#36）。

中英切换键（`[shortcut] switch_mode`）与内置英文模式开关（`[general] english_mode`）得在**按键到达之前**就知道
（单击判定在 `OnTestKeyUp`、是否登记语言栏按钮），但 DLL 跑在每个应用进程里、拿不到 Server 那份配置，
`%APPDATA%\Qingjian` 对 AppContainer 里的商店应用也读不到（那是给输入日志和 `.env` 用的目录，不该加 ACE）。
所以由 **Server 读配置、经协议下发**（`InputSettings`：`OpenSession` 回包带一次，之后每拍 `SyncMode` 跟着走），
DLL 不读文件、不查 mtime。`SessionOpened` 只回过协议版本对得上的 DLL——老的 `open` 是只写不读，
多回一条会被它当成下一次 `Poll` 的应答而报错，那条连接就废了；老 DLL 从 `ModeSync` 那一拍也能拿到同一份（新字段直接忽略）。

Windows 可选的 `[shortcut] toggle_punctuation` 经 `InputSettings` 下发，由 TSF 保留键触发原有标点菜单命令；
修改或关闭时撤掉旧登记，句号使用 `VK_OEM_PERIOD`，不能使用字符的 ASCII 值（那是 Delete）。
首次获焦可能早于 `Activate` 设置 `thread_mgr`，因此保留键同步必须在设置值缓存命中前执行，管理器就绪后才能补登记。
`extra_page_keys` 与主翻页键并用，只影响候选翻页，不覆盖表达式、直输段或辅码触发键。

## assets

- `assets/sample/`：手写样例词库与释义表，不是产品数据。
- `assets/wubi/wubi86.tsv`：五笔码表（`dict-convert wubi` 生成，来源与许可见同目录 README，Apache-2.0）。
  `bundle.sh` 拷到 `Resources/wubi/`，Windows 安装器拷到 `{app}\assets\wubi\`（与两边 Server 的找法对齐：macOS `paths::code_table_path`、Windows `dispatch::code::find_code_table`）。
- `assets/emoji/emoji-zh.tsv` / `emoji-en.tsv`：Unicode CLDR 中文 / 英文 annotations 转出的 emoji 表（Unicode License v3，可发布；中文词与英文词各配 emoji，两张表加载时合成一张），
  `cargo run --release -p qingjian-dict-convert -- --out-dir assets/emoji emoji --language zh data/cldr/annotations-zh.json data/cldr/annotationsDerived-zh.json`（en 同理）。
- `crates/qingjian-core/data/panel/{catalog,keywords}.tsv`：符号面板的分类与搜索关键词，`uv run tools/corpus/symbol_panel.py`（参数见脚本头）由维护者整理的符号库、
  Unicode emoji-test.txt（只收完全限定、不带肤色、Emoji 15.1 以内）与 CLDR 中文 annotations（名字与关键词）生成。
- `crates/qingjian-core/data/{emoji,kaomoji,symbols,words}.tsv`：编进 Core 的小表（口语 emoji 叫法、颜文字、符号，以及词库没有的那些词的读音），来源见同目录 README。
- 英文词表词频：`uv run tools/corpus/english_frequency.py data/generated/english.tsv -o data/generated/english-frequency.tsv`，再 `... english <词表> --frequency <那个文件>`。

## tools/gloss-gen

用 LLM 批量生成释义表：`cargo run --release -p qingjian-gloss-gen -- generate`（密钥读 `QINGJIAN_API_KEY`，结果 JSONL 在 `data/generated/`，不进 git、可续跑，`--limit 80` 试跑）
再 `... export`（写 `glossary-{en,ja,vi}.tsv`，产品数据在 `assets/glossary/`，见那里的 README；格式 `词\t词性. 译词[|假名]`）。只补越南语时 `generate --languages vi --out data/generated/gloss-vi-llm.jsonl`，再对这个 JSONL `export`。CLI 与 bundle.sh 用的是这些文件；打包时 `dict-convert pack glossary --language vi` 会写 `glossary-vi.qj`。

## tools/dict-convert

产品数据的生成工具，输出到 `data/generated/`（gitignore）。

- `lexicon`：从 `assets/lexicon/`（自建词库源：规范字 + 常用词 + THUOCL 领域词 + 生僻字）加 Unihan 读音（`data/unihan/Unihan_Readings.txt`）、LLM 多音字标注（`gloss-gen pinyin`，
  结果 `data/generated/pinyin-llm.jsonl`，不进 git）、语料词频（`lm-unigram.tsv`）建基础词库 `dict.tsv`（13 万条），并把 THUOCL 领域词按语料次数 < 50 拆成
  `dicts/<领域>.tsv` + `.qj`（11 本、13 万条，`--domain-keep-min`），流程见 `assets/lexicon/QINGJIAN.md`；Unihan 只给 `n` / `ng` 的字（嗯）按输入习惯收成 `en`；生僻字表 `01_characters/rare_chars.tsv`（`tools/corpus/rare_chars.py` 从「规范字表外扩充汉字」与台湾教育部罕用字 C 表合成，3.6 万字）里词库没有的字按词频 0 收、读音用表里的（词频 0：不进整句词图、`bigram` 分词跳过，语料里的日文新字体与繁体残留不会把它们统计成常用字；表里标 `everyday` 的 诶 囧 按规范字处理），音节表为此加了 `fiao`（覅）`biang`（𰻝），切分与双拼同键时让给常用音节；`--extra-words` 并入人工挑的领域词 `assets/lexicon/domain_words.tsv`（2026-09-27 起该文件另含按 jieba 词表（MIT）对照出的缺失高频词：读音逐字取 Unihan、多音字逐条人工判定（判定明细与理由在 `assets/lexicon/00_meta/polyphone-judgments.tsv`），词频按 log-log 回归从 jieba 次数折算；另含「姓氏+总」称谓层 98 条与符号词 6 条，定值依据见文件头注。这些词进语言模型同样走 `bigram --phrases`，改了词库发数据时要重跑 bigram，否则新词只拿兜底分、会被同音的 lm 词压过）。
- `english`：转 `assets/lexicon/05_english/00_all_words.tsv`；同编码优先保留含大写的专名写法（Windows ≠ windows），
  展示写法补充表 `07_display_forms.tsv` 后置读入；`cedict`：释义表备用来源。中英混杂词源在 `assets/lexicon/mixed_words.tsv`（`lexicon --extra-words`）。
- `wubi`：Rime 形码码表（`.dict.yaml`，极点 86 五笔）→ `词\t编码\t词频`（`wubi.rs`，`--name` 决定文件名，缺省 `wubi86.tsv`）。
  **码表自带的权重不用**——那是码表顺序不是语料词频，用了同一个词在形码下和在拼音下会排得不一样；词频从青简词库按**词面**交叉回填，
  词库里没有的词给 `UNKNOWN_FREQUENCY = 1`。解析复用 `qingjian_dictionary::import::rime`（与用户导入 Rime 词库同一个解析器，
  形码码表的第二列是编码，格式一样）。词库还没收的词不收（码表整张进，不做取码推导，见 `docs/plan/wubi.md`）。
- `bigram`：统计语料；`--phrases` 给短语层、`--brand` 给品牌词（`assets/lexicon/brand.tsv`，青简 210）与中英混杂词（`mixed_words.tsv`，C盘 / B站：合成计数要成分词在语料里，C 不是 token，只能直接给一元，次数对着同音竞争词定），领域词也走合成计数（语料里只有几十次的词当 token 统计会吸走成分词的二元证据）。
- `mine`：从语料挖词库没收的高频词并过滤（`oov_filter.rs`：虚词规则 + 相邻字对 PMI≥3，`--candidates` 只重过滤）。
- `phrases`：挖短语层（两遍扫语料：相邻两词、两段二元都够频的相邻三词，总次数与对话语料次数都 ≥ 2000 + 边界规则，读音由成分词拼出；我的 / 不知道 / 有没有 这类常用词表不收的组合，
  `assets/lexicon/phrases.tsv`；词库已并入过短语时重跑加 `--refresh`）。
- `pack dict|lm|glossary|codes`：打 `.qj`（释义表也进容器；`codes` 是唯一带计算的一种，见下）。
- `stroke`：CNS11643 全字庫筆順（`data/cns/`，官方 Properties.zip / MapingTables.zip 解出，gitignore）+ 大陆序覆盖表
  `assets/stroke/prc-rules.tsv` → `data/generated/codes/stroke.tsv`（随包笔画表的源数据：7,991 字、127 KB，
  1 横 2 竖 3 撇 5 折 n 点捺；首笔按《通用规范汉字笔顺规范》GF 0023—2020 全对：门字头 / 戶→户 两条前缀规则 + 66 行整字覆盖，阝第二笔随规范改竖）；`--verify` 双对照——笔画数按一级字每 12 字取 1（291 字）、首笔按一级字 3,500 全量，白名单
  `assets/stroke/residual-whitelist.tsv`（7 字）与首笔 `assets/stroke/residual-first-strokes.tsv`（408 字，对照源几何假阳性；首笔不按几何近似放行，不符的字都要逐字进白名单）各自口径之外一处不符即退出码非 0；两张对照表（笔画数 / 首笔几何类别）由 `mmh-reference` 子命令从 hanzi-writer-data 生成到 `data/mmh/`（Arphic 许可，不进仓库、不随包；缺席时跳过对照并提示）。
  来源、许可与验收记录见 `assets/stroke/README.md`。
- `pack codes`：把 `codes/stroke.tsv` 与词库（缺省 `data/generated/dict.qj`）算成随包原生码表 `data/generated/codes/stroke.qj`
  （键位 1→h 横 / 2→s 竖 / 3→p 撇 / 5→z 折 / 点捺 n→n；单字「前 4 笔 + 末笔」，不足 5 笔按实际取；词组每字首笔，
  二字 2 码、三字 3 码、四字以上 = 前三字首笔 + 末字首笔；词里有一个字不在笔画表里整词跳过）；
  `--stroke` / `--dict` / `--output` 改路径，元数据缺省「笔画」/ `OFL-1.1` / CNS11643 数位发展部署名（可覆盖），数据版本取笔画表日期。
  2026-09-20 实测：词库 92,821 词条 / 91,904 词，有码 91,773、无码跳过 131，码表 91,773 条 / 3.0 MB。

## apps/linux

`qingjian-linux-server` 为独立产品 `0.1.0-dev`，装配本地 Engine、词库、释义、频率学习、个人 n-gram、词汇记录与可选输入日志，
本地整句模型优先加载用户 `~/.local/share/qingjian/models/hanzhang-tongbian/` 或随包 `data/models/hanzhang-tongbian/`，缺失时回退 `models/hanzhang-zhiwei/`；旧用户目录兼容读取。按 `[model] enabled` 在后台加载、停键 80 ms 后重排，节拍与 Windows Server 的 `dispatch/rescore` 相同；不接云服务。配置热加载在 `dispatch/reload`：`tick` 每秒看 `config.toml` mtime 与用户 `dicts/` 快照，`[model]` / `[dictionaries]` / 学习语言按变化重建，其余无条件重设；`preedit`、`input_log` 仍要重启。`dispatch/session` 交换每个上下文的 EngineSession；真正的能力变化丢弃输入，普通焦点切换隔离保存。
默认面板插件仅转换事件，Shift 模式、候选点击、分页和失焦提交都由 Server 决定。
插件在清空预编辑之前上屏；上屏回调重入后核对生命周期和帧身份，跳过过期重画而不撤销或重复提交，见 [Linux 协议与状态](linux-fcitx5.md#协议与状态)。

Unix socket 用共享长度前缀与 Frame（当前公共版本 8，与 `PROTOCOL_VERSION` 同步，Fcitx5 插件里写死在 `qingjian.cpp` 的 OpenSession）；插件复用一条连接，每个上下文独立会话。Linux v3 扩展逐会话握手、确认 Sensitive/Password/Disable 后接受按下/释放、焦点和点击事实。
候选回报绑定连接代次、上下文和服务端帧序号，仅当前聚焦页的有效释义进入 `note_displayed`，不把生成帧算作已展示。
`[general] preedit` 使用已有 `both` / `inline` / `window`；没有新增 Linux 自绘配置。详见 [linux-fcitx5.md](linux-fcitx5.md)。


## 青墨 v0.3.0 方案适配（2026-10-22）

来源固定为青简 v0.3.0 / ae89370e。选择性移植双拼 Layout、九套内置方案、形码 CodeScheme、方案目录装配和单套辅码，保留青墨 EntryScore、动态学习、QuerySnapshot、候选布局与原生设置窗口。

- 自制方案在 Qingmo 用户目录 schemes/<id>/，与青简数据隔离；内置资源在 assets/schemes/。元信息与 scheme.toml 规则保持上游格式。导入先校验，在临时目录组装后重命名；已有同名目录另存副本，拒绝码表路径越出源目录。
- general.scheme 保留原读法并接纳用户双拼 id；general.code 选择形码，未写时兼容旧 wubi。code.<id> 的 auto_commit/top 盖过方案默认规则。SchemeSlot 避免未改变时重读码表，macOS 仅在配置/文件指纹变化时应用，避免每秒清掉查询证据。
- CodeScheme 记录码长；满码唯一自动上屏、顶字、空码清除只在纯形码、光标末尾、非英文/辅码状态下启用。set_code_table 作为旧壳兼容入口保留，默认不自动提交。代码、拼音的排序入口不合并。
- AuxCodeLookup 改为 Cow<str> 以容纳从单字即时推导的词码；WordRules 的公式使用 AaBa 等写法。aux_code.scheme 一次选一套；旧 disabled 仍可读取。macOS 补齐触发、退格和 Esc 以及候选码显示。
- key_hint 为 off/auto/always，auto 停顿为 0.7 秒。Core 提供键位/字根，现有青墨渲染器绘制独立位图，macOS 贴在不抢焦点的面板；无需 bamboo-slip 或新运行时依赖。五笔轮廓的 OFL 原文随包。
- 修复开头隔音符未消耗、逐条隔离坏短语并在保存时保留原文、用户词库文件变化自动发现；旧公开配置与青墨定制模板加入兼容检查。
- 用户说明位于 docs/user/input/qingmo-schemes.md，打包为 Resources/输入方案使用说明.md；演示方案默认不启用。

## 青墨可选兼容并击（macOS）

`qingjian-core::chord::Composer` 保留基于真实松键的状态机，macOS 不使用其松键结算模式。macOS 使用平台无关的 `TimedComposer`：仅首键建立单调时钟期限，后续键不延长，`expire` 或功能键 `finish` 结算时同时清除 group、held 和期限，`cancel` 也清全部状态。同键非 repeat 的下一次按下先结算旧组；连发不重复、不延长窗口；即使 run loop 晚处理计时器，下一次 KeyDown 也会按原期限分组。

镜像映射固定墨奇 c7c6de7 的 `bingji` 字母表及 11 个左手、15 个右手规则，原文与 MIT 许可在 `assets/chord/moqi/`；物理状态机参考 librime 7bc3fb0（BSD）。macOS 时间窗口参考鼠须管 46962d2 的 `updateChord/onChordTimer`（GPL v3），不依赖 IMK 是否转发 KeyUp；先前版本在飞书、Codex 的实按反馈暴露了等待 KeyUp 导致无法结算、强制结算后 held 残留的问题。

配置 `[general] chord_enabled=false`、`chord_window_ms=30`；UI 提供 15／20／30／40／60／100／150，手写配置有效范围夹到 15..=250。旧 `chord_finish` 兼容读取但不控制 macOS；真正松键模式暂不开放。Host::apply_config 继续热加载设置，不另存配置。

macOS 每控制器 ivars 的 `ChordState` 持有 TimedComposer 和一次性 NSTimer，`chordTimeout:` 在 common run loop modes 回调，按定时器身份拒绝过期回调，按 ACTIVE 控制器拒绝焦点外提交；不跨回调借用 sender，结算时从 IMK 获取当前客户端。取消／失焦／强制提交会 invalidate 并释放计时器。事件掩码只在启用时接收 KeyDown、FlagsChanged 与三种 MouseDown，关闭后恢复默认 KeyDown；非默认掩码下补回组句外点击提交行为。

macOS `imk/event_time` 用 `NSEvent.timestamp` 与 `NSProcessInfo.systemUptime` 换算物理按键时刻，供 `before_press/press` 共用；无效/合成时间戳安全回退。原生唤醒保留当前事件的送达预算，避免积压组立即超时。`preedit::pending` 跨进程写入前释放/取消旧计时器，借用不跨 RPC；返回后只有原组仍有效才重建计时器，防止嵌套 run loop 重入预编辑。`LatencySpan` 仅在阶段≥50ms时记环节与耗时；排队≥100ms每秒最多警告一次。详见[输入卡顿排查](input-stall-investigation.md)，这两处修正不等同于 Codex 实体输入已验收。

`ModelState::needs_application_context` 仅对实际加载/就绪的知微、enabled、strength>0、context_chars>0返回真；Host另保留自动空格的独立需求。首轮不需读取时将应用快照清为None，Core沿用既有会话历史回退，避免稍后开启模型时借用上一轮应用前文。位图动画tick也纳入慢阶段。见[应用前文读取边界](model-context-reading.md)。

控制器收空会话时（无符号面板、无预编辑且整个候选布局空）直接调用Host.render执行清曝光与收窗，不先读取不会用到的client.caret_rect。其他会话保留原定位流程；不因只看当前页空而误收固定位置短语、云候选或提示。此项只消除多余同步调用，未量得实际Codex卡顿改善。

Engine::chord_available/push_chord 限自然码、小鹤并排除形码混输、辅码和特殊段；成功后整组 push、只查一次候选；失败不改引擎，壳按原按下顺序走文本路径。已有完整拼音且没有暂存组时，辅码触发键立即走原路径，后续辅码不等待窗口。已有拼音时若 ; 要参与组合，先按同组其他键。

旧 Host.chord_preview 状态行现已移除，改为成功后独立反馈（见下文）。macOS 在首键同步用真实 marked text 建立临时 composition（已有 preedit + 暂存原键），组内追加替换同一区域，结算交原 refresh／commit 替换，取消恢复原会话 preedit 与光标且不重置候选。仅候选窗显示模式在等待阶段也短暂建立行内预编辑，以免 Electron／RPC 把首键作为普通输入再次转发。暂存阶段只更新原生 marked text，不提前查询或刷新候选；结算后刷新取得 anchor，整组首次查询仍读取一次上下文。检查包括无 KeyUp 回放、期限／同键／连发／取消和强制结算、真实 NSTimer common-mode 回调和取消，以及控制器 selector 注册；飞书、Codex 的实际输入与手感仍由用户验收。当前仅 macOS 接线，Windows/Linux 尚无并击设置入口。

兼容并击的普通标点分流由 `TimedComposer::takes` 统一判断：只有小写字母可开组，分号只能加入已有组，其他标点不捕获。macOS `emit_chord` 的串击回退尾部显式 render：标点直出可能只调用 insert_text，不触发 refresh；此前仅清 Host.chord_preview 并不能清除 CandidateWindow 已缓存的上一帧；现成功反馈采用独立浮窗和会话清理，修复“标点已输入／删除、并击提示仍留在屏幕”的生命周期缺口。

## 青墨分段暂存、候选管理与九组原生设置（2026-10-23）

- `engine/held/` 暂存候选、原始按键及查询证据，确认才调用提交/学习/统计；`Engine::is_composing` 包括只剩暂存文字的状态，`EngineSession` 同步携带暂存。
- `engine/candidate_menu.rs` 与 `frequency_learner/demotions.rs` 实现按输入码后移，独立文件 `user-demotions.tsv` 不改静态词频；在插入固定位置短语前应用。
- macOS 候选原生菜单在关闭后派发动作，并核对活动会话与候选；系统绘制和位图绘制共用候选格命中。
- `general.hold_selections` 缺省 false；`translation_pos` 与 `preedit_follows_candidate` 缺省 true；键位大小/不透明度缺省 100%，分别裁剪到 60–150 和 30–100。
- `general.traditional_variant` 可选 off/taiwan/hongkong/standard，缺项继续读旧布尔值；`shortcut.request_prediction` 默认空，复用现有手动请求与 predict.automatic，未自动启用服务。
- 九组设置保留原生控件、旧保存动作、真实统计、词库/短语子页。搜索不索引密钥或可编辑内容。详细适配与暂缓项见 `qingmo-upstream-absorption.md`。

## 墨奇 P1：单字拆分注记（2026-10-23）

- `tools/qingmo/import-moqi.py` 从固定墨奇提交 `c7c6de782c14c27541f7a8ce12be900f1f046f43` 转换 `8105` / `41448` 的第 2 个分号列及两份 OpenCC 拆分文本；输出 `assets/schemes/aux-moqi/`。码表 SHA256 与原安装版本相同，共 40586 字、40623 条码；40586 条拆分，37 条异码无提示。输入 blob、输入输出哈希、非法码和缺失项都写入 `SOURCE.json`；原注释与许可证另附。
- Dictionary 的 `AuxHintedTable` 包装原 `AuxCodeTable`，按单字＋完整码校验附加 TSV，原子替换描述；不干涉 `WordRules`。`AuxCodeLookup::decomposition` 默认返回 None，旧实现不用新增数据。
- Core 的 `AuxHintMode`（off / first_last / full）生成独立 `Candidate.aux_hint`，有 serde 默认值且不占用 reading/translation。筛选与提示来自同一张已命中的表、同一条码；不向其他异码或后面的表借提示。简繁转换改变字形时清掉原字拆分。
- `general.aux_hint` 默认 off。macOS 热加载入口 `Host::apply_input_schemes` 装配策略，`Row` 只画现成注记；原生「单字拆字提示」控件存取同一项（tag 96）。开启提示会同时挂对应辅码；关闭辅码总开关不显示提示。其他平台本轮只适配 Candidate 可选字段，尚未接设置与渲染。
- `scheme.toml` 可选 `decomposition = "decomposition.tsv"`。平台装配对坏提示只停用提示，码表照常；方案导入完整校验拆分并复制来源/许可证旁文件，拒绝资源越出目录。原有文件快照已涵盖子目录，修改提示表可热加载。
- P1 不改变主词库、候选排序、学习、`;` 语法、并击、飞键或自动提交。用户用法见 `docs/user/input/moqi-hints.md`；完整词组拆分与简繁变形后的提示留待后续。

## 墨奇 P2a：自然码无冲突飞键（2026-10-23）

- 固定 c7c6de7 README 的两条静态规则放在 `assets/flykeys/moqi/ziranma.tsv`：输入码 yq/hq 对应原码 yj/hj。SOURCE.json 和 MIT 许可同目录。小鹤顶屏版及注释中规则仅列入用户说明，本阶段不接。
- `shuangpin/flykeys.rs` 给 Layout 增加受限 TSV 追加接口；原组合若可拼成合法音节便拒绝覆盖，目标须为原表的完整音节，不允许链式别名。Layout::syllable 统一解析，Decoded::Unit.keys 仍保存原键，所以键位提示、查询、对齐消耗和规范学习共用旧流程，无新增 Engine 状态。
- `general.moqi_flykeys` 默认 false，SchemeSlot 只给内置自然码装配；切换方案不泄漏到小鹤或用户双拼。macOS Host 的方案缓存键包括该开关，设置页「启用自然码飞键」使用 tag 97，保存仍走原配置热加载。
- `engine/tests/flykeys.rs` 覆盖候选/辅码一致、编辑、原样输入、混用、部分和整词提交、规范读音学习及并击转换。物理 y+q 无显式镜像映射，保留 yq；仅字母排序不再被认作并击。完整镜像 atjp / agjp 可产生 yq / hq 后经飞键解码。
- 不启用同码多读音 qw=qia/qie，不修改词库、排序、原始按键显示或自动提交。更新了用户按键与飞键说明，包含固定版本 README、顶屏版启用/注释规则及历史说明的区别。

### P2a 扩展及显示偏好（2026-10-23）

- 获确认后将静态规则扩至 14 条；新增 yf、qo、wi、yg、rn、gn、vn、mv、jz、rm、gm、vm，全部按自然码原编码换算，不直接照抄小鹤。SOURCE.json 保留逐项转换、上游注释状态和输出哈希。现有 Layout 校验和开关不变，新增项不需要新的解码路径。
- macOS「启用自然码飞键」下增加「飞键使用说明」按钮，tag 98，复用已有 SchemeHelp 的本地资源打开方式，目标为随包 moqi-flykeys.html。构建时由 tools/qingmo/build-flykeys-help.py 从规则和来源清单生成表格，内附完整 Markdown 文字，不依赖网络或新的运行时库；原 moqi-flykeys.md 仍保留。
- 按用户要求在当前配置显式写入 general.preedit_follows_candidate=false，关闭候选完整读音覆盖实际输入的拼音行；现成 Host 呈现开关即可满足，未修改 backspace 或候选生成。设置名改为「拼音行显示高亮候选的完整读音」并说明补韵母的影响。全局默认和可选能力继续保留。

## 并击兼容串击与临时 composition（2026-10-23）

- `Stroke::mapped` 只接受实际命中 LEFT/RIGHT 规则的输出；`Engine::chord_keys` 共用可用模式、有效音节和已有半音节边界判定，供预览／push_chord 使用。映射优先，即使原 raw 也是合法双拼也不能挡住 ji→e、ni→b、kl→d、nl→v；无映射返回原文本路径，ge／vd／飞键 yq 不因排序改变。
- 删除 `Engine`／`GeneralConfig` 的 chord_serial_first 和设置 tag 99。旧配置的未知键兼容忽略，不再影响输入；本机安装时移除该废弃键。窗口仍是首键固定 30ms，显式其他时间不改。
- `chord/groups.rs` 从当前 LEFT/RIGHT 与普通单键枚举最多四键的所有语法可行组，OnceLock 缓存非空子集为位集合；所有字母都可开组。TimedComposer 仅在暂存集合不可能属于任何可行镜像组时提前 finish，按原始顺序 Emit；不做词库／候选查询。ge 仍可能加入 a 成为 ig，不能过早拆组；bx 不可能完成，可提前回退。穷举全部最多四键的集合与子集，检查不漏任何现有显式映射。
- macOS Pending 只维持原生 marked text，不启动成功反馈；成功 push_chord 后先走原 refresh_input，再发送一次独立徽标。提前 Emit 同时停止旧计时器。反馈使用 Engine::chord_keys 的结果，不单独重排或修改输入文本。
- `controller/chord/preedit` 只处理 native marked text，不把暂存键提前写入 Core、不产生额外上屏；调用客户端时不持有 Host／ivars 借用。取消直接恢复原 session preedit，避免重新查询改变高亮。Native 探针验证 replacementRange、暂存更新与取消不插入字母；仍须用户在 Obsidian 的实际 RPC／IMK 链路验收。
- 对 Obsidian RPC 源码已核对：未开始 composition 时 keydown 转发到 Neovim，compositionend 再提交文本；条件回放可得到重复原字母。当前没有实体事件轨迹，不能把该回放或 native 探针当成 Obsidian 已修复的实打证据。本轮不改用户插件、词库、排序或本地模型。

## 并击成功反馈（macOS，2026-10-23）

- 移除 Host.chord_preview 及候选状态行里的暂存提示。Controller 在 `Engine::push_chord` 成功、`refresh_input` 完成后调用 `CandidateWindow::show_chord_feedback`；无映射回退、单键、取消不触发。取消／reset_chord／commitComposition 明确清空浮窗，普通选词后候选隐藏不截断反馈寿命。
- `qingjian-render::Renderer::render_feedback` 只生成静态按键映射位图，共用 TextPainter 缓存，使用独立等宽字体与浅深色徽标配色，不替换候选 retained scene、动画时钟或点击区域。BitmapPainter 不覆盖候选 image；系统绘制模式的备用画笔在配置阶段准备，避免按键时加载字体。
- `candidates/feedback`：Timeline／Toast 用 Instant 维护两条有界记录；默认 60ms 出现、保持至 250ms、650ms 到期，挤开上移 24pt／160ms 退场且不延长原期限。State 只移动两块不抢焦点、点击穿透的 NSPanel 和调整透明度（浮窗关闭系统阴影，柔和阴影在位图中绘制）；Ticker 弱引用 State，common modes 下刷新，记录清空立即 invalidate。动画与 IMK 收集窗口的 NSTimer 无关，回调不查询引擎、不访问客户端。
- 默认 general.chord_feedback=true、chord_feedback_ms=650，手写时长夹在 300..=1200；UI 提供 400／650／900 和开关（tag 99／190），Host 原配置通路应用，不影响 chord_window_ms。关闭 animations 或系统减少动态效果时静态显示、直接替换旧条，并用一次性定时器收尾。
- 浮窗优先放候选框上方右对齐，预留旧条上移空间；碰到光标、候选或屏幕边缘则尝试旁边／下方，仍放不下就省略。全屏 Space 沿用候选面板重新建窗策略。真实输入、视觉与多屏 Space 行为仍需用户实测；自动时间曲线／几何测试与位图渲染不替代 IMK 端到端验收。

## 并击反馈与演示的视觉对齐（2026-10-23）

- 根因是反馈定位使用 `NSPanel.frame()`，其中包含候选渲染器约30pt的透明阴影留边，造成可见徽标向上、向右偏移。CandidateWindow 在 show 时单独保存 `content_frame`（可见卡片矩形）；反馈以其右上边缘定位，间距8pt。键位帮助原布局不在本次范围。
- 原实现使用候选的文楷字族与 status.separator 的深色；改为配置阶段预载系统等宽字体（SF Mono／Menlo 等回退），按键12pt、输出15pt中等字重、24pt行高、34pt可见高度、9pt间隔、浅边框与柔和阴影。浅深色配色取独立反馈规格，不受候选字体或状态条高对比分隔线影响。
- 反馈位图也具有独立的内容矩形与阴影留边；BitmapPainter、CandidateView、Feedback／State 传递完整 ViewBounds，定位只使用内容大小，再减内容偏移取得浮窗原点。这样不会把新徽标自身阴影再当成布局间距。NSImageView 明确无边框、允许随弹出动画缩放。
- QA 使用实际 Renderer、当前青墨主题和用户文楷字体、State／place／Toast／Timeline，固定在200ms；先核对原生浮窗 frame 与预期一致，再在核对窗口内显示同源图像，便于单窗口截屏。该核对不是实体按键或IMK整链路验收。视觉修正不改变650ms曲线、输入识别与词库。

## 反馈字体隔离修复（2026-10-23）

独立徽标共用 TextPainter 时，临时等宽字体曾泄漏至 Renderer::tick_at 的 retained 动画重画路径。完整 render 会重设主题字体，所以“反馈后重新 render”的旧检查漏掉了故障。现在用 text/FamilyScope RAII 保存并恢复 families 与 resolved，不改变候选样式或动画。新增固定时间的“候选过渡 → 徽标 → tick_at”像素对照测试；该测试修复前失败，修复后必须与未画徽标的基线逐像素相同。


### 飞键成功反馈与单字母 Tab 快捷词

- Core `engine/feedback/`：`push_with_feedback` 为末尾新小写按键返回 FlykeyFeedback，`completed_flykey` 供成功并击后读取。依据当前 Layout 的实际飞键表和 Decoded 最后单元，不跨音节边界匹配。编辑、查询、重画不触发事件，不修改预编辑。
- macOS `imk/controller/feedback.rs`：两种成功事件按独立开关组合为一条输入/输出标签，复用候选窗外的位图反馈。refresh 可能重入 IMK 失焦，显示前检查当前控制器仍活动；取消与失焦继续清空共享队列。渲染器字族切换必须使用 FamilyScope，覆盖保留场景动画 tick，不能只验证完整 render。
- `engine/short_words.rs`：26 条编译期 TSV 来自 `assets/shortcuts/moqi/`，目标以 Shortcut/Custom 候选经既有 commit 上屏，不加入 CandidateLayout 或普通排序。个人同码短语按位置优先，系统词按当前 OpenCC 转换，个人文本原样，不写调频。开关在 macOS Host 每次配置热加载时应用，不受方案装配缓存影响。
- 设置键 `flykey_feedback` 与 `moqi_short_words`，默认为 true/false；macOS 设置 tag 191/192，反馈时长沿用 chord_feedback_ms。打包附带来源和许可，更新资源需核对固定 SHA 与列选择。


### P3b：二码 Tab 超级简拼与反向学习提示

- engine/short_words/：一/二码分别开关，table.rs 用 OnceLock + BTreeMap 共用正反向索引；静态表为 assets/shortcuts/moqi/{ziranma,super-two}.tsv，26/669 条。不进入常规 CandidateLayout、不写新调频，仍用 Shortcut/Custom 和既有 commit。
- short_code_hint 只对允许的正常输入生成更短编码，最短优先；所有提示通过 resolve_short_word 再核对实际文本，防止个人覆盖、关闭某档或简繁转换造成提示与结果不符。Shift 临时大写沿用 Composition::has_shifted，不分配原始全文来判断。
- macOS 状态行：显式状态 > 当前 Tab 目标 > 高亮词的短码学习提示；其余 UI 和候选排序不变。Host 每次配置热加载应用开关，不依赖方案缓存是否变化。新键 moqi_super_two/short_code_hints，设置 tag 193/194/195。
- build-flykeys-help.py 增加 --short-codes 模式，按 SOURCE.json 校验静态表哈希，生成带本地搜索的完整码表及操作说明；原飞键帮助改用共享样式并校正旧的无映射 yq 说明。仍无 Markdown 或脚本运行时依赖。


### Markdown 说明册与双份保存（2026-10-24）

- tools/qingmo/export-manuals.py 从 docs/user 生成独立 Markdown 说明册，移除站点 frontmatter 后补正文标题，保留九份常用说明在顶层，其余通用/其他平台/历史内容收进参考目录。全部本地 Markdown 链接按导出路径改写，写出前逐一验证。
- 静态飞键、一/二码表从已锁定数据及来源清单生成，校验 SHA256 和 14/26/669 条数；说明册保留来源和原 MIT。只读公共文档与静态表，不导出个人词库、学习、日志和配置。
- 输出为新目录且使用隐藏暂存目录后整体改名，已存在的目标拒绝覆盖；本轮分别保存到文稿目录与 Obsidian 当前库的长期学习/笔记，字节哈希校验一致。它们是此次快照，不在后续构建中自动覆盖用户笔记。
- macOS 的 SchemeHelp、MoqiFlykeysHelp、ShortWordsHelp、PreferencesHelp 均打开包内 manuals/ 下对应 .md；bundle-macos.sh 调用导出器生成整套说明册，不再生成旧 HTML 说明页。build-flykeys-help.py 仅保留为历史工具，当前打包不调用。


### 词库滚动与完整英文词竞争修复（2026-10-24）

- macOS DictionariesPage::build 接收标签页实际可见高度，列表视区按说明区剩余空间计算，不再固定至少六行而让外层裁切。列表自身负责滚动；rebuild 对未变化的 DictionaryInfo 快照跳过重建，数据变更时保留距列表顶部的偏移并限制到新范围。
- query_phonetic 将已计算的 reliable 标志显式交给 insert_english。语法上合法的音节不能代替“完整中文词”证据：精确英文命中在没有可靠中文整词时先于临时组句；明确英文选择多于同码中文选择时也可优先。中文优先开关、可靠中文冷首选、缩写、个人选择及辅码分支保留。不改中文 EntryScore 或组句词频。
- 真实雾凇 CLI 复现 obsidian → ou si di an → 藕丝＋堤岸；修复后英文首位，冷词库及本机学习快照隔离回读均通过。旧实现两项优先级回归失败；修复后英文相关 20 项和 Core 全部 449 项单元测试通过。
- 当前 macOS 主库入口为 rime_ice::load，未加载旧青简中文主库；本轮不清空学习记录、不删旧开发参考资源。英文测试由 tests/english.rs 收进 tests/english/mod.rs，优先级边界独立放 priority.rs。


### P3c：三码 Tab 超级简拼（2026-10-24）

- assets/shortcuts/moqi/super-three.tsv 为固定 c7c6de7 的 14,607 条三码；SOURCE.json 记录输入 Git blob、输出 SHA256、筛选方式和词长分布。原表的 11 条二字项不另行删去，三码是编码长度。
- short_words/table.rs 增加独立 OnceLock 表，启用 set_moqi_super_three 时预热；查询/提示共用同一正反向索引，不在按键路径重复构建。Core 一/二/三码开关独立，继续走同一个 Shortcut/Custom commit，无普通候选插入或调频修改。
- 配置键 moqi_super_three 缺省 false，macOS tag 196，每次热加载应用；输入/提示资格继续限制普通自然码、光标末尾、无辅码/混输/英文/暂存选词。个人覆盖与字形转换均由正向输出核实。
- export-manuals.py 把三码码表拆为 26 个前缀子表及一个总目录，单表不超过 676 条；根目录链接只列总表，保持原 13-资料来源与许可.md 等路径不变。说明与来源均为 Markdown。


### 墨奇 P4a：任意字与差异字辅码（2026-10-24）

- `engine/aux_code/` 将触发/码段、策略、单字缓存、差异分组和注记分开；`AuxMatchMode` 的 word / any_char / difference 共用原 `AuxCodeLookup`，旧配置默认 word。`query/phonetic` 在原 rank/500 候选上限之后调用同一过滤入口；Word 的完全匹配、码长与稳定排序保持原义。不同策略不修改 EntryScore、简码或 commit。
- 单字前缀匹配优先；失败时可逐字取一个首码，保持文本次序且不能重复使用同一字。多码按表的顺序查，缓存只活在本次查询，缺码/注记不会跨方案复用。差异模式按候选原序找首个有实际差异的等长组，有差异位命中只留组内命中项，否则回退全部候选的任意字匹配。参考固定 c7c6de7 的 `lua/aux_lookup_filter.lua`；保留青墨分号及完整码段，不照搬原版最多两位的截断。
- 非筛选时，开启辅码显示或拆字提示可展示词中各字的首条码；筛选时展示实际命中字和字符位置，拆分仍要求同表同码。位置用于说明，不是 Alignment/音节约束。简繁字形变化沿用隐藏原拆分的保护；翻译字段和上屏文本不借作说明。
- `[aux_code] match_mode`（默认 word）；macOS tag 197 的原生下拉菜单直接保存同一字段。`same_tables` 排除仅筛选策略的变化，避免热加载无谓重装表并清空码段。CLI 与 Windows 装配/热加载接 Core setter；Linux 尚无相应辅码输入接线，本轮未扩展。Windows 只保持源码接口，未真机验收。
- 覆盖字符位置/非 BMP 字、等长组选择、单字多码、按序首码、三位不截断、共享字回退、零命中/删除恢复、真实候选分页选择与规范拼音提交；该阶段未包含 P4b，后续定位实现见下文；不接入 Rime/Lua 运行时。实测/安装与实体输入分别记录在本轮备份目录。


### P4a 正常候选的组合首码提示（2026-10-24）

`aux_code/filtering.rs` 在未筛选（含分号后的空码段）且启用辅码显示/拆分提示时，为任意字/差异字方式的词组同时生成 `Candidate.aux_code` 与逐字 `aux_hint`。组合码取同一批已显示单字码的首位、按字序连接，二字词如 `[dp] · 涉[du] 及[pn]`；更多字也逐字连接，不混用整词方案可能不同的词码公式。有任一字缺码时仅保留已有逐字提示，不制造部分组合码。macOS Row 原有编码优先、注记随后绘制即可，不改平台渲染、筛选、词序、提交或配置。沿用已有显示回归，补组合码可用于筛选和缺码隐藏的断言；实机视觉仍需用户确认。


### 短英文缩写位置与双拼学习键（2026-10-24）

- 英文附加候选从 extras.rs 收入 extras/english.rs，原快捷项和符号仍留 extras/mod.rs；分类在 extras/abbreviations.rs。默认中文普通拼音/双拼候选里，2–3 字母的明确缩写放到第 5 个文字候选，同一短前缀的英文补全随后；不足四项不造空位，没有中文时不强行延后。位置在 query() 的普通候选生成后、显式降权和固定短语前决定，日志、CandidateLayout 和提交都消费同一列表；只移动英文候选，不改中文词条评分。
- 分类同时参考显示形式、随包 WordList 的原写法（避免个人小写形式绕过），以及 assets/lexicon/english-short-abbreviations.txt 的小写缩写/单位补充。全大写或非首字母大写的短形式识别为缩写，to/in/go 和正常首字母大写词保持普通策略。补充表编译进 Core，无新依赖或运行时数据加载，不新增词条。英文模式、原样 Enter、形码/混输沿用原行为；显式置顶/降权优先。
- insert_english 用 consumed_by 取得与中文 commit 相同的规范学习键，而非用原始双拼键读取中文选择：ui→是读 shi，db→都读 dou。同时要求 consumed 覆盖当前完整 scope，防止 ru→如 的大量记录压低 rust 这样的完整英文。读取原有学习数据，不迁移/清空、不增加重复学习账目。
- 旧“选过 OK/MP 就越过两字母保护”的测试契约由这次明确授权替代。回归覆盖已学习 UI/dB 的第五位与数字提交、少/无中文、普通短英文、规范拼音学习、前缀保护、英文模式/Enter/置顶及页尾 emoji。自动检查、本机安装和实体输入分别记录于本轮备份目录。


### 本地整句辅码筛选（2026-10-24）

query/phonetic 在未经过辅码过滤的词库候选上调用原 insert_sentence，使可靠词准入/去重/备选上限不变，再把 Candidate 列表交给 aux_code/filtering。Word 非空码段保留只词库；AnyChar/Difference 增加本地 Sentence，来源类型与音节不重造，QuerySnapshot.paths 仍由原 remember_path 保存并用于提交。空码段/未筛选时新方式也可展示整句组合首码及逐字提示。外部来源在统一过滤入口拒绝。

query/generating 的辅码非空门控避免触发直接模型生成；query/converting 在该状态不构造英文尾混排句，但保留完整中文读法的原备选路径。原重评分可继续影响本地路径次序，查询每次仍执行当前辅码过滤，不新增异步提交入口。云请求序号门控不变。

本轮不修改学习语义：整句的完整确认与成分学习事务仍沿用 commit/phonetic，过滤器只改 aux_code/aux_hint，不能把 Sentence 改成 Chinese。回归确认整句真实路径存在、规范拼音记账一次，以及数字布局、删码/取消、模式回退、来源限制、直接模型未调用和旧云结果拒绝。Engine::set_input 不等同于取消输入；新一段测试沿实际 clear→set_input 流程，不顺带修改该 API。


### 辅码命中注记去掉位置标签（2026-10-24）

按用户反馈，MatchedChar::annotation 只显示“字[码]：拆分”，不再加“第1字/第2字”。组合码前置与逐字拆分保留，匹配顺序与差异位仍由 Matcher 的遍历位置决定；MatchedChar 删除仅供显示的 position 字段，避免保留无用途状态。候选类型、筛选、排序、学习和提交不变。原显示回归的期待值同步更新，不新增测试框架或设置。


### CLI 结构化查询与 P5a 词库矩阵（2026-10-24）

- `--query-output <新文件>` 要求显式 config 和 positional inputs；与 replay/eval/typing/predict 等冲突。`query_report/` 共用 display::prepare 的辅码和光标输入路径，调用同一 query/异步重排收尾，保存完整原始文字、前 N 候选类型/音节、WordEvidence/Conversion、切分和计时；不提交、不补译文/云预测，分支在普通 CLI flush 前返回。create_new 防覆盖，原终端显示改为同一 prepare + print_query，交互入口保持不变。
- `tools/qingmo/dictionary_eval/` 固定 Git blob/大小的来源、逐音节分号第 0 列转换、规范读音映射及 first-table-wins SQLite 去重。只使用指定基础表，原频（含 0）不归一化或相加，原文件头与来源保留；转换格式通过不等于全部词条在 Core 可达。普通 CLI 和已有 eval-cold/replay 分别承担查询、覆盖与人工学习回放，不重写排序引擎。
- 查询矩阵使用主库快照与冻结学习副本；不读取私人输入日志或部署词表。框架拒绝输出/缓存在活动输入法目录，也拒绝直接用真实学习目录；显式空 QINGJIAN_LOG_DIR 防 dotenv 恢复实际日志位置。报告模型/云/旧 LM/模糊音/个人短语关闭，语言指标去除工具/图标，UI/db 位置另外核对。
- P5a 仅离线观察：不能从人工偏技术样例推导整体准确率，不能将五表子集当完整墨奇，也不能把预期不同直接叫学习退化。六词试验最后精简为五条可选提案，现有墨奇音形只作回归；候选词条/读音验证与基线矩阵成绩分开。详见 docs/notes/p5a-dictionary-evaluation.md。


### 拼音评分底线与确认意图（2026-10-25）

EntryScore::value 取 system/user 较佳值，预选在原始词频域保留相同系统底线，避免动态衰减降低系统词条。Engine::commit 仍表示显式选词；新增 commit_default / commit_with_intent，由壳传递导航、数字、点击等意图，非空辅码由 Core 提升为显式。默认拼音确认不写调频/自动造词/敲错偏好；会话链和上屏统计照常。CommitChain 记录本缓冲区是否曾显式选词，HeldSelection 保存原意图。日志新增可选 intent，旧行保持未知，CLI replay 对旧行保留旧行为。改选撤销继续读取原查询快照与动态事务，不重搜猜词。见 rime-ranking-learning-audit.md 和 user/input/candidate-learning.md。

五条可选术语保存在 assets/supplements/dev-input，按 GPL-3.0-only 附来源，用户目录独立 qingmo-dev-terms.qj 可停用；一般组句底线在未加载小表时验证。本地模型未安装、未启用，下一轮独立试点。


### 可控本地模型与多前驱 N-best（2026-10-25）

LocalModelConfig 收进 config/model/，增加显式模型选择、0–100 strength、默认关闭 generation 和 50–2000ms 结果期限。Engine::configure_neural 统一配置；同步/异步拒绝非有限分数，后台请求携带提交时间，超过显示期限丢弃。NeuralCache 另外保留 generation_expected，防旧补句清掉新请求；worker 按类型拆目录。macOS 原生模型控件 tag 201–205，ModelState 显示真实加载状态，说明入口指向随包 local-model.md。CLI 的异步收尾与生产使用同一结果期限。

Viterbi 多路径连接不再只取单个最优前驱，k>1 保留多前驱、束宽 max(8,min(3*k,48))；k=1 保留旧最优路径。RESCORE_PATHS 维持6（12条未改善诊断目标且更慢）。评分、路径快照、辅码和提交一致。对照与边界见 local-model-pilot.md。


### 可见候选证据与模型意见分离（2026-10-25）

模型结果、加载、参数、前文变化改用 invalidate_rescoring_decisions，仅清纠错决策备忘，不递增语义query_revision或清词条缓存。真实词库／学习变化仍走forget_span_cache。prepare_rescoring隐藏补查恢复last_query、traditional_map和last_rescored，平台不得用普通query覆盖未重画的可见证据。QuerySnapshot新增Correction与complete，确认时优先读展示纠错，查询构建中仍用active_correction。同步换模型清神经分缓存。回归和原版librime最小运行对照见rescore-evidence-lifecycle.md。

### 候选补充可选试点（2026-10-25）

`model.candidate_search`默认false，只有enabled且strength>0才加载。`qingjian-lm::CandidateSearch`统一后台映射、状态与关闭取消通道；三平台只提供资源路径、推进poll、展示状态。资源用户`models/candidate-search/lm.qj`优先，随包models同子目录次之，不复用主lm.qj。Core `set_search_model`只影响下次查询，不破坏可见候选快照；缺字符评分器或0影响不参与。macOS“云服务”页提供实验开关与原说明入口。异步分数到齐才重排；关闭时迟到加载不会重新接回。

补充路径入池前使用SentenceScorer声明的known_characters快照筛掉字表外字符；快照在评分器接入时取得，后台与同步一致。保留原候选的全批拒绝保护，避免字表外生僻字被<unk>强行压低；额外路径不得让原批次失去重排。

神经分缓存按“同一前文 → 输入片段 → 文本”分组。纠错/混输比较临时切片段不能清除已完成的当前句分数；换前文、换模型仍清表，所有分组合计最多1024条。CLI在总等待上限内补收新分支请求；macOS和其他壳一样，在重查产生新请求时继续调度。否则会出现CLI同步正常、后台却保留静态首选的差异。

### 长句候选覆盖补齐（2026-10-25）

Viterbi多路径束裁剪前合并重复的完整文本/读音；中间状态另保留后两词上下文，终点不需要上下文，k=1路径不去重。参考固定librime Poet::MakeSentences，使用完整键判等而非仅文本hash。全拼显示组句从原切分保留路径，再从其他完整、相同字母的切分最多补6条原样路径，统一一次模型重排；不跨显式分隔，不将合法切分变化学成敲错。双拼明确边界只有原路径。比较路径仍使用既有静态评分接口；只有生成整句会采用对应合法分隔显示，不补字母。

### 邻词边界实验（源码/CLI阶段）

已接在可选search管线内：从前2条无改写、无占位路径移动邻词边界，两边都必须真实存在；主评分完整重算，字表保护，原池保留，最多4条。先评分再按文本/读音去重；统一交给现有模型。不默认开启，实际应用尚未更新，详见boundary-search-experiment记录。

### 候选补充的显示名额（2026-10-25）

`engine/query/search/paths.rs` 携带原路径与补充来源标签，独立于可选诊断快照。`segmented.rs` 对其他全拼切分分别保留两类路径预算，`converting.rs` 对有效长句保留最多三条原整句和两条补充整句，仍按统一分数排列；短输入及关闭实验沿用原规则。去重/占位/词级碰撞检查之后才计数，旧整句不因新增路径被前三截断。`boundary.rs` 查询内缓存用 `Rc<Vec<...>>` 共享只读词表，不进入 Engine 跨线程状态。详见 [可见整句保留](visible-search-retention.md)。macOS 模型状态结合实际加载结果与强度显示；影响 0 明示暂停重排。

### 本地模型前文控制（2026-10-25）

`LocalModelConfig.context_chars` 允许0..64、默认64，非法值明确拒绝。`Engine::set_neural_context` 复用原来的字数截取，变化时清神经缓存/纠错决策，保留可见候选凭据。macOS原生设置提供输入框，Windows/Linux配置同义；CLI的显式`--neural-context`优先于配置，保留原CLI实验范围。知微使用前文，通变仍仅认拼音。五档与上下文对照见[模型参数核对](model-calibration.md)。

### 原双拼的应用内分隔（2026-10-25）

`Engine::shuangpin_key_preedit`依据当前Layout解码单元为原键添加显示分隔，保留显式隔音符、未解析尾段、大小写、暂选文字与辅码，返回字符光标；不查询词库、不改变输入。Query在统一出口携带`key_preedit`显示快照，`marked_text/marked_cursor`原键分支使用它，候选窗口`marked_segments`仍展示解码全拼。macOS并击Pending/Cancel共用同一Core显示，避免临时切回面板全拼；Return仍用原`raw_preedit/take_raw`。修复前截图样例最小回归确实失败。

### P3d四码Tab（2026-10-25）

`assets/shortcuts/moqi/super-four.tsv`固定c7c6de7源表，109510个唯一四键/四字目标，6个同词异码均保留；重生成由`tools/qingmo/import-super-four.py`核验原Git blob再转换。`short_words/Table`共享正反索引，启用时初始化；`moqi_super_four`默认false，独立于一至三码。复用原Tab候选/提交/提示和个人短语覆盖，不插普通候选，不调频；macOS设置控件路由复用，其他平台尚未接线。说明导出按首字母拆为26页，保留来源与MIT。

### 后台多条件请求与轮次（2026-10-25）

`rescoring/batch/`定义ScoreBatch/ScoredBatch，NeuralCache待发按规范keys分组、原始scope区分用户输入与内部比较；单调request_id拒绝旧轮，completed scores仍按context/keys/text保留。clear/set_input/session及解释方式变化取消待发/在途，编辑前观察中间scope。`rescoring_pending`只指待发，`rescoring_inflight`供CLI/三壳继续轮询同一任务；同轮新请求等待回收，不重复入队。期限、补句条件与可见候选证据分别守门。CLI typing.total改为query+annotate墙钟而非阶段和。详见[请求分组](rescore-request-groups.md)、[歧义飞键审计](ambiguous-flykeys-audit.md)。


## P2b自然码同码双读（2026-10-26）

`general.moqi_ambiguous_flykeys`默认false，依赖自然码飞键、内置自然码及无形码。Layout用独立equivalences表提供qw:qia/qie、jv:ju/jiao，decode/encode主写法不变。phonetic_spellings按实际单位位置扩展合法第二读法，完整命中、代价0、非敲错；消费用候选实际读音而保留Unit.keys。详见[实现与回归](ambiguous-flykeys-implementation.md)。

CommitChain按实际消费片段收集规范键与derived标记；InputSpelling另存原单位/基础读音和应用身份，用于同码换读音的最近学习撤回，实际读音不塞进输入身份。分段合成锚定首个提交，group_end用单调log_id界定，不能按历史数组位置猜成员。Core撤回独立在commit/retraction，旧规范键规则保留；真实FrequencyLearner临时落盘/重载覆盖整词与两种分段方式。

candidate_consumes_input只约束普通双拼中文词/本地整句：已输入单位全部可匹配，临时句不能补回删除单位，词库词正常前缀补全保留；设置变化后的无效旧候选不零消费/部分消费上屏。模型按路径的实际合法派生条件分组，RescoreEvidence.keys可核对条件；缺组/非有限分整体不重排，纯静态分仍不改写。

macOS Setting Tag209，Host.applied_input指纹包含新bool；选择候选后才读取resolved_flykey_feedback，原14条反馈时机保留。新增反馈最多绘制最后两条，原字体作用域与失焦保护保留。源码/资源/帮助/模型矩阵/回退的权威记录在本轮阶段目录，不把设置GUI或Core回归当实体Codex/Obsidian输入。


### 2026-10-27：设置路由与双读热切换

macOS词库控件动态tag移至1000/2000段，静态模型201..207、四码208、双读209不变；覆盖100个索引及越界回归。SchemeSlot原装配可正确on/off，新增Settings文件写入→另一实例重载→Engine实际读法及反馈的集成回归。Host方案指纹变化时清旧反馈，完整配置应用结束后按新方案重建当前会话候选并取消旧建议；不读写应用正文、不改变实际按键。默认内置兼容反馈不再依赖额外14条飞键开关。QA窗口永久醒目标明隔离，诊断并列请求/实际双读状态。证据与边界见[设置热切换记录](settings-hot-toggle.md)。

### 纯词库候选补充来源（2026-10-28）

`model.candidate_search` 保持默认 false；`candidate_search_source` 为 dictionary / dictionary_and_order，缺省后者以保持旧试点语义。Core 的 `set_dictionary_sentence_search` 独立控制现有的有界邻词/同音词提案；辅助 `set_search_model` 保留原行为。两种来源共享原三条路径及额外名额、完整读法与字表保护，不改基础频率和提交快照。

CandidateSearch.configure 接收总开关及是否使用词序资源。纯词库模式无需资源与后台加载；切换来源或关闭会丢弃旧通道。旧混合模式的缺失/失败继续保留原候选，不静默改源。macOS 原生来源控件使用保留 tag 210，与词库动态编号分开；CLI --dictionary-search 需要显式 --neural，禁止与主模型替换实验混用。Windows/Linux 使用同一配置与控制器，实际平台安装另验。


## P4b 双拼句中定位辅码

- `engine/aux_code/positioned/` 保存原始双拼 Unit 区间及单字码前缀。菜单和编辑为事务，多个位置 AND；插删迁移、方案版本、会话与暂选快照共同维护锚点。Composition 不存序号和形码。
- `PositionFilter` 在词项排序／词图截断前过滤；SpanCache 键附相对位置签名；无约束仍用原键。词段必须可靠地一字一音对齐；无匹配不放宽。两种候选补充来源共用过滤。
- QuerySnapshot 保存约束版本及展示约束，统一提交验证凭据；迟到重排取消挂起请求。日志 `positioned_aux` 可选，旧条目按空；CLI `--aux-at N:CODE` 可重复，仅限单条查询，回放按每条自身约束恢复。
- macOS 第二次空辅码触发打开菜单，Enter 保存／Esc 撤销，复用候选窗口状态提示和原键盘路径。局部码不进入应用原键 preedit；繁体展示证据映射回原简体字。`[aux_code] positioned=false`，菜单键 `[shortcut] positioned_aux_locate/remove/clear` 默认 p/d/c。
- Windows/Linux 仅配置及协议兼容，本期没有前端入口。实体按键、切应用和长期输入由用户另验；阶段检查和安装记录见 `docs/notes/p4b-delivery.md`。


## P6 音形单字提交策略

- `engine/aux_code/commit/policy.rs` 在所有词库／用户词的精确单音节命中中按原字去重，要求完整单字码且不存在可延伸码；不按页内候选计数。可见候选需 Chinese 精确单字证据；定位／暂选／模糊／当前歧义单元等保持手动确认。
- `QuerySnapshot` 保存普通辅码与 `aux_commit_revision`；原码编辑、辅码增删和策略改变更新该版本，合并原有作用域、查询／定位版本隔离新轮次、会话与换表。
- `commit_unique_aux` 只由普通辅码字母追加分支调用；`commit_aux_top` 原子执行旧字统一提交与新字母 push，返回 Some 后壳不能再次回放新键。两者取消旧云／重排请求，不从模型或展示刷新回调触发。
- `[aux_code] auto_commit/top` 独立默认 false，macOS 两个试用控件使用 tag212／213，纯形码既有 auto_commit/top 不受影响。Windows/Linux 保持配置兼容，首版不开放此按键入口。实施状态与未验收项见 `docs/plan/moqi-p6.md`。


## 定位辅码的局部提示与显示光标

- `engine/aux_code/positioned/display.rs` 提供只供候选窗使用的 `positioned_aux_preedit`。以原键 Unit 区间插入已存/草稿 `[码]` 标记、计算字符光标，并跟随所选合法双读；不改 Composition.cursor、Query.marked_text/marked_cursor 或查询作用域。保存后显示光标回原位置，清除约束后标记消失。
- `positioned/hints.rs` 在查询末尾只装饰当前编辑音节对应字；词库词要求可靠一字一音，整句按各词段音节与字符对齐，前段儿化不造成偏移；不可靠对齐不显示猜测。字形转换时只显示目标码，隐藏原字拆分。普通辅码注记与候选排序不改。
- macOS Host.render 在候选读音显示后应用专用定位投影，状态栏不再重复草稿/摘要；该投影不进入 client.set_marked_text。辅码复用渲染器 AuxCode 下划线样式，原生回退绘制收在 candidates/view/preedit.rs；不引入新渲染状态或键盘监听。

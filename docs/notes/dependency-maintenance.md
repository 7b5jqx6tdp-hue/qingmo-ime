# 青墨依赖安全补丁

## ZIP 与 Candle

`qingjian-neural → candle-core 0.11.0 → zip 8.6.0` 命中 RUSTSEC-2026-0367、0368、0369。
这些公告涉及 `extract()` 的权限与符号链接处理；青墨的模型加载使用 safetensors，当前没有调用这些解压 API。
依赖版本仍需修复，不能仅用不可达判断代替维护。

ZIP 的官方 GHSA-4684-h2q9-2vcp 将修复版本列为 9.0.1；旧 RustSec 条目仍写 9.0.0。
本分支使用 ZIP 9.0.5，并保留正常的安全审计。

Candle 暂无包含该修复的正式版本，直接采用开发分支会带入无关改动，因此：

- 只保存 `candle-core 0.11.0` 的完整发布源码到 `vendor/candle-core`，由根 `[patch.crates-io]` 引用。
- 保留规范化发布 manifest，其他 Candle 包及 Metal kernels 继续使用 registry 0.11.0。
- 回移 [Candle #4041](https://github.com/huggingface/candle/pull/4041) 的三处 ZIP 9 文件名 API 兼容改动：错误通过 `?` 返回，解码后的 `Cow<str>` 正确借用。
- 来源、发布归档 SHA256、完整补丁与移除条件见 `vendor/candle-core/UPSTREAM.md`。
- `crates/qingjian-neural/tests/serialization.rs` 在项目 CI 中覆盖合法 NPZ 的 ASCII、UTF-8、CP437 名称，以及损坏 NPZ/PTH 的 ZIP 错误传播。

正式 Candle 支持 ZIP 9 后，升级并运行同一组兼容测试，再删除本地 patch 和 vendor 目录。

## 字体解析

RUSTSEC-2026-0192 是 `ttf-parser` 停止维护通知，没有具体漏洞或修复版本。
现有依赖链为 `cosmic-text → fontdb 0.23.0 → ttf-parser`。

根 manifest 固定 [fontdb 官方提交 aaf52203](https://github.com/RazrFalcon/fontdb/commit/aaf5220300454ce30d07fb88d9722927521b7799)：
该提交仍声明 0.23.0，满足现有 cosmic-text 约束；官方内联其所需的最小解析子集，移除了外部 `ttf-parser` 依赖。
保留现有 cosmic-text 的 `set_optical_size` 补丁；直接切换 cosmic-text 官方分支会丢失该 API。
后续 cosmic-text 能同时提供维护中的 fontdb 与光学字号支持时，再移除这两处精确 revision patch。

这不表示所有字体解析风险均已排除。真实候选窗字体、emoji、字号与绘制效果仍需单独验收。

## 自动升级边界

Dependabot 暂缓 `windows-numerics` 和 `taffy` 的 0.x minor 更新。
前者必须与 windows-rs 的类型版本一起迁移；后者先完成布局 API 适配与视觉验收。
patch 更新继续开放，已知漏洞审计保持启用。

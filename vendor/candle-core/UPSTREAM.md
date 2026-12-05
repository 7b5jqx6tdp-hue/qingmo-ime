# Candle Core 局部兼容补丁

来源：crates.io `candle-core 0.11.0` 的完整发布源码。

- 发布归档 SHA256：`5ecb245093b0f791b89d3420c3df9c6d49c60ab63ba54db896bf8a3baf486706`。
- 发布源码 commit：`31f35b147389700ed2a178ee66a91c3cc25cc80d`。
- 保留发布包的 LICENSE、规范化 Cargo.toml、源码、示例和测试；省略缓存标记与独立 Cargo.lock。
- 规范化 Cargo.toml 是实际入口，其他 Candle 包及 Metal kernels 继续使用 crates.io 的 0.11.0。
- ZIP 最低版本提高到 9.0.5，回移 [Candle #4041](https://github.com/huggingface/candle/pull/4041) 的文件名错误传播与 Cow 借用适配。
- 原始 Cargo.toml.orig 同步注明 ZIP 要求，避免后续维护时误恢复旧约束。

本地改动的完整 diff 在 `../patches/candle-core-zip9.patch`。项目侧兼容测试在 `crates/qingjian-neural/tests/serialization.rs`，由 workspace CI 执行。

升级到正式支持 ZIP 9 的 Candle 版本并通过同一组兼容测试后，删除本目录及根 Cargo.toml 的 candle-core patch。

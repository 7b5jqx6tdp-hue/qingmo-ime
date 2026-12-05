# macOS 时间窗口兼容并击参考

来源：[rime/squirrel](https://github.com/rime/squirrel/tree/46962d2efae5be70389c778d0a6c52f669072827)，固定提交 `46962d2efae5be70389c778d0a6c52f669072827`，GPL v3；GPL 原文在 `LICENSE.txt`，原文件保留 Leo Liu 等作者信息。

`SquirrelInputController.swift` 作为参考原文保留，不参与编译。主要参考 `updateChord` / `onChordTimer`：每加入一个新键重新计时，默认最后一个新键后 0.1 秒合成松键，从而不依赖 IMK 向输入法转发 KeyUp。

青墨用 Rust `TimedComposer` 记录期限，NSTimer 仅作为平台唤醒；强制结算或取消都会清除全部暂存和计时状态。定时回调按身份检查并验证当前激活会话，避免旧回调提交新组或在别的窗口补字。映射、候选、辅码和学习仍由青墨自己的 Core 处理。

用户设置明确称为「兼容并击」，可选 60/100/150ms。它是时间分组，不能等价描述成真实首键松开或全部松键结束。

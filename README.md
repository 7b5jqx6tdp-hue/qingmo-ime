# 青墨 Qingmo

基于 [青简 v0.2.1](https://github.com/yenharvey/qingjian/tree/f65ea74c9d631f9a7fd47b8725415a88577f80d2) 的个人 Rust 输入法分支。保留候选窗口、青墨主题和自然码交互，中文主词库改用雾凇拼音。

当前公开开发版为 `0.1.0-dev`，快速开始以 macOS 为例。

- 六份现有雾凇字词表合并为主词库，同词同读音按明确优先级保留权重。
- 拼音学习采用有上限的加分，同输入偏好随时间衰减；支持命令行查看词级评分证据。
- 原青简静态模型与神经重排不默认接入；青墨与青简使用独立的应用身份和用户数据目录。
- 支持自然码飞键、墨奇辅码和 Tab 简码，并提供青墨主题。

[快速开始](#快速开始) · [用户文档](docs/user/getting-started/qingmo.md) · [反馈问题](https://github.com/7b5jqx6tdp-hue/qingmo-ime/issues)

## 候选窗演示

![青墨横排拼音候选窗，展示拼音组合、词语和译词。](docs/images/candidates-horizontal.png)

| 浅色墨奇辅码 | 深色墨奇辅码 |
| --- | --- |
| ![浅色竖排候选窗，为开发、开饭和咖啡显示辅码。](docs/images/aux-candidates-light.png) | ![同一组辅码候选在深色主题里的显示。](docs/images/aux-candidates-dark.png) |

截图由项目的 Rust 渲染器使用固定示例离线生成。横排样例包含模拟联想，云联想默认关闭。

## 项目贡献

青墨在青简的 Rust 引擎与平台宿主上改造了雾凇词库构建、候选排序和有界学习，并加入自然码、墨奇及自定义输入方案。青简原始贡献者和青墨移植的版本见第三方声明。

- [词库重建](tools/qingmo/build-data.py) 校验锁定的雾凇数据后合并六份独立词表。
- [输入法引擎](crates/qingjian-core/src/engine) 负责候选、纠错和整句排序，平台宿主处理系统输入和界面。
- [固定诊断集](tools/qingmo/dictionary_eval/README.md) 用于对比词库和候选变化。

## 快速开始

需要 Rust（含 rustfmt、clippy）、Python 3 和 Xcode。已有项目内 `.tools/` 工具链时脚本会优先使用，也支持自己安装的 Rust。

```bash
git clone https://github.com/7b5jqx6tdp-hue/qingmo-ime.git
cd qingmo-ime

# 重建锁定词库并构建 target/Qingmo.app
tools/qingmo/bundle-macos.sh

# 安装独立的青墨副本，再由用户在系统设置中添加和切换
tools/qingmo/bundle-macos.sh --install
```

[使用与回退](docs/user/getting-started/qingmo.md) · [实施与验证记录](docs/notes/qingmo-phase1.md) · [词库来源与重建](assets/rime-ice/README.md) · [原上游说明](docs/notes/upstream-README.md)

## 验证

用 `cargo test --locked -p qingjian-core` 运行引擎测试。真机输入法行为可以在 macOS 系统设置中启用青墨后验证。

## 来源与许可

代码沿用 GPL-3.0-or-later；雾凇数据按 GPL-3.0-only 保留原许可。第三方代码和数据的署名见 [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)。青墨是个人修改版本，原青简的名称和 logo 不作为青墨的品牌。

维护者为 [@7b5jqx6tdp-hue](https://github.com/7b5jqx6tdp-hue)。

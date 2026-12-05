# 墨奇镜像并击的固定参考

来源：[gaboolic/rime-shuangpin-fuzhuma](https://github.com/gaboolic/rime-shuangpin-fuzhuma/tree/c7c6de782c14c27541f7a8ce12be900f1f046f43/bingji)，固定提交 `c7c6de782c14c27541f7a8ce12be900f1f046f43`。

两份 schema 保留上游原文（仅统一 LF 换行），作者字段含佛振、gaboolic。项目根许可 MIT，见同目录 `LICENSE`。青墨只移植 `chord_composer` 的字母表和镜像映射；双拼解码、候选和学习复用青墨引擎，不加载 Rime schema 或 Lua。

事件收集还参考 [librime chord_composer.cc](https://github.com/rime/librime/blob/7bc3fb0005a03aff1c086611e4d52bb7f6444fdd/src/rime/gear/chord_composer.cc)，BSD-3-Clause，原许可位于 `assets/licenses/librime-LICENSE`。Rust 状态机单独维护「已消费的按下」与「本次未结算的键」，首键松开结算后仍能正确吞掉旧组的松键和连发。

适配差异：macOS 采用与鼠须管同类的时间窗口兼容收集，不依赖 KeyUp；首键固定计时，默认 30ms，可选 15/20/30/40/60/100/150ms，见 `assets/chord/squirrel/`。原首键／全部松键模式暂不开放。单独 `;` 保留青墨辅码与标点行为；仅显式镜像变换转换、无映射不作字母重排；ji→e 等明确映射优先于普通双拼，原串击优先选项已废弃。全部字母都可能参与组合，首键需短暂收集；不能再补成镜像的组提前按原序回退，首键和无映射组不显示并击提示；仅自然码、小鹤开放；辅码段、形码混输、英文、特殊模式不做并击；默认关闭。

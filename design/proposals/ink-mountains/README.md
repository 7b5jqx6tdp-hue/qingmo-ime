# 青墨标识提案：墨山留白

日期：2026-10-18。状态：用户已确认此方向；正式矢量母版与导出规则见 `assets/branding/`。

`concept.png` 是 built-in ImageGen 生成的视觉提案，不是已安装产品的截图，也不是可直接打包的图标文件。

## 设计与使用

- 用双峰和流动的留白表达水墨山水，避免在极小图标中堆叠“墨”字笔画。
- 主色参考青灰墨色 `#233F43`，配宣纸白 `#F5F2EA`。
- 应用图标与菜单栏模板图标需要分别制作：应用图标可带浅色底，菜单栏图标必须为透明底单色轮廓。
- 此图保留原始概念。正式母版已收整为可维护的矢量路径，并生成 16、18、24、32 pt 的静态渲染对照；macOS 菜单栏与光标提示中的实际显示待用户验收。
- 当前问题来源：打包脚本将带有不透明底色和复杂字形的应用图标直接复制为 `qingmo-menu.png`，而 Info.plist 将它声明为 template icon。标识制作时应拆分这两个用途。
- 候选窗口主题、词库和输入引擎不属于此次标识修改范围。

## 生成提示词

Use case: logo-brand. Design one original, polished minimalist logo concept for 青墨 (Qingmo), a personal Chinese input method on macOS. The brand should feel restrained, Chinese literati / ink-wash culture, calm and contemporary, never ornate. Primary mark: a confident abstract ink-brush mountain-and-water symbol, built from just two or three broad, highly deliberate silhouettes with generous negative space. The flowing blank space should suggest a river or the pause of a brush. Compact square-ish silhouette; bold enough to remain recognizable at 16–24 pixels. Do not use a detailed 墨 character as the symbol; it is too dense at menu-bar size. Avoid scenic illustration, tiny dots, ink splatter, dragons, bamboo, keyboards, generic app letters, gradients, shadows or 3D. Use near-black teal #233F43 and warm rice-paper off-white #F5F2EA. Render a single tasteful editorial design presentation on an off-white background: one large central isolated symbol in flat dark ink, with the small accurate Chinese name 青墨 beneath in restrained elegant typography, and a modest quiet bottom strip showing the SAME symbol as a transparent-style monochrome menu-bar mark on both light and dark flat panels, plus an ivory rounded-square app icon version. Clear whitespace, no decorative frame, no mock device, no watermarks, no English explanatory text, no extra logo alternatives. This is a design proposal, not a claimed screenshot of an installed product. Prioritize the actual symbol's aesthetic simplicity and legibility.

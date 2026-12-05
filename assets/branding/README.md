# 青墨 · 墨山留白

用户于 2026-10-18 确认此方向。概念稿与生成提示词保存在 `design/proposals/ink-mountains/`；`mark.svg` 是收整后的正式矢量母版。应用图标采用青灰墨色 `#233F43` 与宣纸白 `#F5F2EA`，双峰间留白表现水流。细碎笔触不进入小尺寸图标。

## 生成与使用

在仓库根目录执行：

```bash
swift tools/qingmo/icon.swift target/Qingmo.iconset
iconutil -c icns target/Qingmo.iconset -o target/Qingmo.icns
```

- 应用：`icon_*.png` 生成 `Qingmo.icns`，浅色圆角底板四周保留透明留白。
- 菜单栏、输入源列表与系统输入提示：`qingmo-menu.pdf` 为 22×16pt 的透明底纯黑矢量模板，沿用青简与鼠须管的 PDF 通道。Info.plist 的四个图标键统一指向它，并保留 `TISIconIsTemplate=true`。
- `qingmo-menu*.png` 是 16pt 图形的 1x/2x 调试导出，不装入应用。`preview.png` 读取最终 PDF 后按 alpha 模拟深浅色；构建仅打包 ICNS 与 PDF。
- 母版路径只使用空白分隔的绝对 `M/L/C/Z` 命令。生成器拒绝其他命令；若扩充 SVG 语法，需同步调整生成器。
- 小尺寸将远峰右移 2、下移 1.5 个母版单位以保留缝隙，不加入文字或底板。不要将应用图标复制为菜单模板。

## 检查边界

生成器可编译执行；ICNS 可生成；PDF 的单页尺寸为 22×16pt，调试 PNG 的 16px / 32px 表示均正确声明为 16pt，32px 主体轮廓没有触及底部与右侧裁切边界；plist 与 shell 语法已检查。`preview.png` 是文件渲染与模拟着色，不能证明 macOS 菜单栏已经自动反色或切换提示已经恢复。

2026-10-19 用户实测发现上一版存在 Retina 图裁切、深色菜单栏显示黑色和切换提示空白。裁切已确认是导出缺陷：32px 位图在绘制前设成 16pt 后，AppKit 自动使用 2 倍 CTM；继续以 32 个单位绘图就重复放大。现统一先按像素绘制，最后设置 point 尺寸。原预览另行绘图而没有读取最终文件，导致漏检；现已改为读取最终 PDF。颜色与切换提示采用上述 PDF 模板方案修正，其实际效果仍待用户验收。

安装由 `tools/qingmo/bundle-macos.sh --install` 完成，现有 Qingmo.app 会先备份到 `.backups/apps/`。备份时不保留 Finder 扩展属性与 resource fork，避免影响签名校验。切换到 ABC 再切回青墨，检查图案完整性、深色菜单栏是否显示白色和光标切换提示是否有图案；若仍显示缓存图标，可注销后重新登录。系统蓝色光标提示底色由 macOS 控制。

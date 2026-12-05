# 雾凇拼音数据快照

来源：[iDvel/rime-ice](https://github.com/iDvel/rime-ice)，保留上游 LICENSE（GPL-3.0-only）与各字词表头部的来源说明。

本目录保存用户已经使用的六份源字词表；版本和 SHA256 由 `sources.lock.json` 锁定。
`personalization/dictionaries/current-qj.tar.gz` 保存对应的六份青简兼容词库，Tencent 和 others 已由原生 Rime 编译器自动注音。
自动注音没有经过逐词人工校对。

运行 `python3 tools/qingmo/build-data.py` 可从已注音快照重建主词库，不需要安装 librime 运行时。
该流程校验源文件和快照，按 8105、41448、base、ext、tencent、others 顺序合并；同词同读音使用先出现的权重，不合并不同读音。
同时输出 `data/generated/rime-ice/{id}.qj` 六份完整词库，供偏好设置独立勾选。关闭某表后按相同顺序重组合并剩余表，重复词可从后续表接续；不会预先删掉后续表的重叠词。
macOS 全选时直接映射原合并文件；运行时修改选择由后台线程重组，完成前保留旧词库。开关保存在 `[dictionaries] rime_disabled`，不与导入词库的 `disabled` 混用。
源文件更新后需要重新执行注音并更新锁定快照，不能修改 YAML 后继续沿用旧注音。

原 `.qj` 快照用于完整还原，保留原始元数据；发布的合并词库重新写入可移植的来源与许可。
旧青简自建中文词库与模型不属于青墨产品数据管线。

# 墨奇自然码飞键试点

来源：[gaboolic/rime-shuangpin-fuzhuma](https://github.com/gaboolic/rime-shuangpin-fuzhuma/tree/c7c6de782c14c27541f7a8ce12be900f1f046f43)，固定提交 `c7c6de782c14c27541f7a8ce12be900f1f046f43`。作者 gaboolic；根许可证为 MIT，原文见本目录 LICENSE。

`README.md` 飞键章节的 `derive/^([yh])j/$1q/` 展开为两条附加写法：`yq → yj`、`hq → hj`。在此基础上，按同一提交 `moqi_single_xh.schema.yaml` 的飞键段及注释规则，再将 12 条无冲突写法按音节换算到自然码，共 14 条。`ziranma.tsv` 第一列为可输入的别名，第二列为原双拼键；只追加原自然码中无法拼成音节的组合，保留原键、原始输入及规范读音。

新增别名为 yf、qo、wi、yg、rn、gn、vn、mv、jz、rm、gm、vm。换算中特别注意：小鹤 ww=wei、rc=rao、gc=gao、vc=zhao、mn=miao，在自然码分别使用 wz、rk、gk、vk、mc；不能照抄原始两键。对应原始规则、音节和转换结果逐项列入 SOURCE.json。

这是青墨对该规则的原生适配：每个双拼音节都可使用，并不执行 Rime 正则配置；Composition 保留实际输入的别名键，不将它改写成目标主码，不改词库和词频。开关仅对内置自然码生效，其他方案与用户双拼不套用。

同章 `derive/^qx/qw/` 未移植：当前自然码 `qw=qia`、`qx=qie`，需要支持同码多读音；小鹤的 qia→qw 在自然码已是原读法，无需新增。小鹤注释中的 jiao→jv 与自然码已有 ju 冲突，仍未移植。FAQ 的 u/v 兼容项是青墨已有能力，不计入新增数。

SOURCE.json 记录规则文件和参考文件哈希，供复核。适配后的 14 条静态规则共用现有开关，未引入 Rime/Lua 运行时或重写并击镜像排序。

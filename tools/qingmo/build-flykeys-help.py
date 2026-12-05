#!/usr/bin/env python3
"""从已校验的规则和来源清单生成离线飞键/简码帮助页，不引入 Markdown 运行时。"""

import html
import hashlib
import json
import sys
from collections import OrderedDict
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SOURCE = ROOT / "assets/flykeys/moqi"
STYLES = """
:root { color-scheme: light dark; }
body { font: 17px/1.8 system-ui, sans-serif; max-width: 820px; margin: 40px auto; padding: 0 22px 40px; }
h1 { font-size: 29px; } h2 { font-size: 22px; margin-top: 32px; }
table { border-collapse: collapse; width: 100%; margin: 20px 0; }
td, th { text-align: left; padding: 9px 16px; border-bottom: 1px solid #8886; }
th { background: #7ba6ac25; } code { background: #8882; padding: 2px 5px; border-radius: 4px; }
aside { background: #7ba6ac25; padding: 16px 20px; border-radius: 12px; }
pre { white-space: pre-wrap; overflow-wrap: anywhere; font: 15px/1.8 ui-monospace, monospace; }
summary { cursor: pointer; } small { opacity: .75; }
"""


def builtin_tables() -> str:
    """说明表来自内置键位导出；它不参与运行时解码。"""
    source = (ROOT / "docs/user/input/shuangpin-aliases.md").read_text(encoding="utf-8")
    tables = []
    total = 0
    for section in source.split("\n## ")[1:]:
        title, _, body = section.partition("\n")
        entries = []
        for line in body.splitlines():
            if not line.startswith("| ") or line.startswith("| ---"):
                continue
            cells = [cell.strip() for cell in line.strip("|").split("|")]
            if cells[0] == "兼容输入码":
                continue
            assert len(cells) == 3
            entries.append(cells)
        total += len(entries)
        rows = "".join("<tr>" + "".join("<td>" + html.escape(cell) + "</td>" for cell in row)
                       + "</tr>" for row in entries)
        opened = " open" if title.strip() == "自然码" else ""
        tables.append(f"<details{opened}><summary>{html.escape(title)}（{len(entries)}种）</summary>"
                      "<table><thead><tr><th>兼容输入码</th><th>完整读音</th><th>同音主写法</th></tr></thead>"
                      f"<tbody>{rows}</tbody></table></details>")
    assert len(tables) == 9 and total == 107
    return "".join(tables)


def build(destination: Path) -> None:
    manifest = json.loads((SOURCE / "SOURCE.json").read_text(encoding="utf-8"))
    descriptions = {
        row["alias"]: row for row in manifest["readme_adaptations"]
        + manifest["xiaohe_to_ziranma_adaptations"]
    }
    grouped = OrderedDict()
    for line in (SOURCE / "ziranma.tsv").read_text(encoding="utf-8").splitlines():
        if not line or line.startswith("#"):
            continue
        alias, original = line.split("\t")
        row = descriptions[alias]
        assert row["qingmo_ziranma"] == original
        grouped.setdefault((row["pinyin"], original), []).append(alias)
    assert sum(map(len, grouped.values())) == manifest["alias_count"] == 14
    rows = "".join(
        "<tr>" + "".join(f"<td>{html.escape(cell)}</td>" for cell in
                        (pinyin, original, "、".join(aliases))) + "</tr>"
        for (pinyin, original), aliases in grouped.items()
    )
    full = (ROOT / "docs/user/input/moqi-flykeys.md").read_text(encoding="utf-8")
    equiv = manifest["optional_equivalences"]
    assert hashlib.sha256((SOURCE / equiv["file"]).read_bytes()).hexdigest() == equiv["output_sha256"]
    equiv_rows = "".join("<tr>" + "".join(f"<td>{html.escape(cell)}</td>" for cell in
        (row["alias"], row["primary"], row["additional"], row["original"])) + "</tr>" for row in equiv["rules"])
    if full.startswith("---\n"):
        full = full.split("---", 2)[2].strip()
    page = """<!doctype html><html lang="zh-CN"><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>青墨自然码飞键使用说明</title>
<style>__STYLE__</style>
<h1>自然码飞键使用说明</h1>
<p>飞键是同一个音节的另一种按法，通常仍按两键。所有原编码保留，可以混用，不需要一次记住整张表。</p>
<aside>开启或关闭：青墨设置 → 输入方案 → 启用自然码飞键。只对内置自然码生效，与辅码选择相互独立。</aside>
<h2>内置双拼兼容按法</h2>
<p>这些编码原来就能输入；本次补齐成功提示，不需要额外开启14条飞键。反馈仍由“飞键成功反馈”控制。自定义方案以当前键位为准。</p>
__BUILTIN__
<h2>墨奇附加飞键表：14 条新增编码</h2>
<table><thead><tr><th>音节</th><th>原自然码</th><th>新增飞键</th></tr></thead><tbody>__ROWS__</tbody></table>
<h2>可选同码双读</h2>
<p>另开“歧义飞键：qw／jv 双读（试用）”，默认关闭。原读法、原编码与实际按键保持。输入jv先显示ju／jiao，确认后显示本次实际读音。候选窗按当前高亮显示完整双读单元，不补写尚未输入的字母。</p>
<table><thead><tr><th>双读码</th><th>保留读音</th><th>新增读音</th><th>新增读音原码</th></tr></thead><tbody>__EQ_ROWS__</tbody></table>
<p>例如 qwhr 找“切换”，jvyv 可找“教育”或“居于”。Tab 仍按已启用的简码规则选择，空格或数字选择普通候选。</p>
<p>关闭歧义时jv只提示ju，确认后不再追加读音提示。切换会清除旧提示、用新方案重新生成当前候选，原始按键保留。</p>
<h2>照着试一次</h2>
<ul><li><code>yqhq</code> 或 <code>yfhq</code>：严寒；原码 <code>yjhj</code> 仍可用。</li>
<li><code>wiyf</code>：威严；原码 <code>wzyj</code> 仍可用。</li>
<li><code>gnjz</code>：高见；原码 <code>gkjm</code> 仍可用。</li>
<li>候选出现后，仍可按 <code>;</code> 补辅码筛选，按空格或数字选词。</li></ul>
<h2>已经开启并击时</h2>
<p>有明确镜像映射才转换，无映射保留原顺序。快速输入 yq、hq、gn 可使用对应飞键，不会因镜像排序颠倒。
同组 j+i 等有映射的组合仍按并击解释。飞键和并击的成功反馈可分别开关。</p>
<p>二码 Tab 超级简拼独立使用固定词表，例如 yq + Tab 为“要求”；按空格仍按飞键读 yan 选词。
参见 <a href="moqi-short-codes.html">简码与超级简拼说明</a>。</p>
<h2>方便修改输入</h2>
<p>在「候选与显示」关闭「拼音行显示高亮候选的完整读音」，即可按实际输入查看拼音行。
例如 jx（jie）退格后显示 j，不会因为首选是“击”而显示 ji。</p>
<p>中文候选按同一个读音查询；英文仍按原字母查询，所以 hq 可能另有英文候选 HQ。关闭飞键开关即可恢复原双拼读法。</p>
<details><summary>完整文字说明、墨奇其他方案与来源</summary><pre>__FULL__</pre></details>
<p><small>本页随青墨安装，可离线查看。墨奇来源版本：c7c6de7；规则与原许可见随包 flykeys/moqi。</small></p>
</html>"""
    destination.write_text(page.replace("__STYLE__", STYLES).replace("__ROWS__", rows).replace("__EQ_ROWS__", equiv_rows).replace("__BUILTIN__", builtin_tables()).replace("__FULL__", html.escape(full)), encoding="utf-8")


def build_short_codes(destination: Path) -> None:
    source = ROOT / "assets/shortcuts/moqi"
    manifest = json.loads((source / "SOURCE.json").read_text(encoding="utf-8"))

    def rows(filename: str, length: int, metadata: dict) -> str:
        raw = (source / filename).read_bytes()
        assert hashlib.sha256(raw).hexdigest() == metadata["output_sha256"]
        entries = [line.split("\t") for line in raw.decode("utf-8").splitlines()
                   if line and not line.startswith("#")]
        assert len(entries) == metadata["count"]
        assert all(len(row) == 2 and len(row[0]) == length
                   and row[0].isascii() and row[0].islower() and row[0].isalpha()
                   for row in entries)
        assert len({row[0] for row in entries}) == len(entries)
        return "".join("<tr>" + "".join(f"<td>{html.escape(cell)}</td>" for cell in row)
                       + "</tr>" for row in entries)

    full = (ROOT / "docs/user/input/moqi-short-codes.md").read_text(encoding="utf-8")
    if full.startswith("---\n"):
        full = full.split("---", 2)[2].strip()
    page = """<!doctype html><html lang="zh-CN"><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>青墨简码与超级简拼说明</title>
<style>__STYLE__
input { font: inherit; padding: 8px 12px; border: 1px solid #8886; border-radius: 8px; width: min(94%, 440px); }
.table-scroll { max-height: 65vh; overflow: auto; }
thead { position: sticky; top: 0; background: Canvas; }
</style>
<h1>简码与超级简拼</h1>
<aside>青墨设置 → 输入方案：一码、二码分别开关；开启“简码学习提示”可边输入边熟悉。
本页可离线查看，完整二码表共 669 条。</aside>
<h2>从这三组开始</h2>
<p><code>wm + Tab → 我们</code>　<code>ky + Tab → 可以</code>　<code>yq + Tab → 要求</code></p>
<p>空格仍选当前首选。开启飞键时，yq + 空格按 yan 选词，yq + Tab 输入“要求”。
有个人同码短语时，Tab 优先选择其中位置最靠前的一条；无匹配时保持原补全或翻页。</p>
<h2>无需一次背完整张表</h2>
<p>完整输入 womf 并高亮“我们”，可看到“简码：wm + Tab”。提示只采用当前可用、实际输出相同的更短编码。
关闭学习提示仍保留短码输入时的“Tab → 目标词”。</p>
<h2>二码超级简拼：完整表</h2>
<p><label for="find-code">查编码或词语：</label> <input id="find-code" type="search" placeholder="例如 wm、我们" autocomplete="off"></p>
<div class="table-scroll"><table id="two-table"><thead><tr><th>编码 + Tab</th><th>词语</th></tr></thead><tbody>__TWO__</tbody></table></div>
<h2>现有一码快捷词：保持原样</h2>
<p>例如 k + Tab 为“可以”。这张表沿用青墨已有适配，与墨奇原版的一码超级表不同；后者 k + Tab 是“看”。</p>
<table id="one-table"><thead><tr><th>编码 + Tab</th><th>词语</th></tr></thead><tbody>__ONE__</tbody></table>
<h2>范围与停用</h2>
<p>仅内置自然码使用，不要求特定辅码。英文、大写、辅码、形码混输、工具模式、光标不在末尾、已有暂存选词时，Tab 保留原功能。
三码尚未接入。关闭二码开关可恢复两字母输入的原 Tab 行为，一码功能不受影响。</p>
<details><summary>完整操作说明、验证方法与来源</summary><pre>__FULL__</pre></details>
<p><small>墨奇固定来源版本 c7c6de7，作者 gaboolic；本表沿用 MIT，来源与许可证见随包 shortcuts/moqi。</small></p>
<script>
document.getElementById('find-code').addEventListener('input', function () {
  const query = this.value.trim().toLowerCase();
  for (const row of document.querySelectorAll('#two-table tbody tr')) {
    row.hidden = !row.textContent.toLowerCase().includes(query);
  }
});
</script></html>"""
    destination.write_text(page.replace("__STYLE__", STYLES)
                           .replace("__ONE__", rows("ziranma.tsv", 1, manifest))
                           .replace("__TWO__", rows("super-two.tsv", 2, manifest["super_two"]))
                           .replace("__FULL__", html.escape(full)), encoding="utf-8")


if __name__ == "__main__":
    builder = build_short_codes if "--short-codes" in sys.argv[2:] else build
    builder(Path(sys.argv[1]))

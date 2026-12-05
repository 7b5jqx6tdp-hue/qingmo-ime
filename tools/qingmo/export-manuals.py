#!/usr/bin/env python3
"""生成可独立阅读的 Markdown 说明册；补齐码表、重写相对链接，只写入新目录。"""

import argparse
import hashlib
import json
import os
import re
import shutil
import tempfile
from datetime import datetime
from pathlib import Path
from urllib.parse import unquote, urlsplit
from zoneinfo import ZoneInfo

ROOT = Path(__file__).resolve().parents[2]
DOCS = ROOT / "docs/user"
LINK = re.compile(r"(!?\[[^\]\n]*\]\()([^\)\n]*)(\))")
PRIMARY = {
    "input/qingmo-schemes.md": "01-输入方案使用说明.md",
    "input/moqi-flykeys.md": "02-飞键使用说明.md",
    "input/moqi-hints.md": "03-墨奇辅码与拆字提示.md",
    "input/moqi-short-codes.md": "04-简码与超级简拼.md",
    "settings/qingmo-update.md": "05-设置与新功能.md",
    "getting-started/keys.md": "06-按键与快捷键.md",
    "settings/preferences.md": "07-偏好设置.md",
    "input/aux-code.md": "08-辅码使用说明.md",
    "input/fuzzy-and-shuangpin.md": "09-双拼与模糊音.md",
    "input/moqi-roadmap.md": "16-功能进度与后续路线.md",
    "input/shuangpin-aliases.md": "17-内置双拼兼容按法完整表.md",
}


def content(source: str, fallback: str) -> tuple[str, str]:
    title = None
    if source.startswith("---\n"):
        _, frontmatter, source = source.split("---", 2)
        match = re.search(r"^title:\s*(.+)$", frontmatter, re.M)
        if match:
            title = match.group(1).strip().strip('"\'')
    body = source.strip()
    if body.startswith("# "):
        title = title or body.splitlines()[0][2:]
    else:
        title = title or fallback
        body = f"# {title}\n\n{body}"
    return title, body + "\n"


def rewrite(body: str, source: Path, destination: Path, mapping: dict) -> str:
    def replace(match: re.Match) -> str:
        target = match.group(2).strip().strip("<>")
        if not target or target.startswith("#") or urlsplit(target).scheme:
            return match.group(0)
        path, separator, fragment = target.partition("#")
        linked = (source.parent / unquote(path)).resolve()
        if linked not in mapping:
            raise ValueError(f"unresolved manual link: {source.name}: {target}")
        relative = Path(os.path.relpath(mapping[linked], destination.parent)).as_posix()
        rewritten = relative + (separator + fragment if separator else "")
        return match.group(1) + f"<{rewritten}>" + match.group(3)

    # 文档中的示例代码不能当作真实链接改写。
    lines = []
    fence = None
    for line in body.splitlines(keepends=True):
        marker = re.match(r"^\s*(`{3,}|~{3,})", line)
        if marker:
            token = marker.group(1)[0]
            fence = None if fence == token else token
            lines.append(line)
        else:
            lines.append(line if fence else LINK.sub(replace, line))
    return "".join(lines)


def table(title: str, headings: tuple, rows: list, introduction: str) -> str:
    def row(cells):
        return "| " + " | ".join(str(cell).replace("|", "\\|") for cell in cells) + " |\n"
    return (f"# {title}\n\n{introduction}\n\n" + row(headings)
            + row(["---"] * len(headings)) + "".join(row(item) for item in rows))


def code_tables() -> dict[str, str]:
    source = ROOT / "assets/shortcuts/moqi"
    metadata = json.loads((source / "SOURCE.json").read_text(encoding="utf-8"))

    def read(name, manifest):
        raw = (source / name).read_bytes()
        if hashlib.sha256(raw).hexdigest() != manifest["output_sha256"]:
            raise ValueError(f"manual table hash mismatch: {name}")
        rows = [line.split("\t") for line in raw.decode("utf-8").splitlines()
                if line and not line.startswith("#")]
        if len(rows) != manifest["count"] or any(len(item) != 2 for item in rows):
            raise ValueError(f"manual table row mismatch: {name}")
        return rows

    fly = ROOT / "assets/flykeys/moqi"
    flymeta = json.loads((fly / "SOURCE.json").read_text(encoding="utf-8"))
    rules = (fly / "ziranma.tsv").read_bytes()
    if hashlib.sha256(rules).hexdigest() != flymeta["rules_sha256"]:
        raise ValueError("manual flykey hash mismatch")
    descriptions = {item["alias"]: item for item in flymeta["readme_adaptations"]
                    + flymeta["xiaohe_to_ziranma_adaptations"]}
    aliases = [line.split("\t") for line in rules.decode("utf-8").splitlines()
               if line and not line.startswith("#")]
    if len(aliases) != flymeta["alias_count"]:
        raise ValueError("manual flykey row mismatch")
    equiv_meta = flymeta["optional_equivalences"]
    equiv_raw = (fly / equiv_meta["file"]).read_bytes()
    equiv_pairs = [line.split("\t") for line in equiv_raw.decode("utf-8").splitlines()
                   if line and not line.startswith("#")]
    equiv_rules = {row["alias"]: row for row in equiv_meta["rules"]}
    if (hashlib.sha256(equiv_raw).hexdigest() != equiv_meta["output_sha256"]
            or len(equiv_pairs) != equiv_meta["count"]
            or any(len(row) != 2 or row[0] not in equiv_rules
                   or equiv_rules[row[0]]["original"] != row[1] for row in equiv_pairs)):
        raise ValueError("manual optional flykey mismatch")
    equiv_table = table("可选同码双读", ("双读码", "保留读音", "新增读音", "新增读音原码"),
        [(alias, equiv_rules[alias]["primary"], equiv_rules[alias]["additional"], original)
         for alias, original in equiv_pairs],
        "另开“歧义飞键：qw／jv 双读（试用）”；默认关闭，原读法与原码保留。")
    result = {
        "10-飞键完整表.md": table("自然码飞键完整表（14条＋2组可选双读）", ("音节", "原码", "飞键"),
            [(descriptions[alias]["pinyin"], original, alias) for alias, original in aliases],
            "开启自然码飞键后使用；原编码保留。详见[飞键使用说明](02-飞键使用说明.md)。")
            + "\n\n" + equiv_table.replace("# 可选同码双读", "## 可选同码双读", 1),
        "11-一码快捷词完整表.md": table("一码 Tab 快捷词完整表（26 条）", ("编码 + Tab", "词语"),
            read("ziranma.tsv", metadata),
            "沿用青墨一码习惯，例如 k + Tab → 可以；个人同码短语优先。详见[简码说明](04-简码与超级简拼.md)。"),
        "12-二码超级简拼完整表.md": table("二码 Tab 超级简拼完整表（669 条）", ("编码 + Tab", "词语"),
            read("super-two.tsv", metadata["super_two"]),
            "开启二码 Tab 超级简拼后使用。个人同码短语优先，空格保持原首选。可用编辑器全文查找编码或词语。详见[简码说明](04-简码与超级简拼.md)。"),
    }
    for source_file, metadata_key, label, count, number, extra in [
        ("super-three.tsv", "super_three", "三码", "14,607", 14, "三码指编码长度，原表另有少量二字词。"),
        ("super-four.tsv", "super_four", "四码", "109,510", 15, "原表包含生僻四字表达，固定编码以表为准；zh/ch/sh常用v/i/u。"),
    ]:
        groups = {chr(letter): [] for letter in range(ord("a"), ord("z") + 1)}
        for code, word in read(source_file, metadata[metadata_key]):
            groups[code[0]].append([code, word])
        directory = f"{label}码表"
        index = f"{number}-{label}超级简拼完整表.md"
        result[index] = (
            f"# {label} Tab 完整表（{count} 条）\n\n按首字母分成26份；大表建议搜索编码或词语。"
            "个人同码短语优先，空格首选不变。" + extra + "\n\n"
            "[使用说明](04-简码与超级简拼.md) · [资料来源与许可](13-资料来源与许可.md)\n\n"
            + "".join(f"- [{letter} 开头（{len(rows)} 条）]({directory}/{letter}.md)\n"
                      for letter, rows in groups.items()))
        for letter, rows in groups.items():
            result[f"{directory}/{letter}.md"] = table(
                f"{label}：{letter} 开头（{len(rows)} 条）", ("编码 + Tab", "词语"), rows,
                f"先开启对应{label}选项；个人同码短语优先。"
                f"[返回目录](../{index}) · [使用说明](../04-简码与超级简拼.md) · "
                "[来源与许可](../13-资料来源与许可.md)。")
    license_text = (source / "LICENSE").read_text(encoding="utf-8").strip()
    result["13-资料来源与许可.md"] = (
        "# 资料来源与许可\n\n本说明册由青墨项目的 docs/user 生成，包含青墨主要说明、相关通用说明及其他平台参考。"
        "参考中的青简或其他平台内容，以青墨当前平台设置与具体页面适用范围为准。\n\n"
        f"飞键和一至四码静态表来源：{metadata['repository']}，固定提交 `{metadata['commit']}`，作者 gaboolic。"
        "一码采用青墨已有适配，二至四码采用各自的专用超级简拼表。个人短语可能覆盖表中结果。\n\n"
        "本次只整理说明和静态表，未复制个人词库、学习记录、日志或服务凭据。"
        "墨奇拆字所用基础资料的独立许可见对应使用说明，本页 MIT 不概括其他资源。\n\n"
        "## 静态码表的 MIT 许可\n\n```text\n" + license_text + "\n```\n")
    return result


def build(output: Path, date: str) -> None:
    if output.exists():
        raise FileExistsError(f"manual directory already exists: {output}")
    sources = sorted(path for path in DOCS.rglob("*.md") if path.name != "README.md")
    mapping = {path.resolve(): Path(PRIMARY.get(path.relative_to(DOCS).as_posix(),
                  "参考/" + path.relative_to(DOCS).as_posix())) for path in sources}
    generated = {}
    titles = {}
    for path in sources:
        title, body = content(path.read_text(encoding="utf-8"), path.stem)
        target = mapping[path.resolve()]
        generated[target.as_posix()] = rewrite(body, path, target, mapping)
        titles[target.as_posix()] = title
    tables = code_tables()
    generated.update(tables)
    generated["02-飞键使用说明.md"] += "\n\n## 独立 Markdown 码表\n\n[查看飞键完整表（含可选双读）](10-飞键完整表.md)。\n"
    generated["04-简码与超级简拼.md"] += (
        "\n\n## 独立 Markdown 码表\n\n[一码完整表](11-一码快捷词完整表.md) · [二码完整表](12-二码超级简拼完整表.md) · [三码目录](14-三码超级简拼完整表.md) · [四码目录](15-四码超级简拼完整表.md)。"
        "可在阅读器中全文查找编码或词语。\n")
    index = (f"# 青墨输入法使用说明\n\n整理日期：{date}。本目录为独立 Markdown 说明册，可直接在电脑或 Obsidian 中阅读。"
             "两份是本次保存的相同快照；以后更新说明时应另行导出，个人笔记不会被自动覆盖。\n\n"
             "## 常用说明\n\n" + "".join(f"- [{titles[name]}](<{name}>)\n" for name in PRIMARY.values())
             + "\n## 完整码表与来源\n\n" + "".join(f"- [{Path(name).stem[3:]}](<{name}>)\n" for name in tables if "/" not in name)
             + "\n## 快速练习\n\n"
             "- wm + Tab → 我们；ky + Tab → 可以；yq + Tab → 要求。先开启对应二码选项。\n"
             "- jsj + Tab → 计算机；dbq + Tab → 对不起；mgx + Tab → 没关系。先开启三码选项。\n"
             "- 开启飞键后，yq + Space 按 yan 从当前候选选词；空格和 Tab 的用途不同。\n"
             "- 输入 womf，高亮“我们”，可看到简码学习提示。个人同码短语优先。\n\n"
             "## 通用与其他平台参考\n\n"
             "参考目录保留原文的通用、其他平台和历史内容，用于完整阅读交叉链接；不表示这些行为均已在当前青墨验证。\n\n"
             + "".join(f"- [{titles[name]}](<{name}>)\n" for name in sorted(titles) if name.startswith("参考/")))
    generated["00-使用说明总览.md"] = index
    # 写出前检查全部本地链接，避免导出后仍指向项目源码。
    for name, body in generated.items():
        for target in LINK.findall(body):
            link = target[1].strip().strip("<>")
            if not link or link.startswith("#") or urlsplit(link).scheme:
                continue
            path = os.path.normpath(str(Path(name).parent / unquote(link.split("#")[0])))
            if path not in generated:
                raise ValueError(f"exported manual link missing: {name}: {link}")
    output.parent.mkdir(parents=True, exist_ok=True)
    staging = Path(tempfile.mkdtemp(prefix=".qingmo-manuals-", dir=output.parent))
    try:
        for name, body in generated.items():
            target = staging / name
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_text(body, encoding="utf-8")
        if output.exists():
            raise FileExistsError(f"manual directory changed during export: {output}")
        staging.rename(output)
    finally:
        if staging.exists():
            shutil.rmtree(staging)
    print(f"已生成 {len(generated)} 份 Markdown：{output}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", required=True, type=Path)
    parser.add_argument("--date", default=datetime.now(ZoneInfo("Asia/Shanghai")).date().isoformat())
    args = parser.parse_args()
    build(args.output, args.date)

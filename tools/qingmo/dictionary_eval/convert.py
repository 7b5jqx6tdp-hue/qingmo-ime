"""按固定列提取墨奇全拼；流式去重与来源索引留在评估目录。"""

import collections
import json
import re
import sqlite3
from .sources import ROOT, digest


def canonical_rules():
    source = ROOT / "crates/qingjian-dictionary/src/pattern.rs"
    body = source.read_text(encoding="utf-8").split("pub fn canonical_syllable", 1)[1].split("\n}", 1)[0]
    return dict(re.findall(r'"([a-z]+)"\s*=>\s*"([a-z]+)"', body)), digest(source)


def parse_row(line, canonical):
    fields = line.rstrip("\r\n").split("\t")
    if len(fields) < 3 or not fields[0]:
        raise ValueError("missing_columns")
    syllables = [code.split(";", 1)[0] for code in fields[1].split()]
    if not syllables or any(not re.fullmatch("[a-z]+", s) for s in syllables):
        raise ValueError("non_ascii_pinyin")
    if not fields[2].isdigit() or not 0 <= int(fields[2]) <= 4294967295:
        raise ValueError("invalid_weight")
    return fields[0], " ".join(canonical.get(s, s) for s in syllables), int(fields[2])


def quantiles(histogram):
    result = {}
    count = sum(histogram.values())
    for percent in [0, 50, 95, 100]:
        target = max(1, (count * percent + 99) // 100)
        running = 0
        for value, amount in sorted(histogram.items()):
            running += amount
            if running >= target:
                result[str(percent)] = value
                break
    return result


def convert(cache, destination, manifest):
    destination.mkdir()
    canonical, rules_hash = canonical_rules()
    database = sqlite3.connect(destination / "entries.sqlite")
    database.execute("CREATE TABLE entries(text TEXT, pinyin TEXT, frequency INTEGER, origin TEXT, PRIMARY KEY(text,pinyin)) WITHOUT ROWID")
    stats = []
    headers = []
    for item in manifest["files"]:
        path = cache / item["path"]
        skipped = collections.Counter()
        examples = []
        histogram = collections.Counter()
        header = []
        in_body = False
        seen = 0
        batch = []
        before = database.total_changes
        with path.open(encoding="utf-8") as source:
            for number, line in enumerate(source, 1):
                if not in_body:
                    header.append(line)
                    in_body = line.strip() == "..."
                    continue
                if not line.strip() or line.startswith("#"):
                    continue
                seen += 1
                try:
                    text, pinyin, frequency = parse_row(line, canonical)
                except ValueError as error:
                    skipped[str(error)] += 1
                    if len(examples) < 10:
                        examples.append({"line": number, "reason": str(error), "text": line.split("\t")[0]})
                    continue
                histogram[frequency] += 1
                batch.append((text, pinyin, frequency, item["path"]))
                if len(batch) == 5000:
                    database.executemany("INSERT OR IGNORE INTO entries VALUES (?,?,?,?)", batch)
                    batch.clear()
            database.executemany("INSERT OR IGNORE INTO entries VALUES (?,?,?,?)", batch)
        if not in_body:
            raise ValueError(f"missing dictionary header terminator: {path}")
        database.commit()
        kept = database.total_changes - before
        stats.append({"path": item["path"], "rows": seen, "kept": kept,
                      "duplicates": seen - sum(skipped.values()) - kept,
                      "skipped": dict(skipped), "examples": examples,
                      "weights": quantiles(histogram)})
        headers.append("## " + item["path"] + "\n\n```text\n" + "".join(header) + "```\n")
    tsv = destination / "dict.tsv"
    with tsv.open("w", encoding="utf-8") as output:
        for text, pinyin, frequency in database.execute("SELECT text,pinyin,frequency FROM entries ORDER BY pinyin,text"):
            output.write(f"{text}\t{pinyin}\t{frequency}\n")
    count = database.execute("SELECT COUNT(*) FROM entries").fetchone()[0]
    database.close()
    report = dict(manifest, tables=stats, entries=count,
                  conversion="per-syllable column 0 before semicolon; original integer weights; first table wins by text/canonical reading",
                  canonical_rules_sha256=rules_hash, tsv_sha256=digest(tsv))
    (destination / "conversion.json").write_text(json.dumps(report, ensure_ascii=False, indent=2), encoding="utf-8")
    (destination / "SOURCE-HEADERS.md").write_text("\n".join(headers), encoding="utf-8")
    return tsv, report

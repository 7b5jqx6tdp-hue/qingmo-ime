#!/usr/bin/env python3
"""从已核对的墨奇快照生成四码 Tab 表，不下载文件或修改个人数据。"""

import argparse
import hashlib
import json
import re
from pathlib import Path


def convert(source: Path, output: Path) -> dict:
    raw = source.read_bytes()
    blob = hashlib.sha1(b"blob " + str(len(raw)).encode() + b"\0" + raw).hexdigest()
    if blob != "ec9cba806537a21a38e292d0821675ba73637e23":
        raise ValueError("source does not match pinned moqi c7c6de7 blob")
    rows = []
    seen = set()
    for number, line in enumerate(raw.decode("utf-8").splitlines(), 1):
        if not line or line.startswith("#"):
            continue
        fields = line.split("\t")
        if len(fields) != 2 or len(fields[0]) != 4 or not re.fullmatch(r"[a-z]{4}", fields[1]):
            raise ValueError(f"invalid row {number}")
        word, code = fields
        if code in seen:
            raise ValueError(f"duplicate code at row {number}")
        seen.add(code)
        rows.append((code, word))
    if len(rows) != 109510:
        raise ValueError("unexpected row count")
    result = "# moqi c7c6de7 four-letter Tab targets; MIT; see SOURCE.json\n"
    result += "".join(f"{code}\t{word}\n" for code, word in sorted(rows))
    output.write_text(result, encoding="utf-8")
    return {"count": len(rows), "output_sha256": hashlib.sha256(output.read_bytes()).hexdigest(),
            "source_sha256": hashlib.sha256(raw).hexdigest(), "source_git_blob": blob}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    print(json.dumps(convert(args.source, args.output), indent=2))

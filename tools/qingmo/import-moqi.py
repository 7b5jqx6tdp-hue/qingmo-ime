#!/usr/bin/env python3
"""从固定墨奇 Git 快照生成辅码及拆分提示；不读取或写入个人词库。"""

import argparse
import hashlib
import json
import subprocess
from collections import defaultdict
from pathlib import Path

COMMIT = "c7c6de782c14c27541f7a8ce12be900f1f046f43"
REPOSITORY = "https://github.com/gaboolic/rime-shuangpin-fuzhuma"
ROOT = Path(__file__).resolve().parents[2]
FILES = [
    "LICENSE",
    "moqi_speller.yaml",
    "cn_dicts/8105.dict.yaml",
    "cn_dicts/41448.dict.yaml",
    "opencc/moqi_chaifen.txt",
    "opencc/moqi_chaifen_all.txt",
]


def convert(checkout: Path, output: Path) -> None:
    def git(*args: str) -> bytes:
        return subprocess.check_output(["git", "-C", str(checkout), *args])

    if git("rev-parse", "HEAD").decode().strip() != COMMIT:
        raise ValueError(f"需要墨奇固定提交 {COMMIT}")
    sources = {name: git("show", f"{COMMIT}:{name}") for name in FILES}
    codes = {}
    skipped = []
    headers = []
    for name in FILES[2:4]:
        local = defaultdict(list)
        text = sources[name].decode("utf-8")
        headers.append(f"## {name}\n" + text.split("---", 1)[0])
        for line in text.splitlines():
            fields = line.split("\t")
            if len(fields) < 2 or len(fields[0]) != 1:
                continue
            columns = fields[1].split(";")
            if len(columns) < 2:
                continue
            for code in columns[1].split(","):
                if code and all("a" <= c <= "z" for c in code) and len(code) <= 8:
                    if code not in local[fields[0]]:
                        local[fields[0]].append(code)
                elif code:
                    skipped.append({"char": fields[0], "code": code, "source": name})
        # 常用字表优先；扩展表只补常用表没有合法码的字，不混入另一套读法。
        for char, values in local.items():
            codes.setdefault(char, values)
    table = "# 墨奇辅码；单字编码从固定上游版本提取，不含拼音、词频或原输入方案脚本。\n"
    table += "".join(f"{c}\t{k}\n" for c in sorted(codes) for k in codes[c])
    roots = {}
    for line in sources[FILES[4]].decode("utf-8").splitlines():
        char, code, split = line.split("\t")
        roots[char, code] = split
    full = dict(line.split("\t") for line in sources[FILES[5]].decode("utf-8").splitlines())
    hints = "# 字\t辅码\t首末部件\t完整拆分；仅绑定同字同码，缺失不猜测。\n"
    missing = []
    count = 0
    for char in sorted(codes):
        for code in sorted(codes[char]):
            if (char, code) not in roots or char not in full:
                missing.append({"char": char, "code": code})
                continue
            hints += f"{char}\t{code}\t{roots[char, code]}\t{full[char]}\n"
            count += 1
    assert len(codes) == 40586 and sum(map(len, codes.values())) == 40623
    assert hashlib.sha256(table.encode()).hexdigest() == "6339d6391e4206a719a4cc74a66a733c324e0ffd387187173e3c7c76d69d7475"
    assert count == 40586 and len(missing) == 37
    output.mkdir(parents=True, exist_ok=True)
    (output / "table.tsv").write_text(table, encoding="utf-8")
    (output / "decomposition.tsv").write_text(hints, encoding="utf-8")
    (output / "LICENSE-UPSTREAM-MIT.txt").write_bytes(sources["LICENSE"])
    # 原码表基于雾凇；保留其原始来源说明与 GPL，根 MIT 不覆盖这些数据的原许可。
    (output / "LICENSE-BASE-DATA-GPL-3.0.txt").write_bytes((ROOT / "assets/rime-ice/LICENSE").read_bytes())
    (output / "SOURCE-HEADERS.md").write_text("\n".join(headers), encoding="utf-8")
    manifest = {
        "source_repository": REPOSITORY,
        "source_commit": COMMIT,
        "converter": "tools/qingmo/import-moqi.py v1",
        "source_column_zero_based": 1,
        "unique_characters": len(codes),
        "code_pairs": sum(map(len, codes.values())),
        "decomposition_pairs": count,
        "skipped_codes": skipped,
        "codes_without_decomposition": missing,
        "source_files": [
            {"path": n, "blob": git("rev-parse", f"{COMMIT}:{n}").decode().strip(),
             "sha256": hashlib.sha256(data).hexdigest()} for n, data in sources.items()
        ],
        "outputs": {n: hashlib.sha256((output / n).read_bytes()).hexdigest()
                    for n in ["table.tsv", "decomposition.tsv"]},
    }
    (output / "SOURCE.json").write_text(json.dumps(manifest, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(f"生成 {len(codes)} 字、40623 条码、{count} 条拆分提示；37 条异码无对应拆分。")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("checkout", type=Path, help="墨奇固定提交的本地 Git 仓库")
    parser.add_argument("--output", type=Path, default=ROOT / "assets/schemes/aux-moqi")
    args = parser.parse_args()
    convert(args.checkout, args.output)

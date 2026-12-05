#!/usr/bin/env python3
"""校验已注音快照与源文件，再通过 Rust 转换器重建雾凇主词库。"""
import hashlib
import json
from pathlib import Path
import subprocess
import tarfile

ROOT = Path(__file__).resolve().parents[2]


def sha256(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main():
    lock = json.loads((ROOT / "assets/rime-ice/sources.lock.json").read_text())
    archive = ROOT / "personalization/dictionaries/current-qj.tar.gz"
    if sha256(archive) != lock["snapshot_sha256"]:
        raise RuntimeError("词库快照校验失败")
    staging = ROOT / "data/qingmo-import"
    staging.mkdir(parents=True, exist_ok=True)
    inputs = []
    with tarfile.open(archive, "r:gz") as tar:
        for table in lock["tables"]:
            stem = table["id"]
            source = ROOT / f"assets/rime-ice/cn_dicts/{stem}.dict.yaml"
            if sha256(source) != table["source_sha256"]:
                raise RuntimeError(f"{stem} 源文件变化；请重新注音并更新锁定清单")
            member = tar.getmember(f"dicts/{stem}.qj")
            if not member.isfile():
                raise RuntimeError(f"{stem} 不是普通词库文件")
            data = tar.extractfile(member).read()
            if hashlib.sha256(data).hexdigest() != table["sha256"]:
                raise RuntimeError(f"{stem} 词库校验失败")
            dest = staging / f"{stem}.qj"
            dest.write_bytes(data)
            inputs.append(str(dest))
    subprocess.run(
        [str(ROOT / "tools/qingmo/cargo.sh"), "run", "--locked", "-q",
         "-p", "qingjian-dict-convert", "--", "merge", *inputs],
        cwd=ROOT, check=True,
    )
    print("已重建主词库及 rime-ice/ 下的六份独立词库，逐表统计见 merge-report.json")


if __name__ == "__main__":
    main()

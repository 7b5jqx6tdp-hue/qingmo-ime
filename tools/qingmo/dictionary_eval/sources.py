"""固定源文件下载/验证；只接收清单中的基础表，不递归导入其他词库。"""

import concurrent.futures
import hashlib
import json
import subprocess
import urllib.request
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]


def digest(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def source_state():
    participants = ["apps/cli", "tools/dict-convert", "crates/qingjian-core", "crates/qingjian-dictionary",
                    "crates/qingjian-format", "crates/qingjian-learning", "crates/qingjian-platform",
                    "crates/qingjian-lm", "crates/qingjian-neural"]
    files = {p.relative_to(ROOT).as_posix(): digest(p)
             for directory in participants for p in (ROOT / directory).rglob("*.rs")}
    manifests = [ROOT / "Cargo.toml", ROOT / "Cargo.lock", ROOT / "rust-toolchain.toml"]
    manifests += [ROOT / directory / "Cargo.toml" for directory in participants]
    manifests += [ROOT / "tools/qingmo/cargo.sh"]
    files.update({p.relative_to(ROOT).as_posix(): digest(p) for p in manifests if p.is_file()})
    return {"dirty_workspace": bool(subprocess.check_output(["git", "status", "--porcelain"], cwd=ROOT)),
            "source_hash": hashlib.sha256(json.dumps(files, sort_keys=True).encode()).hexdigest(),
            "files": files}


def download(cache):
    lock = json.loads((HERE / "sources.json").read_text(encoding="utf-8"))

    def one(item):
        relative = Path(item["path"])
        if relative.is_absolute() or ".." in relative.parts:
            raise ValueError("unsafe source path")
        path = cache / relative
        path.parent.mkdir(parents=True, exist_ok=True)
        if not path.exists():
            temporary = path.with_suffix(path.suffix + ".part")
            with urllib.request.urlopen(item["url"], timeout=60) as response, temporary.open("wb") as out:
                while chunk := response.read(1024 * 1024):
                    out.write(chunk)
            temporary.replace(path)
        raw = path.read_bytes()
        blob = hashlib.sha1(b"blob " + str(len(raw)).encode() + b"\0" + raw).hexdigest()
        if blob != item["git_blob"] or len(raw) != item["bytes"]:
            raise ValueError(f"source hash mismatch: {relative}")
        return dict(item, sha256=hashlib.sha256(raw).hexdigest())

    with concurrent.futures.ThreadPoolExecutor(max_workers=3) as pool:
        verified = list(pool.map(one, lock["files"] + lock.get("reference_tables", [])))
    count = len(lock["files"])
    return dict(lock, files=verified[:count], reference_tables=verified[count:])

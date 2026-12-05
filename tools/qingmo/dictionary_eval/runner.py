"""复用 CLI 和 dict-convert 建立隔离矩阵；每次输出新目录，运行时配置/词库只读。"""

import hashlib
import json
import os
import shutil
import subprocess
from pathlib import Path
from .convert import convert
from .sources import HERE, ROOT, digest, download, source_state
from .report import summarize


def execute(arguments, logfile):
    env = os.environ.copy()
    env["QINGJIAN_LOG_DIR"] = ""  # 显式覆盖，避免 dotenv 再引入实际日志目录。
    env["RUST_LOG"] = "error"
    with logfile.open("w", encoding="utf-8") as log:
        result = subprocess.run([str(a) for a in arguments], cwd=ROOT, env=env, stdout=log, stderr=subprocess.STDOUT)
    if result.returncode:
        raise RuntimeError(f"command failed ({result.returncode}): {logfile}")


def isolated_destination(path):
    resolved = path.resolve()
    for active in [Path.home() / "Library/Application Support/Qingmo", Path.home() / "Library/Input Methods/Qingmo.app"]:
        active = active.resolve()
        if resolved == active or active in resolved.parents:
            raise ValueError("evaluation outputs/cache must stay outside active input-method directories")
    return resolved


def freeze_baselines(output):
    source = Path.home() / "Library/Input Methods/Qingmo.app/Contents/Resources/rime-ice"
    if not source.is_dir():
        source = ROOT / "data/generated/rime-ice"
    tables = ["8105", "41448", "base", "ext", "tencent", "others"]
    frozen = output / "ice-snapshot"
    frozen.mkdir()
    hashes = {}
    for table in tables:
        original = source / f"{table}.qj"
        shutil.copy2(original, frozen / original.name)
        hashes[table] = digest(original)
        if digest(frozen / original.name) != hashes[table]:
            raise ValueError("baseline changed while copying")
    converter = ROOT / "target/debug/qingjian-dict-convert"
    profiles = {}
    # 当前机器无 domains/disabled 定制时与所装主库一致；有定制时运行前明确拒绝冒称等价。
    for name, selected in [("ice-current", tables), ("ice-core", [t for t in tables if t != "tencent"])]:
        directory = output / name
        execute([converter, "--out-dir", directory, "merge", *[frozen / f"{t}.qj" for t in selected]], output / "logs" / f"build-{name}.log")
        profiles[name] = directory / "qingmo-dict.qj"
    return profiles, {"source": str(source), "component_sha256": hashes}


def profile_config(path, scheme, settings):
    general = settings.get("general", {})
    # 不序列化原配置中的 API key、个人短语、应用或机器状态。
    text = f'[general]\nscheme="{scheme}"\nmoqi_flykeys={str(bool(general.get("moqi_flykeys", True))).lower()}\n'
    text += '[aux_code]\nenabled=true\nscheme="aux-moqi"\nmatch_mode="difference"\n[model]\nenabled=false\n[predict]\nenabled=false\n'
    path.write_text(text, encoding="utf-8")


def evaluate(output, profiles, cases, learning_copy, settings):
    cli = ROOT / "target/debug/qingjian-cli"
    resources = output / "resources"
    resources.mkdir(exist_ok=True)
    english = resources / "english.tsv"
    if english.exists():
        if digest(english) != digest(ROOT / "assets/lexicon/english.tsv"):
            raise ValueError("frozen English source changed")
    else:
        shutil.copy2(ROOT / "assets/lexicon/english.tsv", english)
    coverage = []
    seen = set()
    for case in cases:
        if case["category"] != "word":
            continue
        for text in case["acceptable"]:
            key = text, case["pinyin"]
            if key not in seen:
                seen.add(key)
                coverage.append({"id": f"coverage-{len(coverage)}", "text": text, "keys": case["pinyin"], "source": case["id"], "category": "word"})
    coverage_path = output / "coverage-cases.jsonl"
    coverage_text = "".join(json.dumps(row, ensure_ascii=False) + "\n" for row in coverage)
    if coverage_path.exists() and coverage_path.read_text(encoding="utf-8") != coverage_text:
        raise ValueError("frozen coverage inputs changed")
    if not coverage_path.exists():
        coverage_path.write_text(coverage_text, encoding="utf-8")
    for name, dictionary in profiles.items():
        execute([cli, "--dict", dictionary, "--english", english, "--emoji-limit", 0,
                 "--eval-cold", coverage_path, "--cold-output", output / f"coverage-{name}.jsonl"],
                output / "logs" / f"coverage-{name}.log")
        for state in (["cold", "learned"] if learning_copy else ["cold"]):
            profile = output / f"{name}-{state}"
            profile.mkdir()
            if state == "learned":
                for file in learning_copy.glob("user*.tsv"):
                    shutil.copy2(file, profile / file.name)
            for scheme in ["pinyin", "ziranma"]:
                rows = [c for c in cases if c["scheme"] == scheme]
                if not rows:
                    continue
                config = profile / f"{scheme}.toml"
                profile_config(config, scheme, settings)
                arguments = [cli, "--dict", dictionary, "--english", english, "--config", config,
                             "--limit", 20, "--query-output", profile / f"{scheme}.jsonl"]
                if settings.get("general", {}).get("chinese_first", False):
                    arguments.append("--chinese-first")
                if state == "learned":
                    arguments += ["--user-dict", profile / "user.tsv"]
                before = {p.name: digest(p) for p in profile.glob("user*.tsv")}
                execute(arguments + [c["input"] for c in rows], output / "logs" / f"{name}-{state}-{scheme}.log")
                if before != {p.name: digest(p) for p in profile.glob("user*.tsv")}:
                    raise ValueError("query report unexpectedly wrote learning files")
            print(f"completed {name}/{state}", flush=True)
    return {"english_sha256": digest(english), "coverage_terms": len(coverage)}


def prepare_moqi(output, cache, manifest, name="moqi-core", with_inputmethod=False):
    selected = dict(manifest)
    if with_inputmethod:
        selected["files"] = manifest["files"] + [f for f in manifest["reference_tables"] if f["path"].endswith("inputmethod.dict.yaml")]
        selected["profile"] = "moqi-core-plus-inputmethod"
        selected["scope"] = "five core tables plus inputmethod; excludes all other cell/domain tables, GB18030, user and short-code tables"
    tsv, converted = convert(cache, output / name, selected)
    execute([ROOT / "target/debug/qingjian-dict-convert", "--out-dir", output / name, "pack", "dict", "--input", tsv,
             "--name", "墨奇词表对照 · " + name, "--license", "LicenseRef-Upstream-See-Headers",
             "--attribution", "gaboolic；基础来源见原文件头及现有词库许可", "--source", manifest["repository"],
             "--data-version", manifest["commit"]], output / "logs" / f"build-{name}.log")
    return output / name / "dict.qj", converted


def run(output, cache, learning_copy=None, settings_copy=None):
    import tomllib
    output = isolated_destination(output)
    cache = isolated_destination(cache)
    if output.exists():
        raise FileExistsError(f"output must be new: {output}")
    actual_user = Path.home() / "Library/Application Support/Qingmo"
    if learning_copy:
        learning_copy = learning_copy.resolve()
        if actual_user.resolve() == learning_copy or actual_user.resolve() in learning_copy.parents:
            raise ValueError("copy personal data to an isolated directory before evaluating")
    settings = tomllib.loads(settings_copy.read_text(encoding="utf-8")) if settings_copy else {}
    if settings.get("dictionaries", {}).get("disabled") or settings.get("dictionaries", {}).get("domains"):
        raise ValueError("custom dictionary selection needs a separately frozen baseline")
    output.mkdir(parents=True)
    (output / "logs").mkdir()
    execute([ROOT / "tools/qingmo/cargo.sh", "build", "--locked", "-q", "-p", "qingjian-cli", "-p", "qingjian-dict-convert"], output / "logs/build.log")
    manifest = download(cache)
    profiles, baseline = freeze_baselines(output)
    profiles["moqi-core"], converted = prepare_moqi(output, cache, manifest)
    profiles["moqi-inputmethod"], terms = prepare_moqi(output, cache, manifest, "moqi-inputmethod", True)
    cases_file = HERE / "cases.jsonl"
    cases = [json.loads(line) for line in cases_file.read_text(encoding="utf-8").splitlines() if line]
    shutil.copy2(cases_file, output / "cases.jsonl")
    configuration = evaluate(output, profiles, cases, learning_copy, settings)
    record = {"schema": 1, "baseline": baseline, "moqi": converted, "moqi_inputmethod": terms,
              "source_state":source_state(), "analysis_sha256":{p.name:digest(p) for p in HERE.glob("*.py")},
              "dictionaries": {name: {"path": str(p), "sha256": digest(p)} for name, p in profiles.items()},
              "cli_sha256": digest(ROOT / "target/debug/qingjian-cli"), "cases_sha256": digest(cases_file),
              "git_commit": subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip(),
              "settings_copy_sha256": digest(settings_copy) if settings_copy else None,
              "profile": {"model": "off", "cloud": "off", "legacy_lm": "off", "fuzzy":"off", "personal_phrases":"off",
                          "aux": "moqi/difference", "cases_independent": True,
                          "chinese_first":bool(settings.get("general",{}).get("chinese_first",False)),
                          "moqi_flykeys":bool(settings.get("general",{}).get("moqi_flykeys",True))}, **configuration}
    (output / "manifest.json").write_text(json.dumps(record, ensure_ascii=False, indent=2), encoding="utf-8")
    summarize(output)
    print(f"report: {output / 'REPORT.md'}", flush=True)

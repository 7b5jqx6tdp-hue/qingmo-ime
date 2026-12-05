"""python3 -m tools.qingmo.dictionary_eval --output <新目录>；只做离线对照。"""

import argparse
from pathlib import Path
from .runner import run


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--source-cache", type=Path, default=Path("data/evaluations/moqi-c7c6de7/sources"))
    parser.add_argument("--learning-copy", type=Path, help="可选，必须是事先复制到独立目录的个人学习文件")
    parser.add_argument("--settings-copy", type=Path, help="可选，仅提取与查询有关的非敏感选项")
    args = parser.parse_args()
    run(args.output.resolve(), args.source_cache.resolve(), args.learning_copy, args.settings_copy)


if __name__ == "__main__":
    main()

#!/usr/bin/env bash
# 优先使用项目内的 Rust 工具链，也支持开发者自己安装的 cargo。
set -euo pipefail
QINGMO_ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
if [[ -x "$QINGMO_ROOT/.tools/cargo/bin/cargo" ]]; then
  export CARGO_HOME="$QINGMO_ROOT/.tools/cargo"
  export RUSTUP_HOME="$QINGMO_ROOT/.tools/rustup"
  export PATH="$CARGO_HOME/bin:$PATH"
fi
cd "$QINGMO_ROOT"
exec cargo "$@"

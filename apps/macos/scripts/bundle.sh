#!/usr/bin/env bash
# 青墨打包入口；上游原脚本可从 v0.2.1 恢复。
set -euo pipefail
exec "$(cd "$(dirname "$0")/../../.." && pwd)/tools/qingmo/bundle-macos.sh" "$@"

#!/usr/bin/env bash
# 构建独立的 Qingmo.app；--install 安装供用户切换验证，不切换当前输入源。
set -euo pipefail
QINGMO_ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$QINGMO_ROOT"
if [[ -n "${1:-}" && "${1:-}" != "--install" ]]; then
  echo "用法：tools/qingmo/bundle-macos.sh [--install]" >&2
  exit 2
fi
if [[ -x .tools/cargo/bin/cargo ]]; then
  export CARGO_HOME="$QINGMO_ROOT/.tools/cargo" RUSTUP_HOME="$QINGMO_ROOT/.tools/rustup"
  export PATH="$CARGO_HOME/bin:$PATH"
fi
python3 tools/qingmo/build-data.py
QINGMO_REV="$(git rev-parse --short HEAD)"
if [[ -n "$(git status --porcelain)" ]]; then QINGMO_REV="${QINGMO_REV}+"; fi
export QINGJIAN_BUILD="qingmo-${QINGMO_REV} · $(date +%Y-%m-%d)"
cargo build --locked --release -p qingjian-macos
QINGMO_APP="$QINGMO_ROOT/target/Qingmo.app"
rm -rf "$QINGMO_APP"
mkdir -p "$QINGMO_APP/Contents/MacOS" "$QINGMO_APP/Contents/Resources"
cp target/release/qingjian-macos "$QINGMO_APP/Contents/MacOS/qingmo-macos"
cp apps/macos/Info.plist "$QINGMO_APP/Contents/Info.plist"
QINGMO_VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' apps/macos/Cargo.toml | head -1)"
/usr/libexec/PlistBuddy -c "Set :CFBundleShortVersionString $QINGMO_VERSION" \
  -c "Set :CFBundleVersion $(git rev-list --count HEAD)" "$QINGMO_APP/Contents/Info.plist"
QINGMO_RESOURCES="$QINGMO_APP/Contents/Resources"
cp data/generated/qingmo-dict.qj "$QINGMO_RESOURCES/"
cp -R data/generated/rime-ice "$QINGMO_RESOURCES/"
cp -R apps/macos/resources/*.lproj "$QINGMO_RESOURCES/"
mkdir -p "$QINGMO_RESOURCES/personalization/themes"
cp personalization/config.toml "$QINGMO_RESOURCES/personalization/"
cp -R personalization/themes/qingmo "$QINGMO_RESOURCES/personalization/themes/"
cp assets/lexicon/english.tsv "$QINGMO_RESOURCES/"
cp assets/emoji/*.tsv assets/levels/levels-*.tsv "$QINGMO_RESOURCES/"
cp -R assets/schemes "$QINGMO_RESOURCES/"
cp docs/user/input/qingmo-schemes.md "$QINGMO_RESOURCES/输入方案使用说明.md"
cp docs/user/input/moqi-hints.md "$QINGMO_RESOURCES/moqi-hints.md"
cp docs/user/input/moqi-flykeys.md "$QINGMO_RESOURCES/moqi-flykeys.md"
cp docs/user/input/moqi-short-codes.md "$QINGMO_RESOURCES/moqi-short-codes.md"
cp docs/user/input/local-model.md "$QINGMO_RESOURCES/local-model.md"
python3 tools/qingmo/export-manuals.py --output "$QINGMO_RESOURCES/manuals"
cp -R assets/flykeys "$QINGMO_RESOURCES/"
cp -R assets/shortcuts "$QINGMO_RESOURCES/"
cp docs/user/settings/qingmo-update.md "$QINGMO_RESOURCES/青墨设置与新功能说明.md"
mkdir -p "$QINGMO_RESOURCES/wubi"
cp assets/wubi/wubi86.tsv "$QINGMO_RESOURCES/wubi/"
for language in en ja zh es vi de; do
  if [[ "$language" == en || "$language" == ja || "$language" == zh ]]; then
    QINGMO_GLOSS_LICENSE=MIT
  else
    QINGMO_GLOSS_LICENSE=GPL-3.0-or-later
  fi
  cargo run --locked -q -p qingjian-dict-convert -- pack glossary \
    --language "$language" --input "assets/glossary/glossary-$language.tsv" \
    --name "青墨释义表（${language}，来自青简）" --license "$QINGMO_GLOSS_LICENSE" \
    --source https://github.com/qingjian-team/qingjian \
    --attribution '原青简释义数据；各来源许可见随包 THIRD_PARTY_NOTICES.md'
  cp "data/generated/glossary-$language.qj" "$QINGMO_RESOURCES/"
done
cp LICENSE "$QINGMO_RESOURCES/LICENSE"
cp assets/rime-ice/LICENSE "$QINGMO_RESOURCES/LICENSE-rime-ice"
cp THIRD_PARTY_NOTICES.md "$QINGMO_RESOURCES/"
cp assets/licenses/librime-LICENSE "$QINGMO_RESOURCES/LICENSE-librime"
cp assets/chord/moqi/LICENSE "$QINGMO_RESOURCES/LICENSE-moqi"
cp assets/chord/squirrel/LICENSE.txt "$QINGMO_RESOURCES/LICENSE-squirrel"
QINGMO_ICONSET="$QINGMO_ROOT/target/Qingmo.iconset"
mkdir -p "$QINGMO_ICONSET"
swift tools/qingmo/icon.swift "$QINGMO_ICONSET"
iconutil -c icns "$QINGMO_ICONSET" -o "$QINGMO_RESOURCES/Qingmo.icns"
# 菜单独立使用 22×16pt 矢量 PDF 模板，系统按外观着色；不复用应用底板。
cp "$QINGMO_ICONSET/qingmo-menu.pdf" "$QINGMO_RESOURCES/qingmo-menu.pdf"
xattr -cr "$QINGMO_APP"
codesign --force --deep --sign - "$QINGMO_APP"
codesign --verify --deep --strict "$QINGMO_APP"
echo "已构建 $QINGMO_APP"
if [[ "${1:-}" == "--install" ]]; then
  QINGMO_INSTALL_DIR="$HOME/Library/Input Methods"
  mkdir -p "$QINGMO_INSTALL_DIR" "$QINGMO_ROOT/.backups/apps"
  QINGMO_STAGING="$QINGMO_INSTALL_DIR/.Qingmo.app.new-$$"
  ditto --noextattr --norsrc "$QINGMO_APP" "$QINGMO_STAGING"
  if [[ -d "$QINGMO_INSTALL_DIR/Qingmo.app" ]]; then
    ditto --noextattr --norsrc "$QINGMO_INSTALL_DIR/Qingmo.app" "$QINGMO_ROOT/.backups/apps/Qingmo-$(date +%Y%m%d-%H%M%S).app"
    pkill -x qingmo-macos 2>/dev/null || true
    rm -rf "$QINGMO_INSTALL_DIR/Qingmo.app"
  fi
  mv "$QINGMO_STAGING" "$QINGMO_INSTALL_DIR/Qingmo.app"
  echo "已安装到 $QINGMO_INSTALL_DIR/Qingmo.app；请在系统设置中添加青墨后自行切换验证。"
fi

#!/usr/bin/env sh
# Builds burner-mcp and installs this repository as a local Cursor plugin (macOS / Linux).
set -eu

DEST="${1:-$HOME/.cursor/plugins/local/burner}"
SCRIPT_DIR=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)
ROOT=$(CDPATH='' cd -- "$SCRIPT_DIR/.." && pwd)
MANIFEST="$ROOT/Cargo.toml"

PLUGIN_DIRS=".cursor-plugin agents assets commands definitions evaluation rules skills"
PLUGIN_FILES="mcp.json LICENSE NOTICE TRADEMARKS.md README.md CHANGELOG.md"

cargo build --release --locked -p burner-mcp --manifest-path "$MANIFEST"
TARGET_DIR=$(cargo metadata --format-version 1 --no-deps --manifest-path "$MANIFEST" | sed -n 's/.*"target_directory":"\([^"]*\)".*/\1/p')
BIN_SRC="$TARGET_DIR/release/burner-mcp"

mkdir -p "$DEST/bin"
for dir in $PLUGIN_DIRS; do
  rm -rf "${DEST:?}/$dir"
  cp -R "$ROOT/$dir" "$DEST/$dir"
done
for file in $PLUGIN_FILES; do
  cp "$ROOT/$file" "$DEST/$file"
done

cp "$ROOT/bin/burner-mcp" "$DEST/bin/burner-mcp"
chmod +x "$DEST/bin/burner-mcp"

OS=$(uname -s)
ARCH=$(uname -m)
case "$OS-$ARCH" in
  Darwin-arm64) SLOT="darwin-arm64" ;;
  Darwin-x86_64) SLOT="darwin-x64" ;;
  Linux-aarch64|Linux-arm64) SLOT="linux-arm64" ;;
  Linux-x86_64) SLOT="linux-x64" ;;
  *) echo "unsupported platform: $OS-$ARCH" >&2; exit 1 ;;
esac

mkdir -p "$DEST/bin/$SLOT"
cp "$BIN_SRC" "$DEST/bin/$SLOT/burner-mcp"
chmod +x "$DEST/bin/$SLOT/burner-mcp"

"$DEST/bin/$SLOT/burner-mcp" --version
echo "Installed to $DEST. Reload the Cursor window to load the plugin."

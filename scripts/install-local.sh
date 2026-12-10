#!/usr/bin/env sh
# Builds burner-mcp and installs this repository as a local Cursor plugin (macOS / Linux).
set -eu

DEST="${1:-$HOME/.cursor/plugins/local/burner}"
SCRIPT_DIR=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)
ROOT=$(CDPATH='' cd -- "$SCRIPT_DIR/.." && pwd)
MANIFEST="$ROOT/Cargo.toml"

PLUGIN_DIRS=".cursor-plugin agents assets commands definitions evaluation hooks rules skills"
PLUGIN_FILES="mcp.json LICENSE NOTICE TRADEMARKS.md README.md CHANGELOG.md"

if ! command -v cargo >/dev/null 2>&1 && [ -d "$HOME/.cargo/bin" ]; then
  PATH="$HOME/.cargo/bin:$PATH"
  export PATH
fi

cargo build --release --locked -p burner-mcp --manifest-path "$MANIFEST"
META=$(cargo metadata --format-version 1 --no-deps --manifest-path "$MANIFEST")
TARGET_DIR=$(printf '%s\n' "$META" | sed -n 's/.*"target_directory":"\([^"]*\)".*/\1/p')
if [ -z "$TARGET_DIR" ]; then
  echo "failed to determine cargo target_directory" >&2
  exit 1
fi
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

OS=$(uname -s | tr '[:upper:]' '[:lower:]')
ARCH=$(uname -m)
case "$ARCH" in
  x86_64|amd64) ARCH="x64" ;;
  arm64|aarch64) ARCH="arm64" ;;
  *) echo "unsupported architecture: $ARCH" >&2; exit 1 ;;
esac
case "$OS" in
  darwin|linux) ;;
  *) echo "unsupported OS: $OS" >&2; exit 1 ;;
esac
SLOT="$OS-$ARCH"
if [ "$OS" = "linux" ] && ls /lib/ld-musl-* >/dev/null 2>&1; then
  SLOT="$SLOT-musl"
fi

mkdir -p "$DEST/bin/$SLOT"
cp "$BIN_SRC" "$DEST/bin/$SLOT/burner-mcp.tmp"
chmod +x "$DEST/bin/$SLOT/burner-mcp.tmp"
mv -f "$DEST/bin/$SLOT/burner-mcp.tmp" "$DEST/bin/$SLOT/burner-mcp"

"$DEST/bin/$SLOT/burner-mcp" --version
echo "Installed to $DEST. Reload the Cursor window to load the plugin."

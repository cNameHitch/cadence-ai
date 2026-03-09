#!/bin/bash
# Cadence AI — Install Script
#
# Builds and installs the cadence CLI and runner binaries,
# creates the ~/.cadence/ directory structure, and optionally
# symlinks the runner binary.
#
# Usage:
#   ./scripts/install.sh          # Build release + install
#   ./scripts/install.sh --debug  # Build debug + install

set -euo pipefail

CADENCE_HOME="${CADENCE_HOME:-$HOME/.cadence}"
BIN_DIR="$CADENCE_HOME/bin"
BUILD_MODE="release"
BUILD_FLAG="--release"

if [[ "${1:-}" == "--debug" ]]; then
    BUILD_MODE="debug"
    BUILD_FLAG=""
fi

echo "╔═══════════════════════════════════════╗"
echo "║       Cadence AI — Install            ║"
echo "╚═══════════════════════════════════════╝"
echo ""

# 1. Build binaries
echo "→ Building cadence-cli and cadence-runner ($BUILD_MODE)..."
cargo build $BUILD_FLAG -p cadence-cli -p cadence-runner

# 2. Locate built binaries
REPO_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
TARGET_DIR="$REPO_ROOT/target/$BUILD_MODE"

if [[ ! -f "$TARGET_DIR/cadence-cli" ]]; then
    echo "Error: cadence-cli binary not found at $TARGET_DIR/cadence-cli"
    exit 1
fi

if [[ ! -f "$TARGET_DIR/cadence-runner" ]]; then
    echo "Error: cadence-runner binary not found at $TARGET_DIR/cadence-runner"
    exit 1
fi

# 3. Create directory structure
echo "→ Creating $CADENCE_HOME directory structure..."
mkdir -p "$CADENCE_HOME"
mkdir -p "$CADENCE_HOME/bin"
mkdir -p "$CADENCE_HOME/global/skills"
mkdir -p "$CADENCE_HOME/global/prompts"
mkdir -p "$CADENCE_HOME/global/commands"
mkdir -p "$CADENCE_HOME/global/templates"
mkdir -p "$CADENCE_HOME/logs"

# 4. Copy/symlink binaries
echo "→ Installing binaries to $BIN_DIR..."
cp "$TARGET_DIR/cadence-cli" "$BIN_DIR/cadence"
cp "$TARGET_DIR/cadence-runner" "$BIN_DIR/cadence-runner"
chmod 755 "$BIN_DIR/cadence"
chmod 755 "$BIN_DIR/cadence-runner"

# 5. Set permissions
echo "→ Setting permissions..."
chmod 700 "$CADENCE_HOME"

# 6. Create default config if it doesn't exist
if [[ ! -f "$CADENCE_HOME/config.yaml" ]]; then
    echo "→ Creating default config.yaml..."
    cat > "$CADENCE_HOME/config.yaml" << 'YAML'
# Cadence AI global configuration
default_model: sonnet
default_mode: headless
terminal_app: Terminal
claude_binary: null
log_retention_days: 30
max_concurrent_jobs: 3
notification_method: native

launchd:
  plist_dir: ~/Library/LaunchAgents
  label_prefix: com.cadence
YAML
fi

# 7. Create projects registry if it doesn't exist
if [[ ! -f "$CADENCE_HOME/projects.yaml" ]]; then
    echo "→ Creating projects.yaml..."
    echo "projects: []" > "$CADENCE_HOME/projects.yaml"
fi

# 8. Try to detect Claude CLI
CLAUDE_PATH=""
if command -v claude &> /dev/null; then
    CLAUDE_PATH="$(which claude)"
    echo "→ Claude CLI found at: $CLAUDE_PATH"
else
    echo "⚠ Claude CLI not found in PATH."
    echo "  Install Claude Code or set claude_binary in $CADENCE_HOME/config.yaml"
fi

# 9. Offer to add to PATH
if ! echo "$PATH" | grep -q "$BIN_DIR"; then
    echo ""
    echo "→ Add to your shell profile:"
    echo "  export PATH=\"$BIN_DIR:\$PATH\""
fi

echo ""
echo "✓ Cadence AI installed successfully!"
echo ""
echo "  cadence binary:  $BIN_DIR/cadence"
echo "  runner binary:   $BIN_DIR/cadence-runner"
echo "  config:          $CADENCE_HOME/config.yaml"
echo ""
echo "  Get started:"
echo "    cadence project add /path/to/your/project"
echo "    cadence job create --interactive"
echo "    cadence launchd sync"

#!/bin/bash
# Cadence AI — Uninstall Script
#
# Removes all launchd agents, cleans up plists, and optionally
# removes the ~/.cadence/ directory.
#
# Usage:
#   ./scripts/uninstall.sh              # Remove agents + binaries (keep config)
#   ./scripts/uninstall.sh --full       # Remove everything including config

set -euo pipefail

CADENCE_HOME="${CADENCE_HOME:-$HOME/.cadence}"
PLIST_DIR="$HOME/Library/LaunchAgents"
LABEL_PREFIX="com.cadence"
FULL_REMOVE=false

if [[ "${1:-}" == "--full" ]]; then
    FULL_REMOVE=true
fi

echo "╔═══════════════════════════════════════╗"
echo "║       Cadence AI — Uninstall          ║"
echo "╚═══════════════════════════════════════╝"
echo ""

# 1. Unload all Cadence launchd agents
echo "→ Unloading launchd agents..."
AGENT_COUNT=0
if ls "$PLIST_DIR"/${LABEL_PREFIX}.*.plist 2>/dev/null 1>&2; then
    for plist in "$PLIST_DIR"/${LABEL_PREFIX}.*.plist; do
        label=$(basename "$plist" .plist)
        echo "  Unloading: $label"
        launchctl unload -w "$plist" 2>/dev/null || true
        AGENT_COUNT=$((AGENT_COUNT + 1))
    done
else
    echo "  No Cadence agents found"
fi

# 2. Remove plist files
echo "→ Removing plist files..."
if ls "$PLIST_DIR"/${LABEL_PREFIX}.*.plist 2>/dev/null 1>&2; then
    rm -f "$PLIST_DIR"/${LABEL_PREFIX}.*.plist
    echo "  Removed $AGENT_COUNT plist file(s)"
else
    echo "  No plist files to remove"
fi

# 3. Remove binaries
echo "→ Removing binaries..."
if [[ -d "$CADENCE_HOME/bin" ]]; then
    rm -f "$CADENCE_HOME/bin/cadence"
    rm -f "$CADENCE_HOME/bin/cadence-runner"
    echo "  Removed cadence and cadence-runner"
else
    echo "  No binaries found"
fi

# 4. Full removal (optional)
if [[ "$FULL_REMOVE" == true ]]; then
    echo ""
    echo "→ Full removal requested."
    echo "  This will delete ALL Cadence data including:"
    echo "    - Global config ($CADENCE_HOME/config.yaml)"
    echo "    - Project registry ($CADENCE_HOME/projects.yaml)"
    echo "    - Global skills, prompts, commands, and templates"
    echo "    - Daemon logs"
    echo ""
    echo "  NOTE: Per-project .cadence/ directories are NOT removed."
    echo "        Remove them manually from each project if desired."
    echo ""
    read -p "  Are you sure? (y/N) " -n 1 -r
    echo
    if [[ $REPLY =~ ^[Yy]$ ]]; then
        rm -rf "$CADENCE_HOME"
        echo "  ✓ Removed $CADENCE_HOME"
    else
        echo "  Skipped full removal"
    fi
else
    echo ""
    echo "  Config and data preserved at $CADENCE_HOME"
    echo "  Use --full to remove everything"
fi

echo ""
echo "✓ Cadence AI uninstalled."
echo ""
if [[ "$FULL_REMOVE" != true ]]; then
    echo "  To reinstall: ./scripts/install.sh"
fi

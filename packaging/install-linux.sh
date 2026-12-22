#!/bin/sh
# Builds the DiskSight terminal app (or, in a release download, uses the
# included binary) and installs it for the current user (no sudo):
#   ~/.local/bin/disksight, icon and menu entry.
# The DiskSight desktop app is the AppImage on the release page.
# Uninstall: sh packaging/install-linux.sh --uninstall
set -eu
cd "$(dirname "$0")/.."
BIN="$HOME/.local/bin"
APPS="$HOME/.local/share/applications"
ICON="$HOME/.local/share/icons/hicolor/scalable/apps/disksight.svg"

# Before 0.8 the app was called diskscope: remove that install so the
# menu has one entry (settings and history move over on first start).
OLD_ICON="$HOME/.local/share/icons/hicolor/scalable/apps/diskscope.svg"
rm -f "$BIN/diskscope" "$BIN/diskscope-gui" "$APPS/diskscope.desktop" "$APPS/diskscope-tui.desktop" "$OLD_ICON"

# 0.10 and earlier also installed DiskSight Classic, which 0.11 dropped.
# Its menu entry is removed only if it is still Classic's.
rm -f "$BIN/disksight-gui"
if [ -f "$APPS/disksight.desktop" ] && grep -q '^Exec=disksight-gui' "$APPS/disksight.desktop"; then
    rm -f "$APPS/disksight.desktop"
fi

if [ "${1:-}" = "--uninstall" ]; then
    rm -f "$BIN/disksight" "$APPS/disksight-tui.desktop" "$ICON"
else
    if [ -f Cargo.toml ]; then
        cargo build --release -p disksight
        FROM=target/release
    else
        FROM=.
    fi
    install -Dm755 "$FROM/disksight" "$BIN/disksight"
    install -Dm644 packaging/disksight.svg "$ICON"
    install -Dm644 packaging/disksight-tui.desktop "$APPS/disksight-tui.desktop"
fi
command -v update-desktop-database >/dev/null && update-desktop-database "$APPS" || true
command -v kbuildsycoca6 >/dev/null && kbuildsycoca6 >/dev/null 2>&1 || true
echo "done"

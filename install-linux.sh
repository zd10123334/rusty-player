#!/usr/bin/env bash
set -euo pipefail

# Rusty Player — Linux User-Scope Installer (no root required)
# Installs binaries into ~/.local/bin, icon into ~/.local/share/icons,
# and registers Rusty Player in your Linux desktop menu & "Open With" media associations.

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
BIN_DIR="${HOME}/.local/bin"
APP_DIR="${HOME}/.local/share/applications"
ICON_DIR="${HOME}/.local/share/icons/hicolor/512x512/apps"

echo "Installing Rusty Player for Linux..."
mkdir -p "${BIN_DIR}" "${APP_DIR}" "${ICON_DIR}"

install -m 755 "${SCRIPT_DIR}/rusty-player" "${BIN_DIR}/rusty-player"
if [[ -f "${SCRIPT_DIR}/rusty-media" ]]; then
  install -m 755 "${SCRIPT_DIR}/rusty-media" "${BIN_DIR}/rusty-media"
fi
if [[ -f "${SCRIPT_DIR}/rusty-player.png" ]]; then
  install -m 644 "${SCRIPT_DIR}/rusty-player.png" "${ICON_DIR}/rusty-player.png"
fi

cat > "${APP_DIR}/rusty-player.desktop" <<EOF
[Desktop Entry]
Name=Rusty Player
GenericName=Media Player
Comment=Fast, lightweight Rust media player with floating controls, 300% audio booster & PiP
Exec=${BIN_DIR}/rusty-player %F
Icon=rusty-player
Terminal=false
Type=Application
Categories=AudioVideo;Player;Video;Audio;
MimeType=video/mp4;video/x-matroska;video/webm;video/x-msvideo;video/quicktime;video/x-ms-wmv;video/x-flv;video/mp2t;video/mpeg;image/gif;audio/mpeg;audio/flac;audio/wav;audio/ogg;audio/opus;audio/aac;audio/mp4;audio/x-aiff;
StartupNotify=true
EOF

if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database "${APP_DIR}" || true
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
  gtk-update-icon-cache -f -t "${HOME}/.local/share/icons/hicolor" >/dev/null 2>&1 || true
fi

echo ""
echo "✔ Rusty Player installed successfully!"
echo "  • Binaries : ${BIN_DIR}/rusty-player, ${BIN_DIR}/rusty-media"
echo "  • Launcher : ${APP_DIR}/rusty-player.desktop"
echo ""
echo "Make sure ~/.local/bin is in your PATH, or launch 'Rusty Player' from your application menu."
echo "Optional: install ffmpeg (e.g. 'sudo apt install ffmpeg') for universal MP4/MKV/WebM video decoding."

#!/usr/bin/env bash
# Pano'yu kaldırır. Pano geçmişine dokunmaz.
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")"

veri="${XDG_DATA_HOME:-$HOME/.local/share}"
program="$HOME/.local/bin/pano"

if [ -x "$program" ] && pgrep -u "$UID" -x pano >/dev/null; then
    timeout 10 "$program" --kapat || true
fi
python3 betik/kisayol.py kaldir
rm -f "${XDG_CONFIG_HOME:-$HOME/.config}/autostart/pano.desktop" "$program" \
    "$veri/applications/io.pano.Pano.desktop" \
    "$veri/icons/hicolor/scalable/apps/io.pano.Pano.svg"

echo "Kaldırıldı. Geçmişin duruyor: $veri/pano"

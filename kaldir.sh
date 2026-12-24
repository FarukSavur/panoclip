#!/usr/bin/env bash
# Pano'yu kaldırır. Pano geçmişine dokunmaz.
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")"

program="$HOME/.local/bin/pano"

if [ -x "$program" ] && pgrep -u "$UID" -x pano >/dev/null; then
    timeout 10 "$program" --kapat || true
fi
python3 betik/kisayol.py kaldir
rm -f "${XDG_CONFIG_HOME:-$HOME/.config}/autostart/pano.desktop" "$program"

echo "Kaldırıldı. Geçmişin duruyor: ${XDG_DATA_HOME:-$HOME/.local/share}/pano"

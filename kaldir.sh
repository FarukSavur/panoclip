#!/usr/bin/env bash
# Pano'yu kaldırır. Pano geçmişine dokunmaz.
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")"

# İletileri sistem dilinde yazar: ileti "Türkçe" "English"
ileti() {
    case "${LANGUAGE:-${LC_ALL:-${LC_MESSAGES:-${LANG:-}}}}" in
    tr | tr_* | tr:*) echo "$1" ;;
    *) echo "$2" ;;
    esac
}

veri="${XDG_DATA_HOME:-$HOME/.local/share}"
program="$HOME/.local/bin/pano"

if [ -x "$program" ] && pgrep -u "$UID" -x pano >/dev/null; then
    timeout 10 "$program" --kapat || true
fi
python3 betik/kisayol.py kaldir 2>/dev/null || true
rm -f "${XDG_CONFIG_HOME:-$HOME/.config}/autostart/pano.desktop" "$program" \
    "$veri/applications/io.pano.Pano.desktop" \
    "$veri/icons/hicolor/scalable/apps/io.pano.Pano.svg"

ileti "Kaldırıldı. Geçmişin duruyor: $veri/pano" \
    "Removed. Your history is kept in $veri/pano"

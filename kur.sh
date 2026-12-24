#!/usr/bin/env bash
# Pano'yu derler ve yalnızca bu kullanıcı için kurar. Yeniden çalıştırmak güvenlidir.
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")"

program="$HOME/.local/bin/pano"
otomatik="${XDG_CONFIG_HOME:-$HOME/.config}/autostart/pano.desktop"

echo "Derleniyor…"
cargo build --release --locked

# Çalışan eski sürüm varsa kapanır.
if pgrep -u "$UID" -x pano >/dev/null; then
    timeout 10 target/release/pano --kapat || true
fi

install -D -m 755 target/release/pano "$program"

mkdir -p "$(dirname "$otomatik")"
cat >"$otomatik" <<MASAUSTU
[Desktop Entry]
Type=Application
Name=Pano
Comment=Pano geçmişi
Exec="$program" --arka-plan
Icon=edit-paste
NoDisplay=true
X-GNOME-Autostart-enabled=true
MASAUSTU

python3 betik/kisayol.py ekle "$program"

setsid "$program" --arka-plan >/dev/null 2>&1 </dev/null &

echo "Kuruldu. Super+V ile aç."

#!/usr/bin/env bash
# Pano'yu derler ve yalnızca bu kullanıcı için kurar. Yeniden çalıştırmak güvenlidir.
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")"

program="$HOME/.local/bin/pano"
veri="${XDG_DATA_HOME:-$HOME/.local/share}"
otomatik="${XDG_CONFIG_HOME:-$HOME/.config}/autostart/pano.desktop"

echo "Derleniyor…"
cargo build --release --locked

# Çalışan eski sürüm varsa kapanır.
if pgrep -u "$UID" -x pano >/dev/null; then
    timeout 10 target/release/pano --kapat || true
fi

install -D -m 755 target/release/pano "$program"
install -D -m 644 simge/io.pano.Pano.svg "$veri/icons/hicolor/scalable/apps/io.pano.Pano.svg"
# Masaüstü, klasörün tarihi değişince ikonları yeniden okur.
touch "$veri/icons/hicolor"

mkdir -p "$veri/applications"
cat >"$veri/applications/io.pano.Pano.desktop" <<MASAUSTU
[Desktop Entry]
Type=Application
Name=Pano
Comment=Kopyaladıklarını bul ve yeniden kopyala
Exec="$program"
Icon=io.pano.Pano
Categories=Utility;GTK;
Keywords=pano;kopyala;yapıştır;clipboard;
StartupWMClass=pano
MASAUSTU

mkdir -p "$(dirname "$otomatik")"
cat >"$otomatik" <<MASAUSTU
[Desktop Entry]
Type=Application
Name=Pano
Comment=Pano geçmişi
Exec="$program" --arka-plan
Icon=io.pano.Pano
NoDisplay=true
X-GNOME-Autostart-enabled=true
MASAUSTU

python3 betik/kisayol.py ekle "$program"

setsid "$program" --arka-plan >/dev/null 2>&1 </dev/null &

echo "Kuruldu. Super+V ile aç."

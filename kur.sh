#!/usr/bin/env bash
# Pano'yu yalnızca bu kullanıcı için kurar. Yeniden çalıştırmak güvenlidir.
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")"

# İletileri sistem dilinde yazar: ileti "Türkçe" "English"
ileti() {
    case "${LANGUAGE:-${LC_ALL:-${LC_MESSAGES:-${LANG:-}}}}" in
    tr | tr_* | tr:*) echo "$1" ;;
    *) echo "$2" ;;
    esac
}

program="$HOME/.local/bin/pano"
veri="${XDG_DATA_HOME:-$HOME/.local/share}"
otomatik="${XDG_CONFIG_HOME:-$HOME/.config}/autostart/pano.desktop"

surum="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)"
# Hazır paketten kurulurken derleme yapılmaz.
if [ -x hazir/pano ]; then
    kaynak=hazir/pano
else
    ileti "Derleniyor…" "Building…"
    cargo build --release --locked
    kaynak=target/release/pano
fi

# Çalışan eski sürüm varsa kapanır.
if pgrep -u "$UID" -x pano >/dev/null; then
    timeout 10 "$kaynak" --kapat || true
fi

install -D -m 755 "$kaynak" "$program"
install -D -m 644 simge/io.pano.Pano.svg "$veri/icons/hicolor/scalable/apps/io.pano.Pano.svg"
# Masaüstü, klasörün tarihi değişince ikonları yeniden okur.
touch "$veri/icons/hicolor"

mkdir -p "$veri/applications"
cat >"$veri/applications/io.pano.Pano.desktop" <<MASAUSTU
[Desktop Entry]
Type=Application
Name=Pano
Comment=Find what you copied and copy it again
Comment[tr]=Kopyaladıklarını bul ve yeniden kopyala
Exec="$program"
Icon=io.pano.Pano
Categories=Utility;GTK;
Keywords=clipboard;copy;paste;history;
Keywords[tr]=pano;kopyala;yapıştır;geçmiş;
StartupWMClass=pano
X-Farika-Version=$surum
MASAUSTU

mkdir -p "$(dirname "$otomatik")"
cat >"$otomatik" <<MASAUSTU
[Desktop Entry]
Type=Application
Name=Pano
Comment=Clipboard history
Comment[tr]=Pano geçmişi
Exec="$program" --arka-plan
Icon=io.pano.Pano
NoDisplay=true
X-GNOME-Autostart-enabled=true
MASAUSTU

# GNOME ayarları olmayan masaüstünde kısayol eklenemez, uygulama yine de kurulur.
kisayol=1
python3 betik/kisayol.py ekle "$program" 2>/dev/null || kisayol=

setsid "$program" --arka-plan >/dev/null 2>&1 </dev/null &

if [ -n "$kisayol" ]; then
    ileti "Kuruldu. Super+V ile aç." "Installed. Press Super+V to open it."
else
    ileti "Kuruldu. Uygulama menüsünden aç; kısayolu masaüstü ayarlarından ekleyebilirsin." \
        "Installed. Open it from the app menu; you can add a shortcut in your desktop settings."
fi

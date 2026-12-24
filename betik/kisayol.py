#!/usr/bin/env python3
"""Pano'nun Super+V kısayolunu GNOME ayarlarına ekler veya kaldırır."""

import ast
import shlex
import subprocess
import sys

TUS = "<Super>v"
YOL = "/org/gnome/settings-daemon/plugins/media-keys/custom-keybindings/pano/"
MEDYA = "org.gnome.settings-daemon.plugins.media-keys"
OZEL = f"{MEDYA}.custom-keybinding:{YOL}"
KABUK = "org.gnome.shell.keybindings"
BILDIRIM = "toggle-message-tray"


def listeyi_coz(metin):
    return ast.literal_eval(metin.strip().removeprefix("@as "))


def yol_ekle(yollar):
    return yollar if YOL in yollar else [*yollar, YOL]


def yol_cikar(yollar):
    return [y for y in yollar if y != YOL]


def tus_cikar(tuslar):
    return [t for t in tuslar if t.lower() != TUS.lower()]


def tus_ekle(tuslar):
    return [TUS, *tus_cikar(tuslar)]


def gvariant_metni(metin):
    kacisli = metin.replace("\\", "\\\\").replace("'", "\\'")
    return f"'{kacisli}'"


def gsettings(*argumanlar):
    sonuc = subprocess.run(
        ["gsettings", *argumanlar], check=True, capture_output=True, text=True
    )
    return sonuc.stdout


def liste_degistir(sema, anahtar, islev):
    eski = listeyi_coz(gsettings("get", sema, anahtar))
    yeni = islev(eski)
    if yeni != eski:
        degerler = ", ".join(gvariant_metni(d) for d in yeni)
        gsettings("set", sema, anahtar, f"[{degerler}]")


def ekle(program):
    # Bildirim paneli tuşu bırakmadan özel kısayol onu alamaz.
    liste_degistir(KABUK, BILDIRIM, tus_cikar)
    gsettings("set", OZEL, "name", gvariant_metni("Pano"))
    gsettings("set", OZEL, "command", gvariant_metni(shlex.quote(program)))
    gsettings("set", OZEL, "binding", gvariant_metni(TUS))
    liste_degistir(MEDYA, "custom-keybindings", yol_ekle)


def kaldir():
    liste_degistir(MEDYA, "custom-keybindings", yol_cikar)
    gsettings("reset-recursively", OZEL)
    liste_degistir(KABUK, BILDIRIM, tus_ekle)


def main():
    match sys.argv[1:]:
        case ["ekle", program]:
            ekle(program)
        case ["kaldir"]:
            kaldir()
        case _:
            sys.exit("Kullanım: kisayol.py ekle <pano yolu> | kaldir")


if __name__ == "__main__":
    main()

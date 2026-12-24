import unittest

from kisayol import (
    gvariant_metni,
    listeyi_coz,
    tus_cikar,
    tus_ekle,
    yol_cikar,
    yol_ekle,
)

KOK = "/org/gnome/settings-daemon/plugins/media-keys/custom-keybindings/"
PANO = KOK + "pano/"
BASKA = KOK + "custom0/"


class KisayolTesti(unittest.TestCase):
    def test_liste(self):
        self.assertEqual(listeyi_coz("@as []"), [])
        self.assertEqual(
            listeyi_coz("['<Super>v', '<Super>m']"), ["<Super>v", "<Super>m"]
        )

    def test_yollar(self):
        self.assertEqual(yol_ekle([BASKA]), [BASKA, PANO])
        self.assertEqual(yol_ekle([BASKA, PANO]), [BASKA, PANO])
        self.assertEqual(yol_cikar([BASKA, PANO]), [BASKA])

    def test_tuslar(self):
        self.assertEqual(tus_cikar(["<Super>v", "<Super>m"]), ["<Super>m"])
        self.assertEqual(tus_cikar(["<Super>V"]), [])
        self.assertEqual(tus_ekle(["<Super>m"]), ["<Super>v", "<Super>m"])
        self.assertEqual(tus_ekle(["<Super>v"]), ["<Super>v"])

    def test_gvariant_metni(self):
        self.assertEqual(gvariant_metni("/a/pano"), "'/a/pano'")
        # Boşluklu yol kabuk tırnağı alır, tırnaklar GVariant için kaçırılır.
        self.assertEqual(gvariant_metni("'/a b/pano'"), "'\\'/a b/pano\\''")


if __name__ == "__main__":
    unittest.main()

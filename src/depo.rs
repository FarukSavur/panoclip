//! Pano geçmişinin kalıcı deposu: SQLite ve görüntü dosyaları.

use crate::dil::metinler;
use crate::icerik::{self, AZAMI_GORUNTU, Tur};
use rusqlite::{Connection, OptionalExtension, Row, params};
use std::fmt;
use std::fs::{self, OpenOptions, Permissions};
use std::io::{self, Write};
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};

pub const GECMIS_SINIRI: usize = 200;

#[derive(Debug, Clone)]
pub struct Oge {
    pub id: i64,
    pub tur: Tur,
    pub onizleme: String,
    pub goruntu: Option<PathBuf>,
    pub kucuk: Option<PathBuf>,
    /// Son kopyalanma anı, epoch milisaniye.
    pub zaman: i64,
    pub sabit: bool,
}

#[derive(Debug)]
pub enum DepoHatasi {
    Sqlite(rusqlite::Error),
    Dosya(io::Error),
}

impl fmt::Display for DepoHatasi {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DepoHatasi::Sqlite(h) => write!(f, "{}: {h}", metinler().veritabani_hatasi),
            DepoHatasi::Dosya(h) => write!(f, "{}: {h}", metinler().dosya_hatasi),
        }
    }
}

impl std::error::Error for DepoHatasi {}

impl From<rusqlite::Error> for DepoHatasi {
    fn from(h: rusqlite::Error) -> Self {
        DepoHatasi::Sqlite(h)
    }
}

impl From<io::Error> for DepoHatasi {
    fn from(h: io::Error) -> Self {
        DepoHatasi::Dosya(h)
    }
}

pub struct Depo {
    baglanti: Connection,
    goruntuler: PathBuf,
}

impl Depo {
    pub fn ac(klasor: &Path) -> Result<Depo, DepoHatasi> {
        let goruntuler = klasor.join("goruntuler");
        fs::create_dir_all(&goruntuler)?;
        for k in [klasor, &goruntuler] {
            fs::set_permissions(k, Permissions::from_mode(0o700))?;
        }
        // Dosya SQLite'tan önce açılır ki en baştan yalnızca kullanıcıya açık olsun.
        let db = klasor.join("pano.db");
        OpenOptions::new()
            .create(true)
            .append(true)
            .mode(0o600)
            .open(&db)?;
        fs::set_permissions(&db, Permissions::from_mode(0o600))?;

        let baglanti = Connection::open(&db)?;
        // secure_delete: silinen içerik (ör. şifre) dosyada kalmaz.
        baglanti.execute_batch(
            "PRAGMA secure_delete = ON;
             CREATE TABLE IF NOT EXISTS oge (
                 id       INTEGER PRIMARY KEY AUTOINCREMENT,
                 tur      INTEGER NOT NULL,
                 ozet     TEXT NOT NULL,
                 metin    TEXT,
                 onizleme TEXT NOT NULL,
                 aranan   TEXT,
                 zaman    INTEGER NOT NULL,
                 sabit    INTEGER NOT NULL DEFAULT 0,
                 UNIQUE (tur, ozet)
             );
             CREATE TABLE IF NOT EXISTS ayar (
                 ad    TEXT PRIMARY KEY,
                 deger INTEGER NOT NULL
             );",
        )?;
        Ok(Depo {
            baglanti,
            goruntuler,
        })
    }

    /// Metni kaydeder. Kaydedilmeyecek içerikte `None`, yinelenende var olan id döner.
    pub fn metin_ekle(&self, metin: &str, zaman: i64) -> Result<Option<i64>, DepoHatasi> {
        let Some(tur) = icerik::metin_turu(metin) else {
            return Ok(None);
        };
        self.satir_ekle(tur, &icerik::ozet(metin.as_bytes()), Some(metin), zaman)
            .map(Some)
    }

    pub fn goruntu_ekle(
        &self,
        png: &[u8],
        kucuk_png: &[u8],
        zaman: i64,
    ) -> Result<Option<i64>, DepoHatasi> {
        if png.is_empty() || png.len() > AZAMI_GORUNTU {
            return Ok(None);
        }
        let ozet = icerik::ozet(png);
        dosya_yaz(&self.goruntu_yolu(&ozet), png)?;
        dosya_yaz(&self.kucuk_yolu(&ozet), kucuk_png)?;
        self.satir_ekle(Tur::Goruntu, &ozet, None, zaman).map(Some)
    }

    /// Önce sabitlenenler, sonra geçmiş; her biri yeniden eskiye.
    pub fn listele(&self, suzgec: Option<Tur>, arama: &str) -> Result<Vec<Oge>, DepoHatasi> {
        let mut sorgu = self.baglanti.prepare_cached(
            "SELECT id, tur, onizleme, ozet, zaman, sabit FROM oge
             WHERE (?1 IS NULL OR tur = ?1)
               AND (?2 = '' OR instr(aranan, ?2) > 0)
             ORDER BY sabit DESC, zaman DESC, id DESC",
        )?;
        let aranan = icerik::arama_bicimi(arama);
        let satirlar =
            sorgu.query_map(params![suzgec.map(tur_kodu), aranan], |s| self.oge_oku(s))?;
        Ok(satirlar.collect::<Result<_, _>>()?)
    }

    pub fn tam_metin(&self, id: i64) -> Result<Option<String>, DepoHatasi> {
        let metin = self
            .baglanti
            .query_row("SELECT metin FROM oge WHERE id = ?1", [id], |s| s.get(0))
            .optional()?;
        Ok(metin.flatten())
    }

    pub fn basa_al(&self, id: i64, zaman: i64) -> Result<(), DepoHatasi> {
        self.baglanti.execute(
            "UPDATE oge SET zaman = max(zaman, ?2) WHERE id = ?1",
            [id, zaman],
        )?;
        Ok(())
    }

    pub fn sabitle(&self, id: i64, sabit: bool) -> Result<(), DepoHatasi> {
        self.baglanti.execute(
            "UPDATE oge SET sabit = ?2 WHERE id = ?1",
            params![id, sabit],
        )?;
        self.siniri_uygula()
    }

    pub fn sil(&self, id: i64) -> Result<(), DepoHatasi> {
        let silinen: Option<(i64, String)> = self
            .baglanti
            .query_row(
                "DELETE FROM oge WHERE id = ?1 RETURNING tur, ozet",
                [id],
                |s| Ok((s.get(0)?, s.get(1)?)),
            )
            .optional()?;
        if let Some((tur, ozet)) = silinen
            && tur == tur_kodu(Tur::Goruntu)
        {
            dosya_sil(&self.goruntu_yolu(&ozet))?;
            dosya_sil(&self.kucuk_yolu(&ozet))?;
        }
        Ok(())
    }

    pub fn duraklatildi(&self) -> Result<bool, DepoHatasi> {
        Ok(self
            .baglanti
            .query_row(
                "SELECT deger FROM ayar WHERE ad = 'duraklatildi'",
                [],
                |s| s.get(0),
            )
            .optional()?
            .unwrap_or(false))
    }

    pub fn duraklat(&self, deger: bool) -> Result<(), DepoHatasi> {
        self.baglanti.execute(
            "INSERT INTO ayar (ad, deger) VALUES ('duraklatildi', ?1)
             ON CONFLICT (ad) DO UPDATE SET deger = excluded.deger",
            [deger],
        )?;
        Ok(())
    }

    fn satir_ekle(
        &self,
        tur: Tur,
        ozet: &str,
        metin: Option<&str>,
        zaman: i64,
    ) -> Result<i64, DepoHatasi> {
        let id = self.baglanti.query_row(
            "INSERT INTO oge (tur, ozet, metin, onizleme, aranan, zaman)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT (tur, ozet) DO UPDATE SET zaman = max(zaman, excluded.zaman)
             RETURNING id",
            params![
                tur_kodu(tur),
                ozet,
                metin,
                metin.map(icerik::onizleme).unwrap_or_default(),
                metin.map(icerik::arama_bicimi),
                zaman
            ],
            |s| s.get(0),
        )?;
        self.siniri_uygula()?;
        Ok(id)
    }

    fn siniri_uygula(&self) -> Result<(), DepoHatasi> {
        let fazlalar: Vec<i64> = self
            .baglanti
            .prepare_cached(
                "SELECT id FROM oge WHERE sabit = 0
                 ORDER BY zaman DESC, id DESC LIMIT -1 OFFSET ?1",
            )?
            .query_map([GECMIS_SINIRI as i64], |s| s.get(0))?
            .collect::<Result<_, _>>()?;
        fazlalar.into_iter().try_for_each(|id| self.sil(id))
    }

    fn oge_oku(&self, s: &Row) -> rusqlite::Result<Oge> {
        let tur = match s.get::<_, i64>(1)? {
            0 => Tur::Metin,
            1 => Tur::Baglanti,
            _ => Tur::Goruntu,
        };
        let ozet: String = s.get(3)?;
        let goruntu_mu = tur == Tur::Goruntu;
        Ok(Oge {
            id: s.get(0)?,
            tur,
            onizleme: s.get(2)?,
            goruntu: goruntu_mu.then(|| self.goruntu_yolu(&ozet)),
            kucuk: goruntu_mu.then(|| self.kucuk_yolu(&ozet)),
            zaman: s.get(4)?,
            sabit: s.get(5)?,
        })
    }

    fn goruntu_yolu(&self, ozet: &str) -> PathBuf {
        self.goruntuler.join(format!("{ozet}.png"))
    }

    fn kucuk_yolu(&self, ozet: &str) -> PathBuf {
        self.goruntuler.join(format!("{ozet}.kucuk.png"))
    }
}

/// Veritabanındaki tür kodu. Değerler diskte durduğu için değiştirilmez.
fn tur_kodu(tur: Tur) -> i64 {
    match tur {
        Tur::Metin => 0,
        Tur::Baglanti => 1,
        Tur::Goruntu => 2,
    }
}

/// Dosyayı bütün olarak yazar: yarım kalan yazma, asıl adla görünmez.
fn dosya_yaz(yol: &Path, veri: &[u8]) -> io::Result<()> {
    if yol.exists() {
        return Ok(());
    }
    let gecici = yol.with_extension("yarim");
    let mut dosya = OpenOptions::new()
        .create(true)
        .truncate(true)
        .write(true)
        .mode(0o600)
        .open(&gecici)?;
    dosya.write_all(veri)?;
    fs::rename(&gecici, yol)
}

fn dosya_sil(yol: &Path) -> io::Result<()> {
    match fs::remove_file(yol) {
        Err(h) if h.kind() != io::ErrorKind::NotFound => Err(h),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod testler {
    use super::*;
    use std::os::unix::fs::PermissionsExt;
    use tempfile::{TempDir, tempdir};

    fn yeni() -> (TempDir, Depo) {
        let k = tempdir().unwrap();
        let d = Depo::ac(k.path()).unwrap();
        (k, d)
    }
    fn liste(d: &Depo) -> Vec<String> {
        d.listele(None, "")
            .unwrap()
            .into_iter()
            .map(|o| o.onizleme)
            .collect()
    }

    #[test]
    fn yineleme_basa_gecer() {
        let (_k, d) = yeni();
        let ilk = d.metin_ekle("a", 1).unwrap();
        d.metin_ekle("b", 2).unwrap();
        assert_eq!(d.metin_ekle("a", 3).unwrap(), ilk);
        assert!(ilk.is_some());
        assert_eq!(liste(&d), ["a", "b"]);
    }

    #[test]
    fn gec_gelen_eski_kopya_sirayi_bozmaz() {
        let (_k, d) = yeni();
        d.metin_ekle("yeni", 10).unwrap();
        d.metin_ekle("eski", 5).unwrap();
        assert_eq!(liste(&d), ["yeni", "eski"]);
        d.metin_ekle("yeni", 7).unwrap();
        assert_eq!(d.listele(None, "").unwrap()[0].zaman, 10);
    }

    /// Tek işlemde ekler: her eklemede diske eşitleme testi yavaşlatır.
    fn metinler_ekle(d: &Depo, sayilar: std::ops::RangeInclusive<i64>) {
        let islem = d.baglanti.unchecked_transaction().unwrap();
        for i in sayilar {
            d.metin_ekle(&i.to_string(), i).unwrap();
        }
        islem.commit().unwrap();
    }

    fn dolu() -> (TempDir, Depo, i64) {
        let (k, d) = yeni();
        let sabit = d.metin_ekle("0", 0).unwrap().unwrap();
        d.sabitle(sabit, true).unwrap();
        metinler_ekle(&d, 1..=201);
        (k, d, sabit)
    }

    #[test]
    fn sinir_200_sabitler_korunur() {
        let (_k, d, _) = dolu();
        let l = liste(&d);
        assert_eq!(l.len(), 201);
        assert_eq!(l[0], "0");
        assert_eq!(l[1], "201");
        assert!(!l.contains(&"1".to_string()));
        assert!(l.contains(&"2".to_string()));
    }

    #[test]
    fn sabit_kaldirilinca_sinir_uygulanir() {
        let (_k, d, sabit) = dolu();
        d.sabitle(sabit, false).unwrap();
        let l = liste(&d);
        assert_eq!(l.len(), 200);
        assert!(!l.contains(&"0".to_string()));
    }

    #[test]
    fn goruntu_dosyalari_silinir() {
        let (_k, d) = yeni();
        let id = d.goruntu_ekle(b"buyuk", b"kucuk", 1).unwrap().unwrap();
        let bir = d.listele(None, "").unwrap().remove(0);
        let (g, k) = (bir.goruntu.unwrap(), bir.kucuk.unwrap());
        assert_eq!(std::fs::read(&g).unwrap(), b"buyuk");
        assert_eq!(std::fs::read(&k).unwrap(), b"kucuk");
        d.sil(id).unwrap();
        assert!(!g.exists() && !k.exists());
        assert!(liste(&d).is_empty());

        d.goruntu_ekle(b"buyuk", b"kucuk", 1).unwrap();
        assert!(g.exists());
        metinler_ekle(&d, 2..=201);
        assert!(!g.exists() && !k.exists());
    }

    #[test]
    fn kayip_dosyali_goruntu_silinebilir() {
        let (_k, d) = yeni();
        let id = d.goruntu_ekle(b"x", b"y", 1).unwrap().unwrap();
        std::fs::remove_file(d.listele(None, "").unwrap()[0].goruntu.as_ref().unwrap()).unwrap();
        d.sil(id).unwrap();
        assert!(liste(&d).is_empty());
    }

    #[test]
    fn buyuk_goruntu_atlanir() {
        let (_k, d) = yeni();
        assert_eq!(
            d.goruntu_ekle(&vec![0; AZAMI_GORUNTU + 1], b"k", 1)
                .unwrap(),
            None
        );
        assert!(
            d.goruntu_ekle(&vec![0; AZAMI_GORUNTU], b"k", 1)
                .unwrap()
                .is_some()
        );
    }

    #[test]
    fn bos_metin_atlanir() {
        let (_k, d) = yeni();
        assert_eq!(d.metin_ekle(" \n", 1).unwrap(), None);
        assert!(liste(&d).is_empty());
    }

    #[test]
    fn arama_duz_karakter() {
        let (_k, d) = yeni();
        for (i, m) in ["%50", "a_b", "it's", "abc"].iter().enumerate() {
            d.metin_ekle(m, i as i64).unwrap();
        }
        for (aranan, beklenen) in [("%", "%50"), ("_", "a_b"), ("'", "it's"), ("ABC", "abc")] {
            let bulunan = d.listele(None, aranan).unwrap();
            assert_eq!(bulunan.len(), 1, "{aranan}");
            assert_eq!(bulunan[0].onizleme, beklenen);
        }
    }

    #[test]
    fn arama_goruntuyu_gizler() {
        let (_k, d) = yeni();
        d.goruntu_ekle(b"x", b"y", 1).unwrap();
        d.metin_ekle("abc", 2).unwrap();
        assert_eq!(d.listele(None, "").unwrap().len(), 2);
        assert_eq!(d.listele(None, "a").unwrap().len(), 1);
    }

    #[test]
    fn suzgec_calisir() {
        let (_k, d) = yeni();
        d.metin_ekle("abc", 1).unwrap();
        d.metin_ekle("https://a.com", 2).unwrap();
        d.goruntu_ekle(b"x", b"y", 3).unwrap();
        for t in [Tur::Metin, Tur::Baglanti, Tur::Goruntu] {
            let l = d.listele(Some(t), "").unwrap();
            assert_eq!(l.len(), 1);
            assert_eq!(l[0].tur, t);
        }
    }

    #[test]
    fn tam_metin_degismez() {
        let (_k, d) = yeni();
        let id = d.metin_ekle("  bir\n iki ", 1).unwrap().unwrap();
        assert_eq!(d.tam_metin(id).unwrap().as_deref(), Some("  bir\n iki "));
        assert_eq!(d.tam_metin(id + 1).unwrap(), None);
    }

    #[test]
    fn basa_alma() {
        let (_k, d) = yeni();
        let a = d.metin_ekle("a", 1).unwrap().unwrap();
        d.metin_ekle("b", 2).unwrap();
        d.basa_al(a, 3).unwrap();
        assert_eq!(liste(&d), ["a", "b"]);
    }

    #[test]
    fn kalicilik() {
        let (k, d) = yeni();
        assert!(!d.duraklatildi().unwrap());
        let a = d.metin_ekle("a", 1).unwrap().unwrap();
        d.metin_ekle("b", 2).unwrap();
        d.sabitle(a, true).unwrap();
        d.duraklat(true).unwrap();
        drop(d);
        let d = Depo::ac(k.path()).unwrap();
        assert_eq!(liste(&d), ["a", "b"]);
        assert!(d.listele(None, "").unwrap()[0].sabit);
        assert!(d.duraklatildi().unwrap());
        d.duraklat(false).unwrap();
        assert!(!d.duraklatildi().unwrap());
    }

    #[test]
    fn izinler() {
        let ust = tempdir().unwrap();
        let kok = ust.path().join("pano");
        let d = Depo::ac(&kok).unwrap();
        d.goruntu_ekle(b"x", b"y", 1).unwrap();
        let o = d.listele(None, "").unwrap().remove(0);
        let izin = |y: &Path| std::fs::metadata(y).unwrap().permissions().mode() & 0o777;
        assert_eq!(izin(&kok), 0o700);
        assert_eq!(izin(&kok.join("goruntuler")), 0o700);
        assert_eq!(izin(&kok.join("pano.db")), 0o600);
        assert_eq!(izin(&o.goruntu.unwrap()), 0o600);
        assert_eq!(izin(&o.kucuk.unwrap()), 0o600);
    }

    #[test]
    fn bozuk_db_silinmez() {
        let k = tempdir().unwrap();
        let bozuk = vec![7u8; 5000];
        std::fs::write(k.path().join("pano.db"), &bozuk).unwrap();
        assert!(Depo::ac(k.path()).is_err());
        assert_eq!(std::fs::read(k.path().join("pano.db")).unwrap(), bozuk);
    }
}

//! Sistem panosunu izler ve yeni içeriği depoya yazar.

use crate::depo::Depo;
use crate::dil::metinler;
use crate::icerik::{self, AZAMI_GORUNTU, Okuma};
use crate::x11_hedef::{self, Kaynak, Sonuc};
use gtk::gdk_pixbuf::{InterpType, Pixbuf, PixbufLoader};
use gtk::prelude::*;
use gtk::{gdk, gio, glib};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// GDK, başlangıçta panoda zaten bulunan içeriği de "değişti" diye bildirir.
/// Bu süre içindeki bildirimler yok sayılır.
const ACILIS_SESSIZLIGI: Duration = Duration::from_secs(1);
const KUCUK_EN: i32 = 320;
const KUCUK_BOY: i32 = 120;

pub fn simdi_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |s| s.as_millis() as i64)
}

pub fn kaydedilsin_mi(baslangictan_beri: Duration, duraklatildi: bool) -> bool {
    baslangictan_beri >= ACILIS_SESSIZLIGI && !duraklatildi
}

/// Panoda görülen son içeriğin özetini, kaydedilmese bile, yalnızca bellekte tutar.
///
/// Panonun sahibi kapanınca GNOME aynı içeriği devralıp yeniden sunar. Bu yeni
/// bir kopya değildir: duraklatılmışken kopyalananı, gizli olanı veya az önce
/// silineni geri getirmemelidir.
#[derive(Default)]
struct PanoHafizasi {
    son: RefCell<(u64, String)>,
    gizli: RefCell<Option<String>>,
}

impl PanoHafizasi {
    /// `sira`, değişikliğin sıra numarasıdır: okumalar sırayla bitmeyebilir.
    fn kaydedilir(&self, ozet: &str, sira: u64, kaynak: Kaynak, izin: bool) -> bool {
        let mut son = self.son.borrow_mut();
        let devralma = kaynak.gnome && son.1 == ozet;
        if sira >= son.0 {
            *son = (sira, ozet.to_string());
        }
        if kaynak.gizli {
            self.gizli.replace(Some(ozet.to_string()));
            return false;
        }
        izin && !devralma && self.gizli.borrow().as_deref() != Some(ozet)
    }
}

/// Bir pano değişikliği.
struct Degisiklik {
    plan: Okuma,
    png_var: bool,
    zaman: i64,
    sira: u64,
    /// Değişiklik anında kayıt açık mıydı?
    izin: bool,
}

/// Panoyu izlemeye başlar. `eklendi`, kaydedilen her öğenin id'siyle çağrılır.
pub fn baslat(pano: &gdk::Clipboard, depo: Rc<Depo>, eklendi: impl Fn(i64) + 'static) {
    let baslangic = Instant::now();
    let eklendi = Rc::new(eklendi);
    let hafiza = Rc::new(PanoHafizasi::default());
    let sayac = Cell::new(0);
    pano.connect_changed(move |pano| {
        if pano.is_local() {
            return;
        }
        let turler = pano.formats().mime_types();
        let turler: Vec<&str> = turler.iter().map(|t| t.as_str()).collect();
        let plan = icerik::okuma_plani(&turler);
        if plan == Okuma::Atla {
            return;
        }
        sayac.set(sayac.get() + 1);
        let degisiklik = Degisiklik {
            plan,
            png_var: turler.contains(&"image/png"),
            // Sıra, okumanın bitişine değil kopyalama anına göre belirlenir.
            zaman: simdi_ms(),
            sira: sayac.get(),
            izin: kaydedilsin_mi(baslangic.elapsed(), duraklatildi(&depo)),
        };
        let (pano, depo) = (pano.clone(), depo.clone());
        let (eklendi, hafiza) = (eklendi.clone(), hafiza.clone());
        glib::spawn_future_local(async move {
            match isle(&pano, &depo, &hafiza, degisiklik).await {
                Ok(Some(id)) => eklendi(id),
                Ok(None) => {}
                // Pano içeriği asla yazılmaz, yalnızca hatanın kendisi.
                Err(hata) => eprintln!("pano: {}: {hata}", metinler().kaydedilemedi),
            }
        });
    });
}

/// Durum okunamazsa kaydetmemek güvenli taraftır.
fn duraklatildi(depo: &Depo) -> bool {
    depo.duraklatildi().unwrap_or(true)
}

/// İçeriği okur ve kaydedilecekse kaydeder. Kayıt kapalıyken de okur: özeti
/// bilinmezse GNOME'un devraldığı kopya sonradan yeni içerik sanılır.
async fn isle(
    pano: &gdk::Clipboard,
    depo: &Depo,
    hafiza: &PanoHafizasi,
    d: Degisiklik,
) -> Sonuc<Option<i64>> {
    // Yanıt alınamazsa içerik kaydedilmez: gizli olabilir.
    let once = kaynak_sor().await?;
    if d.plan == Okuma::Metin {
        let Some(metin) = pano.read_text_future().await? else {
            return Ok(None);
        };
        let ozet = icerik::ozet(metin.as_bytes());
        let kaynak = okuma_sonrasi(once).await?;
        // Okuma sürerken duraklatılmış olabilir.
        if !hafiza.kaydedilir(&ozet, d.sira, kaynak, d.izin) || duraklatildi(depo) {
            return Ok(None);
        }
        return Ok(depo.metin_ekle(&metin, d.zaman)?);
    }

    let png = if d.png_var {
        png_oku(pano).await?
    } else {
        match pano.read_texture_future().await? {
            Some(doku) => gio::spawn_blocking(move || doku.save_to_png_bytes().to_vec())
                .await
                .ok(),
            None => None,
        }
    };
    let Some(png) = png else {
        return Ok(None);
    };
    let ozet = icerik::ozet(&png);
    let kaynak = okuma_sonrasi(once).await?;
    if !hafiza.kaydedilir(&ozet, d.sira, kaynak, d.izin) {
        return Ok(None);
    }
    let sonuc = gio::spawn_blocking(move || kucuk_resim(&png).map(|kucuk| (png, kucuk))).await;
    match sonuc {
        Ok(Some((png, kucuk))) if !duraklatildi(depo) => {
            Ok(depo.goruntu_ekle(&png, &kucuk, d.zaman)?)
        }
        _ => Ok(None),
    }
}

async fn kaynak_sor() -> Sonuc<Kaynak> {
    gio::spawn_blocking(|| x11_hedef::kaynak("CLIPBOARD"))
        .await
        .map_err(|_| "clipboard owner query crashed")?
}

/// İçerik, ilk sorgu ile okuma arasında gizli bir içerikle değişmiş olabilir.
async fn okuma_sonrasi(once: Kaynak) -> Sonuc<Kaynak> {
    let sonra = kaynak_sor().await?;
    Ok(Kaynak {
        gizli: once.gizli || sonra.gizli,
        gnome: sonra.gnome,
    })
}

/// PNG baytlarını olduğu gibi okur. Sınırı aşarsa `None`.
async fn png_oku(pano: &gdk::Clipboard) -> Result<Option<Vec<u8>>, glib::Error> {
    let oncelik = glib::Priority::DEFAULT;
    let (akis, _) = pano.read_future(&["image/png"], oncelik).await?;
    let mut veri = Vec::new();
    loop {
        let parca = akis.read_bytes_future(256 * 1024, oncelik).await?;
        if parca.is_empty() {
            return Ok(Some(veri));
        }
        veri.extend_from_slice(&parca);
        if veri.len() > AZAMI_GORUNTU {
            return Ok(None);
        }
    }
}

fn pixbuf_coz(veri: &[u8]) -> Option<Pixbuf> {
    let yukleyici = PixbufLoader::new();
    let yazildi = yukleyici.write(veri);
    // Hatalı veride de kapatılmalı, yoksa GdkPixbuf uyarı basar.
    let kapandi = yukleyici.close();
    yazildi.and(kapandi).ok()?;
    yukleyici.pixbuf()
}

/// Liste için küçük PNG üretir. Görüntü çözülemezse `None`.
fn kucuk_resim(veri: &[u8]) -> Option<Vec<u8>> {
    let asil = pixbuf_coz(veri)?;
    let (en, boy) = (f64::from(asil.width()), f64::from(asil.height()));
    let oran = (f64::from(KUCUK_EN) / en)
        .min(f64::from(KUCUK_BOY) / boy)
        .min(1.0);
    let olcekle = |uzunluk: f64| ((uzunluk * oran).round() as i32).max(1);
    asil.scale_simple(olcekle(en), olcekle(boy), InterpType::Bilinear)?
        .save_to_bufferv("png", &[])
        .ok()
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn kayit_karari() {
        let s = Duration::from_secs;
        assert!(kaydedilsin_mi(s(5), false));
        assert!(!kaydedilsin_mi(s(5), true)); // duraklatılmış
        // açılışta panoda olan
        assert!(!kaydedilsin_mi(Duration::from_millis(500), false));
    }

    const UYGULAMA: Kaynak = Kaynak {
        gizli: false,
        gnome: false,
    };
    const GIZLI: Kaynak = Kaynak {
        gizli: true,
        gnome: false,
    };
    const GNOME: Kaynak = Kaynak {
        gizli: false,
        gnome: true,
    };

    #[test]
    fn gnome_devralinca_ayni_icerik_yeni_kopya_sayilmaz() {
        let h = PanoHafizasi::default();
        assert!(!h.kaydedilir("durakta", 1, UYGULAMA, false));
        assert!(!h.kaydedilir("durakta", 2, GNOME, true)); // kayıt sürdürüldü, sahibi kapandı
        assert!(h.kaydedilir("durakta", 3, UYGULAMA, true)); // gerçekten yeniden kopyalandı
    }

    #[test]
    fn gnomeun_kendi_icerigi_kaydedilir() {
        let h = PanoHafizasi::default();
        assert!(h.kaydedilir("onceki", 1, UYGULAMA, true));
        assert!(h.kaydedilir("ekran goruntusu", 2, GNOME, true));
    }

    #[test]
    fn gizli_icerik_gizli_kalir() {
        let h = PanoHafizasi::default();
        assert!(!h.kaydedilir("sifre", 1, GIZLI, true));
        assert!(h.kaydedilir("baska", 2, UYGULAMA, true));
        assert!(!h.kaydedilir("sifre", 3, UYGULAMA, true));
    }

    #[test]
    fn gec_biten_okuma_son_icerigi_bozmaz() {
        let h = PanoHafizasi::default();
        assert!(!h.kaydedilir("yeni", 10, UYGULAMA, false));
        assert!(!h.kaydedilir("buyuk eski", 5, UYGULAMA, false));
        assert!(!h.kaydedilir("yeni", 11, GNOME, true));
    }

    #[test]
    fn kucuk_resim_orani_korur() {
        let boyut = |g, y| {
            let p = Pixbuf::new(gtk::gdk_pixbuf::Colorspace::Rgb, true, 8, g, y).unwrap();
            p.fill(0xff0000ff);
            let kucuk = kucuk_resim(&p.save_to_bufferv("png", &[]).unwrap()).unwrap();
            let p = pixbuf_coz(&kucuk).unwrap();
            (p.width(), p.height())
        };
        assert_eq!(boyut(1920, 1080), (213, 120));
        assert_eq!(boyut(3200, 100), (320, 10));
        assert_eq!(boyut(50, 40), (50, 40)); // büyütülmez
        assert_eq!(boyut(5000, 1), (320, 1));
        assert!(kucuk_resim(b"png degil").is_none());
    }
}

//! Sistem panosunu izler ve yeni içeriği depoya yazar.

use crate::depo::Depo;
use crate::icerik::{self, AZAMI_GORUNTU, Okuma};
use crate::x11_hedef;
use gtk::gdk_pixbuf::{InterpType, Pixbuf, PixbufLoader};
use gtk::prelude::*;
use gtk::{gdk, gio, glib};
use std::cell::RefCell;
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

pub fn kaydedilsin_mi(baslangictan_beri: Duration, yerel: bool, duraklatildi: bool) -> bool {
    baslangictan_beri >= ACILIS_SESSIZLIGI && !yerel && !duraklatildi
}

/// Son gizli metnin özetini yalnızca bellekte tutar. Gizli içeriğin sahibi
/// kapanınca GNOME panoyu devralır ve aynı metni işaretsiz sunar.
#[derive(Default)]
struct GizliHafiza(RefCell<Option<String>>);

impl GizliHafiza {
    fn gizli_say(&self, metin: &str, isaretli: bool) -> bool {
        let ozet = icerik::ozet(metin.as_bytes());
        if isaretli {
            self.0.replace(Some(ozet));
            return true;
        }
        self.0.borrow().as_ref() == Some(&ozet)
    }
}

/// Panoyu izlemeye başlar. `eklendi`, kaydedilen her öğenin id'siyle çağrılır.
pub fn baslat(pano: &gdk::Clipboard, depo: Rc<Depo>, eklendi: impl Fn(i64) + 'static) {
    let baslangic = Instant::now();
    let eklendi = Rc::new(eklendi);
    let gizliler = Rc::new(GizliHafiza::default());
    pano.connect_changed(move |pano| {
        // Sıra, okumanın bitişine değil kopyalama anına göre belirlenir.
        let zaman = simdi_ms();
        if !kaydedilsin_mi(baslangic.elapsed(), pano.is_local(), duraklatildi(&depo)) {
            return;
        }
        let turler = pano.formats().mime_types();
        let turler: Vec<&str> = turler.iter().map(|t| t.as_str()).collect();
        let plan = icerik::okuma_plani(&turler);
        if plan == Okuma::Atla {
            return;
        }
        let png_var = turler.contains(&"image/png");
        let (pano, depo) = (pano.clone(), depo.clone());
        let (eklendi, gizliler) = (eklendi.clone(), gizliler.clone());
        glib::spawn_future_local(async move {
            match oku_ve_kaydet(&pano, &depo, &gizliler, plan, png_var, zaman).await {
                Ok(Some(id)) => eklendi(id),
                Ok(None) => {}
                // Pano içeriği asla yazılmaz, yalnızca hatanın kendisi.
                Err(hata) => eprintln!("pano: içerik kaydedilemedi: {hata}"),
            }
        });
    });
}

/// Durum okunamazsa kaydetmemek güvenli taraftır.
fn duraklatildi(depo: &Depo) -> bool {
    depo.duraklatildi().unwrap_or(true)
}

async fn oku_ve_kaydet(
    pano: &gdk::Clipboard,
    depo: &Depo,
    gizliler: &GizliHafiza,
    plan: Okuma,
    png_var: bool,
    zaman: i64,
) -> Result<Option<i64>, Box<dyn std::error::Error + Send + Sync>> {
    // Yanıt alınamazsa içerik kaydedilmez: gizli olabilir.
    let gizli = gio::spawn_blocking(|| x11_hedef::gizli_mi("CLIPBOARD")).await;
    let gizli = gizli.map_err(|_| "gizlilik denetimi çöktü")??;

    if plan == Okuma::Metin {
        let Some(metin) = pano.read_text_future().await? else {
            return Ok(None);
        };
        // Okuma sürerken duraklatılmış olabilir.
        if gizliler.gizli_say(&metin, gizli) || duraklatildi(depo) {
            return Ok(None);
        }
        return Ok(depo.metin_ekle(&metin, zaman)?);
    }

    if gizli {
        return Ok(None);
    }
    let png = if png_var {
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
    let sonuc = gio::spawn_blocking(move || kucuk_resim(&png).map(|kucuk| (png, kucuk))).await;
    match sonuc {
        Ok(Some((png, kucuk))) if !duraklatildi(depo) => {
            Ok(depo.goruntu_ekle(&png, &kucuk, zaman)?)
        }
        _ => Ok(None),
    }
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
        assert!(kaydedilsin_mi(s(5), false, false));
        assert!(!kaydedilsin_mi(s(5), true, false)); // kendi kopyamız
        assert!(!kaydedilsin_mi(s(5), false, true)); // duraklatılmış
        // açılışta panoda olan
        assert!(!kaydedilsin_mi(Duration::from_millis(500), false, false));
    }

    #[test]
    fn gizli_icerik_isaretsiz_donse_de_gizli_kalir() {
        let h = GizliHafiza::default();
        assert!(!h.gizli_say("sifre", false));
        assert!(h.gizli_say("sifre", true));
        assert!(h.gizli_say("sifre", false)); // GNOME panoyu devralınca işaret düşer
        assert!(!h.gizli_say("baska", false));
        assert!(h.gizli_say("sifre", false));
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

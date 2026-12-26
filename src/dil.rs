//! Arayüz metinleri. Dil, sistem dilinden seçilir.

use gtk::glib;
use std::sync::OnceLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Dil {
    Turkce,
    Ingilizce,
}

/// Bir dilin bütün metinleri. Yeni alan her dilde doldurulmadan derlenmez.
pub struct Metinler {
    pub ara: &'static str,
    /// Tümü, bağlantı, görüntü, metin.
    pub suzgecler: [&'static str; 4],
    pub sabitlenenler: &'static str,
    pub gecmis: &'static str,
    pub duraklat: &'static str,
    pub duraklat_ipucu: &'static str,
    pub surdur: &'static str,
    pub surdur_ipucu: &'static str,
    pub sabitle: &'static str,
    pub sabitlemeyi_kaldir: &'static str,
    pub sil: &'static str,
    pub silindi: &'static str,
    pub geri_al: &'static str,
    pub goruntu: &'static str,
    pub goruntu_yok: &'static str,
    pub kopyalandi: &'static str,
    pub kopyalanamadi: &'static str,
    pub bos_gecmis: &'static str,
    pub sonuc_yok: &'static str,
    pub duraklatildi: &'static str,
    pub wayland: &'static str,
    pub gecmis_acilamadi: &'static str,
    pub gecmise_erisilemedi: &'static str,
    pub veritabani_hatasi: &'static str,
    pub dosya_hatasi: &'static str,
    pub kullanim: &'static str,
    pub kaydedilemedi: &'static str,
    pub yerlestirilemedi: &'static str,
    az_once: &'static str,
    dakika: fn(i64) -> String,
    saat: fn(i64) -> String,
    gun: fn(i64) -> String,
}

static TURKCE: Metinler = Metinler {
    ara: "Ara…",
    suzgecler: ["Tümü", "Bağlantı", "Görüntü", "Metin"],
    sabitlenenler: "Sabitlenenler",
    gecmis: "Geçmiş",
    duraklat: "Duraklat",
    duraklat_ipucu: "Kaydı duraklat",
    surdur: "Sürdür",
    surdur_ipucu: "Kaydı sürdür",
    sabitle: "Sabitle",
    sabitlemeyi_kaldir: "Sabitlemeyi kaldır",
    sil: "Sil",
    silindi: "Öğe silindi",
    geri_al: "Geri al",
    goruntu: "Görüntü",
    goruntu_yok: "Görüntü bulunamadı",
    kopyalandi: "Kopyalandı",
    kopyalanamadi: "Kopyalanamadı",
    bos_gecmis: "Henüz bir şey kopyalamadın",
    sonuc_yok: "Sonuç bulunamadı",
    duraklatildi: "Kayıt duraklatıldı. Kopyaladıkların kaydedilmiyor.",
    wayland: "Bu oturumda (Wayland) kopyalananlar kaydedilemiyor. X11 oturumunu kullan.",
    gecmis_acilamadi: "Pano geçmişi açılamadı",
    gecmise_erisilemedi: "Pano geçmişine erişilemedi",
    veritabani_hatasi: "Veritabanı hatası",
    dosya_hatasi: "Dosya hatası",
    kullanim: "Kullanım: pano [--arka-plan | --kapat]",
    kaydedilemedi: "içerik kaydedilemedi",
    yerlestirilemedi: "pencere yerleştirilemedi",
    az_once: "az önce",
    dakika: |n| format!("{n} dk önce"),
    saat: |n| format!("{n} sa önce"),
    gun: |n| format!("{n} gün önce"),
};

static INGILIZCE: Metinler = Metinler {
    ara: "Search…",
    suzgecler: ["All", "Links", "Images", "Text"],
    sabitlenenler: "Pinned",
    gecmis: "History",
    duraklat: "Pause",
    duraklat_ipucu: "Pause recording",
    surdur: "Resume",
    surdur_ipucu: "Resume recording",
    sabitle: "Pin",
    sabitlemeyi_kaldir: "Unpin",
    sil: "Delete",
    silindi: "Item deleted",
    geri_al: "Undo",
    goruntu: "Image",
    goruntu_yok: "Image not found",
    kopyalandi: "Copied",
    kopyalanamadi: "Couldn’t copy the item",
    bos_gecmis: "Nothing copied yet",
    sonuc_yok: "No results found",
    duraklatildi: "Recording is paused. New copies aren’t saved.",
    wayland: "Copies can’t be saved in this Wayland session. Use an X11 session.",
    gecmis_acilamadi: "Couldn’t open the clipboard history",
    gecmise_erisilemedi: "Couldn’t access the clipboard history",
    veritabani_hatasi: "Database error",
    dosya_hatasi: "File error",
    kullanim: "Usage: pano [--arka-plan (run in background) | --kapat (quit)]",
    kaydedilemedi: "couldn't save the content",
    yerlestirilemedi: "couldn't position the window",
    az_once: "just now",
    dakika: |n| format!("{n} min ago"),
    saat: |n| format!("{n} hr ago"),
    gun: |n| format!("{n} {} ago", if n == 1 { "day" } else { "days" }),
};

impl Metinler {
    pub fn gecen_sure(&self, simdi: i64, zaman: i64) -> String {
        let dakika = (simdi - zaman) / 60_000;
        match dakika {
            ..1 => self.az_once.to_string(),
            1..60 => (self.dakika)(dakika),
            60..1440 => (self.saat)(dakika / 60),
            _ => (self.gun)(dakika / 1440),
        }
    }
}

/// Sistem dilindeki metinler. Dil, program çalıştığı sürece değişmez.
pub fn metinler() -> &'static Metinler {
    static SECILEN: OnceLock<Dil> = OnceLock::new();
    let dil = SECILEN.get_or_init(|| {
        let adlar = glib::language_names();
        dil_sec(&adlar.iter().map(|ad| ad.as_str()).collect::<Vec<_>>())
    });
    match dil {
        Dil::Turkce => &TURKCE,
        Dil::Ingilizce => &INGILIZCE,
    }
}

/// Tercih sırasındaki ilk desteklenen dil, yoksa İngilizce.
fn dil_sec(tercihler: &[&str]) -> Dil {
    tercihler
        .iter()
        .find_map(|ad| match ad.split(['_', '.', '@']).next() {
            Some("tr") => Some(Dil::Turkce),
            Some("en") => Some(Dil::Ingilizce),
            _ => None,
        })
        .unwrap_or(Dil::Ingilizce)
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn dil_secimi() {
        assert_eq!(dil_sec(&["tr_TR.UTF-8", "tr_TR", "tr", "C"]), Dil::Turkce);
        assert_eq!(dil_sec(&["en_US.UTF-8", "en", "C"]), Dil::Ingilizce);
        // Desteklenmeyen dilde sıradaki tercih, o da yoksa İngilizce.
        assert_eq!(dil_sec(&["de", "tr", "C"]), Dil::Turkce);
        assert_eq!(dil_sec(&["en", "tr", "C"]), Dil::Ingilizce);
        assert_eq!(dil_sec(&["de_DE", "de", "C"]), Dil::Ingilizce);
        assert_eq!(dil_sec(&["C"]), Dil::Ingilizce);
        assert_eq!(dil_sec(&[]), Dil::Ingilizce);
        // "tr" ile başlayan başka dil Türkçe değildir (Torwali: trw).
        assert_eq!(dil_sec(&["trw_PK", "C"]), Dil::Ingilizce);
    }

    #[test]
    fn gecen_sureler() {
        let dk = 60_000;
        let tr = |simdi, zaman| TURKCE.gecen_sure(simdi, zaman);
        assert_eq!(tr(30_000, 0), "az önce");
        assert_eq!(tr(2 * dk, 0), "2 dk önce");
        assert_eq!(tr(180 * dk, 0), "3 sa önce");
        assert_eq!(tr(2 * 1440 * dk, 0), "2 gün önce");
        assert_eq!(tr(0, 5_000), "az önce"); // saat geri alınmış
        let en = |simdi, zaman| INGILIZCE.gecen_sure(simdi, zaman);
        assert_eq!(en(30_000, 0), "just now");
        assert_eq!(en(2 * dk, 0), "2 min ago");
        assert_eq!(en(180 * dk, 0), "3 hr ago");
        assert_eq!(en(1440 * dk, 0), "1 day ago");
        assert_eq!(en(2 * 1440 * dk, 0), "2 days ago");
    }
}

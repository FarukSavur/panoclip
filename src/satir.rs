//! Listedeki tek öğe satırı.

use crate::depo::Oge;
use crate::icerik::Tur;
use gtk::prelude::*;
use gtk::{gdk, pango};

/// Sabitlenmiş öğenin satırını işaretler, bölüm başlıkları buna bakar.
pub const SABIT_SINIFI: &str = "sabit-oge";

pub fn yeni(oge: &Oge, simdi: i64) -> gtk::ListBoxRow {
    let kayip = oge.goruntu.as_ref().is_some_and(|yol| !yol.exists());
    let ozet = match oge.tur {
        Tur::Goruntu if kayip => "Görüntü bulunamadı",
        Tur::Goruntu => "Görüntü",
        _ => &oge.onizleme,
    };

    let metin = gtk::Label::builder()
        .label(ozet)
        .xalign(0.0)
        .ellipsize(pango::EllipsizeMode::End)
        .build();
    let sure = gtk::Label::builder()
        .label(gecen_sure(simdi, oge.zaman))
        .xalign(0.0)
        .css_classes(["caption", "dim-label"])
        .build();
    let orta = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .valign(gtk::Align::Center)
        .hexpand(true)
        .spacing(2)
        .build();

    let kucuk = oge.kucuk.as_ref().filter(|_| !kayip);
    match kucuk.and_then(|yol| gdk::Texture::from_filename(yol).ok()) {
        Some(doku) => {
            let resim = gtk::Picture::for_paintable(&doku);
            resim.set_halign(gtk::Align::Start);
            resim.set_can_shrink(true);
            resim.set_alternative_text(Some(ozet));
            resim.set_height_request(doku.height().min(72));
            orta.append(&resim);
        }
        None => orta.append(&metin),
    }
    orta.append(&sure);

    let simge = gtk::Image::from_icon_name(match oge.tur {
        Tur::Metin => "text-x-generic-symbolic",
        Tur::Baglanti => "insert-link-symbolic",
        Tur::Goruntu => "image-x-generic-symbolic",
    });
    simge.add_css_class("dim-label");

    let ic = gtk::Box::builder()
        .spacing(10)
        .margin_top(8)
        .margin_bottom(8)
        .margin_start(10)
        .margin_end(6)
        .build();
    ic.append(&simge);
    ic.append(&orta);
    let sabitle_ipucu = if oge.sabit {
        "Sabitlemeyi kaldır"
    } else {
        "Sabitle"
    };
    ic.append(&dugme(
        "view-pin-symbolic",
        sabitle_ipucu,
        "win.sabitle",
        oge.id,
    ));
    ic.append(&dugme("user-trash-symbolic", "Sil", "win.sil", oge.id));

    let satir = gtk::ListBoxRow::builder().child(&ic).build();
    satir.update_property(&[gtk::accessible::Property::Label(ozet)]);
    if oge.sabit {
        satir.add_css_class(SABIT_SINIFI);
    }
    satir
}

fn dugme(simge: &str, ipucu: &'static str, eylem: &str, id: i64) -> gtk::Button {
    let dugme = gtk::Button::builder()
        .icon_name(simge)
        .has_tooltip(true)
        .valign(gtk::Align::Center)
        .css_classes(["flat", "circular"])
        .action_name(eylem)
        .action_target(&id.to_variant())
        .build();
    dugme.update_property(&[gtk::accessible::Property::Label(ipucu)]);
    // İpucu istenince üretilir: `set_tooltip_text` satır başına 1 ms'den
    // uzun sürer ve 200 öğelik listenin açılışını hissedilir geciktirir.
    dugme.connect_query_tooltip(move |_, _, _, _, balon| {
        balon.set_text(Some(ipucu));
        true
    });
    dugme
}

pub fn gecen_sure(simdi: i64, zaman: i64) -> String {
    let dakika = (simdi - zaman) / 60_000;
    match dakika {
        ..1 => "az önce".to_string(),
        1..60 => format!("{dakika} dk önce"),
        60..1440 => format!("{} sa önce", dakika / 60),
        _ => format!("{} gün önce", dakika / 1440),
    }
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn gecen_sureler() {
        let dk = 60_000;
        assert_eq!(gecen_sure(30_000, 0), "az önce");
        assert_eq!(gecen_sure(2 * dk, 0), "2 dk önce");
        assert_eq!(gecen_sure(180 * dk, 0), "3 sa önce");
        assert_eq!(gecen_sure(2 * 1440 * dk, 0), "2 gün önce");
        assert_eq!(gecen_sure(0, 5_000), "az önce"); // saat geri alınmış
    }
}

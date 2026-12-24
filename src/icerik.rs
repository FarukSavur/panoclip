//! Pano içeriğiyle ilgili saf kurallar. Arayüzden ve depodan bağımsızdır.

use sha2::{Digest, Sha256};

pub const AZAMI_METIN: usize = 1_048_576;
pub const AZAMI_GORUNTU: usize = 52_428_800;
/// Bazı parola yöneticileri şifreleri bu türle işaretler.
pub const GIZLI_ISARETI: &str = "x-kde-passwordManagerHint";
const ONIZLEME_UZUNLUGU: usize = 300;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tur {
    Metin,
    Baglanti,
    Goruntu,
}

/// Panodan neyin okunacağı.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Okuma {
    Atla,
    Metin,
    Goruntu,
}

/// Metnin türünü verir. `None`: kaydedilmez (boş veya çok büyük).
pub fn metin_turu(metin: &str) -> Option<Tur> {
    if metin.len() > AZAMI_METIN {
        return None;
    }
    let kirpik = metin.trim();
    if kirpik.is_empty() {
        return None;
    }
    let adres_mi = ["http://", "https://"].iter().any(|sema| {
        kirpik
            .get(..sema.len())
            .is_some_and(|bas| bas.eq_ignore_ascii_case(sema))
            && kirpik.len() > sema.len()
    }) && !kirpik.contains(char::is_whitespace);
    Some(if adres_mi { Tur::Baglanti } else { Tur::Metin })
}

/// Panonun sunduğu türlere göre neyin okunacağına karar verir.
/// Düz metin görüntüden önce gelir: LibreOffice gibi programlar ikisini de sunar.
pub fn okuma_plani(mimeler: &[&str]) -> Okuma {
    if mimeler.contains(&GIZLI_ISARETI) {
        return Okuma::Atla;
    }
    let duz_metin = |m: &&str| {
        m.starts_with("text/plain;")
            || matches!(
                *m,
                "text/plain" | "UTF8_STRING" | "STRING" | "TEXT" | "COMPOUND_TEXT"
            )
    };
    if mimeler.iter().any(duz_metin) {
        Okuma::Metin
    } else if mimeler.iter().any(|m| m.starts_with("image/")) {
        Okuma::Goruntu
    } else {
        Okuma::Atla
    }
}

/// Listede gösterilecek tek satırlık kısa metin.
pub fn onizleme(metin: &str) -> String {
    let mut sonuc = String::new();
    let mut sayi = 0;
    for (i, sozcuk) in metin.split_whitespace().enumerate() {
        let ara = (i > 0).then_some(' ');
        for harf in ara.into_iter().chain(sozcuk.chars()) {
            if sayi == ONIZLEME_UZUNLUGU {
                return sonuc;
            }
            sonuc.push(harf);
            sayi += 1;
        }
    }
    sonuc
}

/// Aramada karşılaştırılan biçim. Bütün i harfleri birleşir, böylece
/// hem Türkçe ("IŞIK"/"ışık") hem İngilizce ("ISSUE"/"issue") eşleşir.
/// Boşluklar önizlemedeki gibi teke iner: kullanıcı gördüğünü arar.
pub fn arama_bicimi(metin: &str) -> String {
    let mut sonuc = String::with_capacity(metin.len());
    for sozcuk in metin.split_whitespace() {
        if !sonuc.is_empty() {
            sonuc.push(' ');
        }
        sonuc.extend(sozcuk.chars().flat_map(|harf| {
            match harf {
                'I' | 'İ' | 'ı' => 'i',
                diger => diger,
            }
            .to_lowercase()
        }));
    }
    sonuc
}

/// SHA-256 özeti, küçük harf onaltılık.
pub fn ozet(veri: &[u8]) -> String {
    Sha256::digest(veri)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn metin_turleri() {
        assert_eq!(metin_turu("https://github.com/a?b=c"), Some(Tur::Baglanti));
        assert_eq!(metin_turu("  HTTP://ornek.com\n"), Some(Tur::Baglanti));
        assert_eq!(metin_turu("bak: https://ornek.com"), Some(Tur::Metin));
        assert_eq!(metin_turu("https://a.com https://b.com"), Some(Tur::Metin));
        assert_eq!(metin_turu("https://"), Some(Tur::Metin));
        assert_eq!(metin_turu("ftp://ornek.com"), Some(Tur::Metin));
        assert_eq!(metin_turu("ışığışığ"), Some(Tur::Metin));
        assert_eq!(metin_turu(" \n\t"), None);
        assert_eq!(metin_turu(&"a".repeat(AZAMI_METIN)), Some(Tur::Metin));
        assert_eq!(metin_turu(&"a".repeat(AZAMI_METIN + 1)), None);
    }

    #[test]
    fn okuma_kararlari() {
        assert_eq!(okuma_plani(&["text/html", "image/png"]), Okuma::Goruntu);
        assert_eq!(
            okuma_plani(&["image/png", "text/plain;charset=utf-8"]),
            Okuma::Metin
        );
        assert_eq!(okuma_plani(&["UTF8_STRING"]), Okuma::Metin);
        assert_eq!(
            okuma_plani(&["text/plain", "x-kde-passwordManagerHint"]),
            Okuma::Atla
        );
        assert_eq!(okuma_plani(&["application/x-baska"]), Okuma::Atla);
        assert_eq!(okuma_plani(&[]), Okuma::Atla);
    }

    #[test]
    fn onizleme_tek_satir_ve_kisa() {
        assert_eq!(onizleme("  bir\n\n  iki\tüç "), "bir iki üç");
        assert_eq!(onizleme(&"ş".repeat(5000)).chars().count(), 300);
    }

    #[test]
    fn turkce_arama() {
        assert_eq!(arama_bicimi("IŞIK"), arama_bicimi("ışık"));
        assert_eq!(arama_bicimi("İSTANBUL"), arama_bicimi("istanbul"));
        assert_eq!(arama_bicimi("ISSUE"), arama_bicimi("issue"));
        // Önizlemede tek satır görünen metin öyle de aranabilir.
        assert_eq!(
            arama_bicimi("Toplantı\n\t notu"),
            arama_bicimi("toplantı notu")
        );
    }

    #[test]
    fn ozet_bilinen_deger() {
        assert_eq!(
            ozet(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }
}

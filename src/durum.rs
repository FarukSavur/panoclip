//! Pencerenin arayüzden bağımsız kuralları.

use std::time::Duration;

/// Kısayol tuşu yakalanınca pencere odağını yitirip kapanır, komut ise hemen
/// ardından gelir. Bu süre içindeki komut "kapat" demektir, yeniden açmaz.
const KAPANMA_ESIGI: Duration = Duration::from_millis(300);

pub fn acilmali(gorunur: bool, odak_kaybiyla_kapanali: Option<Duration>) -> bool {
    !gorunur && odak_kaybiyla_kapanali.is_none_or(|sure| sure > KAPANMA_ESIGI)
}

/// Yalnızca tıklayarak odaklanan masaüstünde odak kaybı "başka pencereye
/// geçti" demektir. Odak fareyi izliyorsa imlecin kıpırdaması da odağı düşürür.
pub fn odak_kaybinda_kapanir(odak_kipi: &str) -> bool {
    odak_kipi == "click"
}

#[derive(Debug, Clone, Copy)]
pub struct Dikdortgen {
    pub x: i32,
    pub y: i32,
    pub en: i32,
    pub boy: i32,
}

impl Dikdortgen {
    pub fn icerir(&self, (x, y): (i32, i32)) -> bool {
        (self.x..self.x + self.en).contains(&x) && (self.y..self.y + self.boy).contains(&y)
    }
}

/// Pencerenin üst kenarıyla imleç arasındaki uzaklık.
const IMLEC_PAYI: i32 = 100;

/// İmleci içine alan ve ekrandan taşmayan pencere konumu.
pub fn imlec_konumu(imlec: (i32, i32), (en, boy): (i32, i32), ekran: Dikdortgen) -> (i32, i32) {
    let sigdir = |konum: i32, bas: i32, bosluk: i32| konum.min(bas + bosluk).max(bas);
    (
        sigdir(imlec.0 - en / 2, ekran.x, ekran.en - en),
        sigdir(imlec.1 - IMLEC_PAYI, ekran.y, ekran.boy - boy),
    )
}

/// "Geri al" süresi dolmamış silmeler. `bool` sonuç: öğe bekliyordu.
#[derive(Default)]
pub struct BekleyenSilmeler(Vec<i64>);

impl BekleyenSilmeler {
    pub fn ekle(&mut self, id: i64) {
        if !self.var_mi(id) {
            self.0.push(id);
        }
    }

    pub fn iptal(&mut self, id: i64) -> bool {
        let onceki = self.0.len();
        self.0.retain(|b| *b != id);
        self.0.len() != onceki
    }

    pub fn kesinlestir(&mut self, id: i64) -> bool {
        self.iptal(id)
    }

    pub fn hepsini_al(&mut self) -> Vec<i64> {
        std::mem::take(&mut self.0)
    }

    pub fn var_mi(&self, id: i64) -> bool {
        self.0.contains(&id)
    }
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn acma_karari() {
        let ms = Duration::from_millis;
        assert!(acilmali(false, None));
        assert!(!acilmali(true, None));
        assert!(!acilmali(false, Some(ms(100)))); // kısayol odağı düşürdü
        assert!(acilmali(false, Some(ms(400))));
    }

    #[test]
    fn odak_fareyi_izlerken_kapanmaz() {
        assert!(odak_kaybinda_kapanir("click"));
        assert!(!odak_kaybinda_kapanir("sloppy"));
        assert!(!odak_kaybinda_kapanir("mouse"));
    }

    #[test]
    fn pencere_imleci_icine_alir() {
        let ekran = Dikdortgen {
            x: 1920,
            y: 0,
            en: 1920,
            boy: 1080,
        };
        // Ortada: imleç pencerenin üst orta kısmına gelir.
        assert_eq!(imlec_konumu((2900, 300), (500, 600), ekran), (2650, 200));
        // Kenarlarda pencere ekrandan taşmaz.
        assert_eq!(imlec_konumu((1921, 1), (500, 600), ekran), (1920, 0));
        assert_eq!(imlec_konumu((3839, 1079), (500, 600), ekran), (3340, 480));
        // Ekrandan büyük pencere sol üste yaslanır.
        assert_eq!(imlec_konumu((2900, 300), (3000, 2000), ekran), (1920, 0));
    }

    #[test]
    fn yeniden_kopyalanan_silinmez() {
        let mut b = BekleyenSilmeler::default();
        b.ekle(7);
        assert!(b.var_mi(7));
        assert!(b.iptal(7));
        assert!(!b.kesinlestir(7));
        b.ekle(8);
        assert_eq!(b.hepsini_al(), vec![8]);
        assert!(b.hepsini_al().is_empty());
    }
}

//! Pencerenin arayüzden bağımsız kuralları.

use std::time::Duration;

/// Kısayol tuşu yakalanınca pencere odağını yitirip kapanır, komut ise hemen
/// ardından gelir. Bu süre içindeki komut "kapat" demektir, yeniden açmaz.
const KAPANMA_ESIGI: Duration = Duration::from_millis(300);

pub fn acilmali(gorunur: bool, odak_kaybiyla_kapanali: Option<Duration>) -> bool {
    !gorunur && odak_kaybiyla_kapanali.is_none_or(|sure| sure > KAPANMA_ESIGI)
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

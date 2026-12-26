use crate::depo::{Depo, DepoHatasi};
use crate::dil::metinler;
use crate::durum::odak_kaybinda_kapanir;
use crate::izleyici;
use crate::pencere::Pencere;
use crate::x11_pencere;
use adw::prelude::*;
use gtk::{gdk, gio, glib};
use std::cell::{OnceCell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;

pub const UYGULAMA_KIMLIGI: &str = "io.pano.Pano";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Komut {
    ArkaPlan,
    AcKapat,
    Kapat,
}

/// Program adı hariç argümanları çözer.
pub fn komut_coz(argumanlar: &[String]) -> Result<Komut, String> {
    let argumanlar: Vec<&str> = argumanlar.iter().map(String::as_str).collect();
    match argumanlar[..] {
        [] => Ok(Komut::AcKapat),
        ["--arka-plan"] => Ok(Komut::ArkaPlan),
        ["--kapat"] => Ok(Komut::Kapat),
        _ => Err(metinler().kullanim.to_string()),
    }
}

/// Pencereyi gösterir ve klavye odağını ister.
pub fn one_getir(pencere: &adw::ApplicationWindow) {
    pencere.present();
    if odak_kaybinda_kapanir(&odak_kipi()) {
        return;
    }
    // Odak fareyi izliyor: pencere imlecin altında değilse odağı hemen yitirir
    // ve yazılanlar başka programa gider.
    if let Some(yuzey) = pencere.surface().and_downcast::<gdk4_x11::X11Surface>() {
        let kimlik = yuzey.xid() as u32;
        gio::spawn_blocking(move || {
            if let Err(hata) = x11_pencere::imlece_tasi(kimlik) {
                eprintln!("pano: {}: {hata}", metinler().yerlestirilemedi);
            }
        });
    }
}

pub fn calistir() -> glib::ExitCode {
    let argumanlar: Vec<String> = std::env::args().skip(1).collect();
    if let Err(ileti) = komut_coz(&argumanlar) {
        eprintln!("{ileti}");
        return glib::ExitCode::from(2);
    }

    let app = adw::Application::new(
        Some(UYGULAMA_KIMLIGI),
        gio::ApplicationFlags::HANDLES_COMMAND_LINE,
    );
    // Pencere yokken de çalışmayı sürdürür. Yalnızca asıl örnekte tutulur,
    // yoksa komutu ileten ikinci süreç hiç kapanmaz.
    let tutucu = RefCell::new(None);
    let pencere: Rc<OnceCell<Rc<Pencere>>> = Rc::default();
    let yuva = pencere.clone();
    app.connect_startup(move |app| {
        tutucu.replace(Some(app.hold()));
        gtk::Window::set_default_icon_name(UYGULAMA_KIMLIGI);
        let depo = depo_ac();
        let izlenen = depo.as_ref().ok().cloned();
        // Pencere baştan kurulur ki kısayola basınca beklenmesin.
        let p = yuva.get_or_init(|| Pencere::yeni(app, depo)).clone();
        if let Some(depo) = izlenen
            && !wayland_mi()
            && let Some(ekran) = gdk::Display::default()
        {
            izleyici::baslat(&ekran.clipboard(), depo, move |id| p.oge_eklendi(id));
        }
    });

    app.connect_command_line(move |app, satir| {
        let argumanlar: Vec<String> = satir
            .arguments()
            .iter()
            .skip(1)
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        match komut_coz(&argumanlar) {
            Ok(Komut::ArkaPlan) => {}
            Ok(Komut::Kapat) => {
                if let Some(p) = pencere.get() {
                    p.silmeleri_bitir();
                }
                // Önce komutu gönderen sürece yanıt gider, sonra çıkılır.
                let app = app.clone();
                glib::idle_add_local_once(move || app.quit());
            }
            Ok(Komut::AcKapat) => {
                if let Some(p) = pencere.get() {
                    p.ac_kapat();
                }
            }
            Err(_) => return glib::ExitCode::from(2),
        }
        glib::ExitCode::SUCCESS
    });
    app.run()
}

fn depo_ac() -> Result<Rc<Depo>, DepoHatasi> {
    let klasor = std::env::var_os("PANO_VERI_KLASORU")
        .map_or_else(|| glib::user_data_dir().join("pano"), PathBuf::from);
    Depo::ac(&klasor).map(Rc::new)
}

/// GNOME'un odak ayarı: `click`, `sloppy` veya `mouse`.
pub fn odak_kipi() -> String {
    const SEMA: &str = "org.gnome.desktop.wm.preferences";
    gio::SettingsSchemaSource::default()
        .and_then(|k| k.lookup(SEMA, true))
        .map_or_else(
            || "click".to_string(),
            |_| gio::Settings::new(SEMA).string("focus-mode").to_string(),
        )
}

/// GNOME, Wayland'de arka plandaki uygulamaya pano izleme izni vermez.
pub fn wayland_mi() -> bool {
    gdk::Display::default().is_some_and(|e| e.backend().is_wayland())
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn komutlar_cozulur() {
        let c = |a: &[&str]| komut_coz(&a.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        assert_eq!(c(&[]), Ok(Komut::AcKapat));
        assert_eq!(c(&["--arka-plan"]), Ok(Komut::ArkaPlan));
        assert_eq!(c(&["--kapat"]), Ok(Komut::Kapat));
        assert!(c(&["--yok"]).is_err());
    }
}

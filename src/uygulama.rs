use crate::depo::{Depo, DepoHatasi};
use crate::izleyici;
use adw::prelude::*;
use gtk::{gdk, gio, glib};
use std::cell::RefCell;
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
        _ => Err("Kullanım: pano [--arka-plan | --kapat]".to_string()),
    }
}

/// Pencereyi gösterir ve klavye odağını ister.
pub fn one_getir(pencere: &adw::ApplicationWindow) {
    pencere.present();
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
    app.connect_startup(move |app| {
        tutucu.replace(Some(app.hold()));
        if let Ok(depo) = depo_ac()
            && !wayland_mi()
            && let Some(ekran) = gdk::Display::default()
        {
            izleyici::baslat(&ekran.clipboard(), depo, |_| {});
        }
    });
    let pencere: Rc<RefCell<Option<adw::ApplicationWindow>>> = Rc::default();

    app.connect_command_line(move |app, satir| {
        let argumanlar: Vec<String> = satir
            .arguments()
            .iter()
            .skip(1)
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        match komut_coz(&argumanlar) {
            Ok(Komut::ArkaPlan) => {}
            Ok(Komut::Kapat) => app.quit(),
            Ok(Komut::AcKapat) => {
                let mut yuva = pencere.borrow_mut();
                let p = yuva.get_or_insert_with(|| pencere_kur(app));
                if p.is_visible() {
                    p.set_visible(false);
                } else {
                    one_getir(p);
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

/// GNOME, Wayland'de arka plandaki uygulamaya pano izleme izni vermez.
pub fn wayland_mi() -> bool {
    gdk::Display::default().is_some_and(|e| e.backend().is_wayland())
}

fn pencere_kur(app: &adw::Application) -> adw::ApplicationWindow {
    let arama = gtk::SearchEntry::new();
    adw::ApplicationWindow::builder()
        .application(app)
        .title("Pano")
        .default_width(480)
        .default_height(640)
        .hide_on_close(true)
        .content(&arama)
        .build()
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

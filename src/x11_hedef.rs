//! Panonun kaynağını doğrudan X11'den sorar: içerik gizli mi, sahibi GNOME mu?
//!
//! GDK, adında `/` bulunmayan pano türlerini listelemez. Parola
//! yöneticilerinin kullandığı `x-kde-passwordManagerHint` bunlardan biridir.

use crate::icerik::GIZLI_ISARETI;
use std::error::Error;
use std::time::{Duration, Instant};
use x11rb::connection::Connection;
use x11rb::protocol::Event;
use x11rb::protocol::xproto::{AtomEnum, ConnectionExt, CreateWindowAux, WindowClass};
use x11rb::{COPY_DEPTH_FROM_PARENT, COPY_FROM_PARENT, CURRENT_TIME, NONE};

const BEKLEME: Duration = Duration::from_secs(1);

pub type Sonuc<T> = Result<T, Box<dyn Error + Send + Sync>>;

#[derive(Debug, Clone, Copy)]
pub struct Kaynak {
    /// Sahibi içeriği gizli diye işaretlemiş.
    pub gizli: bool,
    /// Sahibi GNOME'un pencere yöneticisi: ya kapanan bir programın içeriğini
    /// devralmıştır ya da kendi içeriğidir (ekran görüntüsü).
    pub gnome: bool,
}

/// Seçimin kaynağını sorar. Yanıtı beklerken durur, ana iş parçacığında
/// çağrılmamalıdır.
pub fn kaynak(secim: &str) -> Sonuc<Kaynak> {
    let (b, ekran) = x11rb::connect(None)?;
    let atom = |ad: &str| -> Sonuc<u32> { Ok(b.intern_atom(false, ad.as_bytes())?.reply()?.atom) };
    let secim = atom(secim)?;
    let hedefler = atom("TARGETS")?;
    let isaret = atom(GIZLI_ISARETI)?;
    let yonetici = atom(&format!("WM_S{ekran}"))?;

    let sahip = b.get_selection_owner(secim)?.reply()?.owner;
    let yonetici = b.get_selection_owner(yonetici)?.reply()?.owner;
    let gnome = ayni_istemci(sahip, yonetici, b.setup().resource_id_mask);

    let pencere = pencere_ac(&b, ekran)?;
    b.convert_selection(pencere, secim, hedefler, hedefler, CURRENT_TIME)?;
    b.flush()?;

    let son = Instant::now() + BEKLEME;
    loop {
        match b.poll_for_event()? {
            Some(Event::SelectionNotify(o)) if o.property == NONE => {
                return Ok(Kaynak {
                    gizli: false,
                    gnome,
                });
            }
            Some(Event::SelectionNotify(_)) => break,
            Some(_) => {}
            None if Instant::now() > son => return Err("clipboard owner did not respond".into()),
            None => std::thread::sleep(Duration::from_millis(2)),
        }
    }
    let yanit = b
        .get_property(false, pencere, hedefler, AtomEnum::ANY, 0, 4096)?
        .reply()?;
    let gizli = yanit
        .value32()
        .is_some_and(|mut turler| turler.any(|t| t == isaret));
    Ok(Kaynak { gizli, gnome })
}

/// X11, bir istemcinin bütün pencerelerine aynı kimlik önekini verir.
fn ayni_istemci(a: u32, b: u32, maske: u32) -> bool {
    a != NONE && b != NONE && a & !maske == b & !maske
}

fn pencere_ac(b: &impl Connection, ekran: usize) -> Sonuc<u32> {
    let pencere = b.generate_id()?;
    b.create_window(
        COPY_DEPTH_FROM_PARENT,
        pencere,
        b.setup().roots[ekran].root,
        0,
        0,
        1,
        1,
        0,
        WindowClass::INPUT_OUTPUT,
        COPY_FROM_PARENT,
        &CreateWindowAux::new(),
    )?;
    Ok(pencere)
}

#[cfg(test)]
mod testler {
    use super::*;
    use std::sync::mpsc;
    use x11rb::protocol::Event;
    use x11rb::protocol::xproto::{EventMask, PropMode, SelectionNotifyEvent};
    use x11rb::wrapper::ConnectionExt as _;

    /// `secim` adlı X11 seçimini sahiplenir, tek TARGETS isteğini yanıtlar.
    fn sahip(secim: &'static str, turler: &'static [&'static str]) {
        let (hazir, bekle) = mpsc::channel();
        std::thread::spawn(move || {
            let (b, e) = x11rb::connect(None).unwrap();
            let atom = |ad: &str| {
                let c = b.intern_atom(false, ad.as_bytes()).unwrap();
                c.reply().unwrap().atom
            };
            let p = pencere_ac(&b, e).unwrap();
            b.set_selection_owner(p, atom(secim), CURRENT_TIME).unwrap();
            b.sync().unwrap();
            hazir.send(()).unwrap();
            loop {
                if let Event::SelectionRequest(i) = b.wait_for_event().unwrap() {
                    let liste: Vec<u32> = turler.iter().map(|t| atom(t)).collect();
                    b.change_property32(
                        PropMode::REPLACE,
                        i.requestor,
                        i.property,
                        AtomEnum::ATOM,
                        &liste,
                    )
                    .unwrap();
                    let yanit = SelectionNotifyEvent {
                        response_type: x11rb::protocol::xproto::SELECTION_NOTIFY_EVENT,
                        sequence: 0,
                        time: i.time,
                        requestor: i.requestor,
                        selection: i.selection,
                        target: i.target,
                        property: i.property,
                    };
                    b.send_event(false, i.requestor, EventMask::NO_EVENT, yanit)
                        .unwrap();
                    b.sync().unwrap();
                    return;
                }
            }
        });
        bekle.recv().unwrap();
    }

    #[test]
    fn gizli_isareti_bulunur() {
        sahip(
            "PANO_TEST_GIZLI",
            &["UTF8_STRING", "x-kde-passwordManagerHint"],
        );
        let k = kaynak("PANO_TEST_GIZLI").unwrap();
        assert!(k.gizli && !k.gnome);
    }

    #[test]
    fn isaretsiz_icerik_gizli_degil() {
        sahip("PANO_TEST_ACIK", &["UTF8_STRING", "text/plain"]);
        let k = kaynak("PANO_TEST_ACIK").unwrap();
        assert!(!k.gizli && !k.gnome);
    }

    #[test]
    fn sahipsiz_secim_gizli_degil() {
        let k = kaynak("PANO_TEST_SAHIPSIZ").unwrap();
        assert!(!k.gizli && !k.gnome);
    }

    #[test]
    fn ayni_istemcinin_pencereleri() {
        let maske = 0x1f_ffff;
        assert!(ayni_istemci(0x40_0004, 0x40_0001, maske));
        assert!(!ayni_istemci(0x420_0002, 0x40_0001, maske));
        assert!(!ayni_istemci(NONE, NONE, maske));
    }
}

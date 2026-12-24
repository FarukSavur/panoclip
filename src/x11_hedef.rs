//! "Gizli içerik" işaretini doğrudan X11'den okur.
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

type Sonuc<T> = Result<T, Box<dyn Error + Send + Sync>>;

/// Seçimin sahibi içeriği gizli diye işaretlemiş mi? Yanıtı beklerken durur,
/// ana iş parçacığında çağrılmamalıdır.
pub fn gizli_mi(secim: &str) -> Sonuc<bool> {
    let (b, ekran) = x11rb::connect(None)?;
    let secim = b.intern_atom(false, secim.as_bytes())?.reply()?.atom;
    let hedefler = b.intern_atom(false, b"TARGETS")?.reply()?.atom;
    let isaret = b
        .intern_atom(false, GIZLI_ISARETI.as_bytes())?
        .reply()?
        .atom;

    let pencere = pencere_ac(&b, ekran)?;
    b.convert_selection(pencere, secim, hedefler, hedefler, CURRENT_TIME)?;
    b.flush()?;

    let son = Instant::now() + BEKLEME;
    loop {
        match b.poll_for_event()? {
            Some(Event::SelectionNotify(o)) if o.property == NONE => return Ok(false),
            Some(Event::SelectionNotify(_)) => break,
            Some(_) => {}
            None if Instant::now() > son => return Err("pano sahibi yanıt vermedi".into()),
            None => std::thread::sleep(Duration::from_millis(2)),
        }
    }
    let yanit = b
        .get_property(false, pencere, hedefler, AtomEnum::ANY, 0, 4096)?
        .reply()?;
    Ok(yanit
        .value32()
        .is_some_and(|mut turler| turler.any(|t| t == isaret)))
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
        assert!(gizli_mi("PANO_TEST_GIZLI").unwrap());
    }

    #[test]
    fn isaretsiz_icerik_gizli_degil() {
        sahip("PANO_TEST_ACIK", &["UTF8_STRING", "text/plain"]);
        assert!(!gizli_mi("PANO_TEST_ACIK").unwrap());
    }

    #[test]
    fn sahipsiz_secim_gizli_degil() {
        assert!(!gizli_mi("PANO_TEST_SAHIPSIZ").unwrap());
    }
}

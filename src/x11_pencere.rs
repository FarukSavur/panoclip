//! Pencereyi doğrudan X11 ile yerleştirir. GTK4 konum belirlemeye izin vermez.

use crate::durum::{Dikdortgen, imlec_konumu};
use crate::x11_hedef::Sonuc;
use std::time::{Duration, Instant};
use x11rb::connection::Connection;
use x11rb::protocol::randr::ConnectionExt as _;
use x11rb::protocol::xproto::{
    ClientMessageEvent, ConfigureWindowAux, ConnectionExt as _, EventMask, MapState,
};

const EKLE: u32 = 1;
const KAYNAK_UYGULAMA: u32 = 1;

/// GNOME'un pencereyi ekrana koymasını bekleme süresi.
const BEKLEME: Duration = Duration::from_millis(500);

/// Konumun kesinleşmiş sayılması için değişmeden kalması gereken süre.
const YERLESME: Duration = Duration::from_millis(100);

/// Gösterilen pencereyi imlecin altına taşır ve diğerlerinin üstünde tutar.
/// Pencere ekrana gelene kadar bekler, ana iş parçacığında çağrılmamalıdır.
pub fn imlece_tasi(pencere: u32) -> Sonuc<()> {
    let (b, ekran) = x11rb::connect(None)?;
    let kok = b.setup().roots[ekran].root;

    let son = Instant::now() + BEKLEME;
    while b.get_window_attributes(pencere)?.reply()?.map_state != MapState::VIEWABLE {
        if Instant::now() > son {
            return Err("window was not mapped".into());
        }
        std::thread::sleep(Duration::from_millis(3));
    }

    let i = b.query_pointer(kok)?.reply()?;
    let imlec = (i32::from(i.root_x), i32::from(i.root_y));
    let monitorler = b.randr_get_monitors(kok, true)?.reply()?.monitors;
    let monitor = monitorler
        .iter()
        .map(|m| Dikdortgen {
            x: m.x.into(),
            y: m.y.into(),
            en: m.width.into(),
            boy: m.height.into(),
        })
        .find(|m| m.icerir(imlec))
        .ok_or("no monitor under the pointer")?;

    let durum = b.intern_atom(false, b"_NET_WM_STATE")?.reply()?.atom;
    let ustte = b.intern_atom(false, b"_NET_WM_STATE_ABOVE")?.reply()?.atom;
    let ileti = ClientMessageEvent::new(32, pencere, durum, [EKLE, ustte, 0, KAYNAK_UYGULAMA, 0]);
    let hedef = EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY;
    b.send_event(false, kok, hedef, ileti)?;

    // GNOME açılış sırasında kendi konumunu yeniden yazabilir. Konum bir süre
    // değişmeden kalana kadar istek yinelenir.
    let son = Instant::now() + BEKLEME;
    let mut yerinde: Option<Instant> = None;
    while Instant::now() < son {
        // İlk açılışta boyut da sonradan kesinleşir.
        let g = b.get_geometry(pencere)?.reply()?;
        let boyut = (g.width.into(), g.height.into());
        let (x, y) = imlec_konumu(imlec, boyut, monitor);
        let k = b.translate_coordinates(pencere, kok, 0, 0)?.reply()?;
        if (i32::from(k.dst_x), i32::from(k.dst_y)) != (x, y) {
            yerinde = None;
            b.configure_window(pencere, &ConfigureWindowAux::new().x(x).y(y))?;
            b.flush()?;
        } else if yerinde.get_or_insert_with(Instant::now).elapsed() > YERLESME {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    Ok(())
}

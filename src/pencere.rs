//! Pano penceresi: liste, arama, süzgeç ve öğe işlemleri.

use crate::depo::{Depo, DepoHatasi, Oge};
use crate::dil::metinler;
use crate::durum::{BekleyenSilmeler, acilmali, odak_kaybinda_kapanir};
use crate::icerik::Tur;
use crate::izleyici::simdi_ms;
use crate::satir;
use crate::uygulama::{odak_kipi, one_getir, wayland_mi};
use adw::prelude::*;
use gtk::glib::clone;
use gtk::{gdk, gio, glib};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};

/// Satır kurmak pahalıdır (200 satır yaklaşık 0,4 sn). Liste bu kadar satırla
/// açılır, kaydırdıkça aynı sayıda uzar.
const SATIR_PARCASI: usize = 30;
const GERI_AL_SANIYE: u32 = 5;
const KOPYALANDI_SURESI: Duration = Duration::from_millis(1500);
/// Düğme adları `Metinler::suzgecler` içinde aynı sıradadır.
const SUZGECLER: [Option<Tur>; 4] = [
    None,
    Some(Tur::Baglanti),
    Some(Tur::Goruntu),
    Some(Tur::Metin),
];

pub struct Pencere {
    pencere: adw::ApplicationWindow,
    arama: gtk::SearchEntry,
    duraklat: gtk::Button,
    suzgecler: Vec<gtk::ToggleButton>,
    afis: adw::Banner,
    yigin: gtk::Stack,
    bos: adw::StatusPage,
    kaydirma: gtk::ScrolledWindow,
    liste: gtk::ListBox,
    bildirimler: adw::ToastOverlay,
    /// Tıklanan satırın üstünde çıkan "Kopyalandı" ipucu.
    kopyalandi: gtk::Popover,
    kopyalandi_sayaci: RefCell<Option<glib::SourceId>>,
    /// Depo açılamadıysa `None`.
    depo: Option<Rc<Depo>>,
    /// Listedeki satırlarla aynı sırada. Sondakilerin satırı henüz kurulmamış olabilir.
    ogeler: RefCell<Vec<Oge>>,
    satir_sayisi: Cell<usize>,
    suzgec: Cell<Option<Tur>>,
    bekleyen: RefCell<BekleyenSilmeler>,
    silme_bildirimleri: RefCell<Vec<adw::Toast>>,
    odak_kaybi: Cell<Option<Instant>>,
}

impl Pencere {
    pub fn yeni(app: &adw::Application, depo: Result<Rc<Depo>, DepoHatasi>) -> Rc<Pencere> {
        let arama = gtk::SearchEntry::builder()
            .placeholder_text(metinler().ara)
            .hexpand(true)
            .build();
        let duraklat = gtk::Button::new();
        let baslik = adw::HeaderBar::builder()
            .title_widget(&arama)
            .show_start_title_buttons(false)
            .show_end_title_buttons(false)
            .build();
        baslik.pack_end(&duraklat);

        let suzgec_kutusu = gtk::Box::builder()
            .css_classes(["linked"])
            .homogeneous(true)
            .margin_start(10)
            .margin_end(10)
            .margin_bottom(6)
            .build();
        let mut suzgecler: Vec<gtk::ToggleButton> = Vec::new();
        for ad in metinler().suzgecler {
            let d = gtk::ToggleButton::builder().label(ad).hexpand(true).build();
            d.set_group(suzgecler.first());
            suzgec_kutusu.append(&d);
            suzgecler.push(d);
        }

        let afis = adw::Banner::new("");
        let liste = gtk::ListBox::builder()
            .selection_mode(gtk::SelectionMode::Browse)
            .css_classes(["navigation-sidebar"])
            .build();
        liste.set_header_func(bolum_basligi);
        let kaydirma = gtk::ScrolledWindow::builder()
            .hscrollbar_policy(gtk::PolicyType::Never)
            .child(&liste)
            .build();
        let bos = adw::StatusPage::builder()
            .icon_name("edit-paste-symbolic")
            .css_classes(["compact"])
            .build();
        let yigin = gtk::Stack::builder().vexpand(true).build();
        yigin.add_named(&kaydirma, Some("liste"));
        yigin.add_named(&bos, Some("bos"));
        let bildirimler = adw::ToastOverlay::new();
        bildirimler.set_child(Some(&yigin));
        // Satıra değil yığına bağlıdır: liste yenilenince satırlar yok olur.
        let kopyalandi = gtk::Popover::builder()
            .child(&gtk::Label::new(Some(metinler().kopyalandi)))
            .autohide(false)
            .can_focus(false)
            .can_target(false)
            .position(gtk::PositionType::Top)
            .build();
        kopyalandi.set_parent(&yigin);

        let govde = adw::ToolbarView::new();
        govde.add_top_bar(&baslik);
        govde.add_top_bar(&suzgec_kutusu);
        govde.add_top_bar(&afis);
        govde.set_content(Some(&bildirimler));

        let pencere = adw::ApplicationWindow::builder()
            .application(app)
            .title("Pano")
            .default_width(480)
            .default_height(640)
            .hide_on_close(true)
            .content(&govde)
            .build();

        let (depo, hata) = match depo {
            Ok(depo) => (Some(depo), None),
            Err(hata) => (None, Some(hata)),
        };
        if let Some(hata) = hata {
            bos.set_icon_name(Some("dialog-error-symbolic"));
            bos.set_title(metinler().gecmis_acilamadi);
            bos.set_description(Some(&glib::markup_escape_text(&hata.to_string())));
            yigin.set_visible_child_name("bos");
            for parca in [arama.upcast_ref::<gtk::Widget>(), duraklat.upcast_ref()] {
                parca.set_sensitive(false);
            }
            suzgec_kutusu.set_sensitive(false);
        }

        let p = Rc::new(Pencere {
            pencere,
            arama,
            duraklat,
            suzgecler,
            afis,
            yigin,
            bos,
            kaydirma,
            liste,
            bildirimler,
            kopyalandi,
            kopyalandi_sayaci: RefCell::default(),
            depo,
            ogeler: RefCell::default(),
            satir_sayisi: Cell::new(0),
            suzgec: Cell::new(None),
            bekleyen: RefCell::default(),
            silme_bildirimleri: RefCell::default(),
            odak_kaybi: Cell::new(None),
        });
        p.bagla();
        p.kayit_durumunu_goster();
        p
    }

    /// Kısayolun yaptığı iş: kapalıysa açar, açıksa kapatır.
    pub fn ac_kapat(&self) {
        let kapanali = self.odak_kaybi.take().map(|an| an.elapsed());
        if !acilmali(self.pencere.is_visible(), kapanali) {
            self.pencere.set_visible(false);
            return;
        }
        self.arama.set_text("");
        self.suzgecler[0].set_active(true);
        self.kayit_durumunu_goster();
        self.yenile(false);
        self.arama.grab_focus();
        one_getir(&self.pencere);
    }

    /// İzleyici bir öğe kaydettiğinde çağrılır.
    pub fn oge_eklendi(&self, id: i64) {
        // Silinmeyi bekleyen içerik yeniden kopyalandıysa artık silinmez.
        self.bekleyen.borrow_mut().iptal(id);
        if self.pencere.is_visible() {
            self.yenile(true);
        }
    }

    /// "Geri al" süresi dolmamış bütün silmeleri uygular.
    pub fn silmeleri_bitir(&self) {
        let bekleyenler = self.bekleyen.borrow_mut().hepsini_al();
        for id in bekleyenler {
            self.kalici_sil(id);
        }
        let bildirimler = self.silme_bildirimleri.take();
        bildirimler.iter().for_each(adw::Toast::dismiss);
    }

    fn bagla(self: &Rc<Self>) {
        self.arama.connect_changed(clone!(
            #[weak(rename_to = p)]
            self,
            move |_| p.yenile(false)
        ));
        self.arama.connect_activate(clone!(
            #[weak(rename_to = p)]
            self,
            move |_| {
                if let Some(satir) = p.liste.selected_row()
                    && p.kopyala(satir.index())
                {
                    p.pencere.set_visible(false);
                }
            }
        ));
        self.liste.connect_row_activated(clone!(
            #[weak(rename_to = p)]
            self,
            move |_, satir| {
                if p.kopyala(satir.index()) {
                    p.kopyalandi_goster(satir);
                }
                // Odak satırda kalırsa yazmak aramaz.
                p.arama.grab_focus();
            }
        ));
        for (dugme, tur) in self.suzgecler.iter().zip(SUZGECLER) {
            // Odak düğmede kalırsa Enter kopyalamaz, yazmak aramaz.
            dugme.connect_clicked(clone!(
                #[weak(rename_to = p)]
                self,
                move |_| {
                    p.arama.grab_focus();
                }
            ));
            dugme.connect_toggled(clone!(
                #[weak(rename_to = p)]
                self,
                move |dugme| {
                    if dugme.is_active() {
                        p.suzgec.set(tur);
                        p.yenile(false);
                    }
                }
            ));
        }
        self.duraklat.connect_clicked(clone!(
            #[weak(rename_to = p)]
            self,
            move |_| {
                p.depoyla(|depo| depo.duraklat(!depo.duraklatildi()?));
                p.kayit_durumunu_goster();
                p.arama.grab_focus();
            }
        ));

        self.kaydirma.vadjustment().connect_value_changed(clone!(
            #[weak(rename_to = p)]
            self,
            move |ayar| {
                p.kopyalandi_gizle();
                if ayar.value() + 2.0 * ayar.page_size() >= ayar.upper() {
                    p.satirlari_uzat(p.satir_sayisi.get() + SATIR_PARCASI);
                }
            }
        ));

        let tuslar = gtk::EventControllerKey::new();
        tuslar.set_propagation_phase(gtk::PropagationPhase::Capture);
        tuslar.connect_key_pressed(clone!(
            #[weak(rename_to = p)]
            self,
            #[upgrade_or]
            glib::Propagation::Proceed,
            move |_, tus, _, _| {
                match tus {
                    gdk::Key::Escape => p.pencere.set_visible(false),
                    gdk::Key::Down | gdk::Key::KP_Down => p.secimi_kaydir(1),
                    gdk::Key::Up | gdk::Key::KP_Up => p.secimi_kaydir(-1),
                    _ => return glib::Propagation::Proceed,
                }
                glib::Propagation::Stop
            }
        ));
        self.pencere.add_controller(tuslar);

        self.pencere.connect_is_active_notify(clone!(
            #[weak(rename_to = p)]
            self,
            move |pencere| {
                if !pencere.is_active()
                    && pencere.is_visible()
                    && odak_kaybinda_kapanir(&odak_kipi())
                {
                    p.odak_kaybi.set(Some(Instant::now()));
                    pencere.set_visible(false);
                }
            }
        ));
        self.pencere.connect_hide(clone!(
            #[weak(rename_to = p)]
            self,
            move |_| {
                p.kopyalandi_gizle();
                p.silmeleri_bitir();
            }
        ));

        self.eylem_ekle("sabitle", |p, id| {
            let sabit = p.ogeler.borrow().iter().any(|o| o.id == id && o.sabit);
            p.depoyla(|depo| depo.sabitle(id, !sabit));
            p.yenile(true);
        });
        self.eylem_ekle("sil", Pencere::silmeye_al);
    }

    fn eylem_ekle(self: &Rc<Self>, ad: &str, is: fn(&Rc<Self>, i64)) {
        let eylem = gio::SimpleAction::new(ad, Some(glib::VariantTy::INT64));
        eylem.connect_activate(clone!(
            #[weak(rename_to = p)]
            self,
            move |_, id| {
                if let Some(id) = id.and_then(|id| id.get::<i64>()) {
                    is(&p, id);
                    // Basılan düğme yenilenen listeyle yok oldu.
                    p.arama.grab_focus();
                }
            }
        ));
        self.pencere.add_action(&eylem);
    }

    fn silmeye_al(self: &Rc<Self>, id: i64) {
        self.bekleyen.borrow_mut().ekle(id);
        self.yenile(true);
        let bildirim = adw::Toast::builder()
            .title(metinler().silindi)
            .button_label(metinler().geri_al)
            .timeout(GERI_AL_SANIYE)
            .priority(adw::ToastPriority::High)
            .build();
        bildirim.connect_button_clicked(clone!(
            #[weak(rename_to = p)]
            self,
            move |_| {
                p.bekleyen.borrow_mut().iptal(id);
                p.yenile(true);
                p.arama.grab_focus();
            }
        ));
        bildirim.connect_dismissed(clone!(
            #[weak(rename_to = p)]
            self,
            move |bildirim| {
                p.silme_bildirimleri.borrow_mut().retain(|b| b != bildirim);
                let bekliyordu = p.bekleyen.borrow_mut().kesinlestir(id);
                if bekliyordu {
                    p.kalici_sil(id);
                }
            }
        ));
        self.silme_bildirimleri.borrow_mut().push(bildirim.clone());
        self.bildirimler.add_toast(bildirim);
    }

    fn kalici_sil(&self, id: i64) {
        self.depoyla(|depo| depo.sil(id));
    }

    /// Öğeyi panoya koyar. Olmazsa bildirir ve `false` döndürür.
    fn kopyala(&self, sira: i32) -> bool {
        let Some(oge) = self.ogeler.borrow().get(sira as usize).cloned() else {
            return false;
        };
        let pano = self.pencere.clipboard();
        if let Some(yol) = &oge.goruntu {
            let Ok(veri) = std::fs::read(yol) else {
                self.bildir(metinler().goruntu_yok);
                return false;
            };
            let icerik =
                gdk::ContentProvider::for_bytes("image/png", &glib::Bytes::from_owned(veri));
            if pano.set_content(Some(&icerik)).is_err() {
                self.bildir(metinler().kopyalanamadi);
                return false;
            }
        } else {
            let Some(Some(metin)) = self.depoyla(|depo| depo.tam_metin(oge.id)) else {
                return false;
            };
            pano.set_text(&metin);
        }
        self.depoyla(|depo| {
            if depo.duraklatildi()? {
                return Ok(());
            }
            depo.basa_al(oge.id, simdi_ms())
        });
        true
    }

    /// Satırın yerini gösterir. Liste yenilenmez, yoksa satır imlecin altından kayar.
    fn kopyalandi_goster(self: &Rc<Self>, satir: &gtk::ListBoxRow) {
        self.kopyalandi_gizle();
        let Some(yer) = satir.compute_bounds(&self.yigin) else {
            return;
        };
        self.kopyalandi.set_pointing_to(Some(&gdk::Rectangle::new(
            yer.x() as i32,
            yer.y() as i32,
            yer.width() as i32,
            yer.height() as i32,
        )));
        self.kopyalandi.popup();
        let sayac = glib::timeout_add_local_once(
            KOPYALANDI_SURESI,
            clone!(
                #[weak(rename_to = p)]
                self,
                move || {
                    p.kopyalandi_sayaci.take();
                    p.kopyalandi.popdown();
                }
            ),
        );
        self.kopyalandi_sayaci.replace(Some(sayac));
    }

    fn kopyalandi_gizle(&self) {
        if let Some(sayac) = self.kopyalandi_sayaci.take() {
            sayac.remove();
        }
        self.kopyalandi.popdown();
    }

    /// Listeyi depodan yeniden kurar. `koru`: seçili öğe seçili kalır.
    fn yenile(&self, koru: bool) {
        let arama = self.arama.text();
        let Some(mut yeni) = self.depoyla(|depo| depo.listele(self.suzgec.get(), &arama)) else {
            return;
        };
        yeni.retain(|o| !self.bekleyen.borrow().var_mi(o.id));

        let onceki_sira = self.liste.selected_row().map_or(0, |s| s.index() as usize);
        let secili = self.ogeler.borrow().get(onceki_sira).map(|o| o.id);
        let sira = if koru {
            // Seçili öğe gittiyse aynı sıradaki komşusu seçilir.
            yeni.iter()
                .position(|o| Some(o.id) == secili)
                .unwrap_or(onceki_sira.min(yeni.len().saturating_sub(1)))
        } else {
            0
        };

        let gereken = if koru {
            self.satir_sayisi.get().max(sira + 1)
        } else {
            SATIR_PARCASI
        };
        self.liste.remove_all();
        self.satir_sayisi.set(0);
        self.bos
            .set_title(if arama.trim().is_empty() && self.suzgec.get().is_none() {
                metinler().bos_gecmis
            } else {
                metinler().sonuc_yok
            });
        let sayfa = if yeni.is_empty() { "bos" } else { "liste" };
        self.yigin.set_visible_child_name(sayfa);
        self.ogeler.replace(yeni);
        self.satirlari_uzat(gereken.max(SATIR_PARCASI));
        self.liste
            .select_row(self.liste.row_at_index(sira as i32).as_ref());
        if !koru {
            self.kaydirma.vadjustment().set_value(0.0);
        }
    }

    /// Kurulu satır sayısını en az `hedef`e (öğe sayısı yetiyorsa) çıkarır.
    fn satirlari_uzat(&self, hedef: usize) {
        let simdi = simdi_ms();
        let ogeler = self.ogeler.borrow();
        let kurulu = self.satir_sayisi.get();
        for oge in ogeler.iter().take(hedef).skip(kurulu) {
            self.liste.append(&satir::yeni(oge, simdi));
        }
        self.satir_sayisi.set(kurulu.max(hedef.min(ogeler.len())));
    }

    fn secimi_kaydir(&self, adim: i32) {
        let simdiki = self.liste.selected_row().map_or(-1, |s| s.index());
        if simdiki + adim >= self.satir_sayisi.get() as i32 {
            self.satirlari_uzat(self.satir_sayisi.get() + SATIR_PARCASI);
        }
        let Some(satir) = self.liste.row_at_index((simdiki + adim).max(0)) else {
            return;
        };
        self.liste.select_row(Some(&satir));
        if let Some(yer) = satir.compute_bounds(&self.liste) {
            let ust = if satir.index() == 0 {
                0.0
            } else {
                f64::from(yer.y())
            };
            let alt = f64::from(yer.y() + yer.height());
            self.kaydirma.vadjustment().clamp_page(ust, alt);
        }
    }

    fn kayit_durumunu_goster(&self) {
        let Some(durdu) = self.depoyla(|depo| depo.duraklatildi()) else {
            return;
        };
        let m = metinler();
        let (simge, ad, ipucu) = if durdu {
            ("media-playback-start-symbolic", m.surdur, m.surdur_ipucu)
        } else {
            (
                "media-playback-pause-symbolic",
                m.duraklat,
                m.duraklat_ipucu,
            )
        };
        let icerik = adw::ButtonContent::builder()
            .icon_name(simge)
            .label(ad)
            .build();
        self.duraklat.set_child(Some(&icerik));
        self.duraklat.set_tooltip_text(Some(ipucu));
        let wayland = wayland_mi();
        self.afis
            .set_title(if wayland { m.wayland } else { m.duraklatildi });
        self.afis.set_revealed(wayland || durdu);
    }

    /// Depo işini yapar. Hata olursa bildirir ve `None` döndürür.
    fn depoyla<T>(&self, is: impl FnOnce(&Depo) -> Result<T, DepoHatasi>) -> Option<T> {
        match is(self.depo.as_deref()?) {
            Ok(sonuc) => Some(sonuc),
            Err(hata) => {
                eprintln!("pano: {hata}");
                self.bildir(metinler().gecmise_erisilemedi);
                None
            }
        }
    }

    fn bildir(&self, ileti: &str) {
        self.bildirimler.add_toast(adw::Toast::new(ileti));
    }
}

fn bolum_basligi(satir: &gtk::ListBoxRow, onceki: Option<&gtk::ListBoxRow>) {
    let sabit = satir.has_css_class(satir::SABIT_SINIFI);
    if onceki.is_some_and(|o| o.has_css_class(satir::SABIT_SINIFI) == sabit) {
        satir.set_header(gtk::Widget::NONE);
        return;
    }
    let baslik = gtk::Label::builder()
        .label(if sabit {
            metinler().sabitlenenler
        } else {
            metinler().gecmis
        })
        .xalign(0.0)
        .margin_start(10)
        .margin_top(10)
        .margin_bottom(4)
        .css_classes(["heading", "dim-label"])
        .build();
    satir.set_header(Some(&baslik));
}

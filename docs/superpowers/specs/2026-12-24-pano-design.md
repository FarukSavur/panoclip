# Pano: tasarım

Tarih: 2026-12-24
Durum: onaylandı (2026-12-24)

İşaretler: **[K]** kullanıcının kararı veya isteği, **[Ö]** geliştiricinin önerisi (kullanıcı değiştirebilir).

## Amaç

Zorin OS için bir pano geçmişi uygulaması. Kopyalanan bağlantılar, metinler ve alınan ekran görüntüleri kaybolmaz. Kullanıcı bir kısayolla panoyu açar, yeni, eski veya sabitlenmiş bir içeriği seçip yeniden kopyalar.

## Hedefler

- [K] Kopyalanan tüm metinler, bağlantılar ve ekran görüntüleri otomatik kaydedilir.
- [K] Bir klavye kısayolu panoyu ekranda açar.
- [K] Yeni, eski ve sabitlenmiş içerikler buradan yeniden kopyalanır.
- [K] Zorin OS ile uyumlu çalışır. Dil Rust'tır.
- [Ö] Pencere, kısayola basınca hissedilir bir gecikme olmadan açılır.
- [Ö] Veriler yalnızca bu bilgisayarda kalır. Uygulama ağa hiç bağlanmaz.

## Kapsam dışı (ilk sürüm)

- [Ö] Wayland oturumu. GNOME 46, arka plandaki uygulamaya pano izleme izni vermez.
- [Ö] Seçilen öğeyi otomatik yapıştırma.
- [Ö] Cihazlar arası eşitleme, şifreli depolama, ayarlar penceresi.
- [Ö] Zengin metin biçimini (HTML) koruma. Metin düz kaydedilir.
- [Ö] Fareyle seçilen metni (X11 PRIMARY) kaydetme. Yalnızca kopyalama (CLIPBOARD) izlenir.

## Olmaması gerekenler

- Sabitlenmiş bir öğenin kendiliğinden silinmesi.
- Kayıt duraklatılmışken herhangi bir şeyin kaydedilmesi.
- Pano içeriğinin günlüklere (log) yazılması.

## Ortam

Zorin OS 18.2 (Ubuntu 24.04 tabanlı), GNOME 46, X11. Rust 1.100.1, GTK 4.14.5, libadwaita 1.5.0 kurulu.

## Yaklaşımlar

| Yol | Artısı | Eksisi |
|---|---|---|
| **A. Tek Rust programı, hep açık (seçildi) [K]** | Pencere beklemeden açılır, tek parça | GTK sürekli bellekte |
| B. Ayrı izleyici + pencere | Boşta en az RAM | Pencere gecikmeli açılır, iki parça uyumu |
| C. GNOME eklentisi | Wayland'de de çalışır | JavaScript, GNOME sürümüyle bozulabilir |

A seçildi: pano gün içinde sık açılacak, açılış hızı en çok hissedilen şey.

## Yapı

Tek program (`pano`), tek örnek. `GtkApplication` tek örnek düzeneğini D-Bus üzerinden sağlar.

- `pano --arka-plan`: servisi penceresiz başlatır. Oturum açılışında bu çalışır.
- `pano`: çalışan örneğe "pencereyi aç/kapat" iletir. Çalışan örnek yoksa başlatır ve pencereyi açar.

Birimler:

- **izleyici:** GDK panosunun `changed` sinyalini dinler, içeriği okur, depoya verir.
- **siniflandirici:** içeriğin türünü belirler (saf fonksiyon, arayüzden bağımsız).
- **depo:** SQLite ve görüntü dosyaları. Ekleme, listeleme, arama, sabitleme, silme, sınır uygulama. GTK'ye bağımlı değildir.
- **pencere:** listeyi gösterir, kullanıcı işlemlerini depoya iletir.

## Kaydetme kuralları [Ö]

1. Panoda düz metin varsa metin kaydedilir. Düz metin yoksa ve görüntü varsa görüntü PNG olarak kaydedilir. (LibreOffice gibi programlar ikisini birden sunar, orada istenen metindir.)
2. Baş ve sondaki boşluklar atıldığında tamamı tek bir `http://` veya `https://` adresi olan metin **bağlantı** sayılır. Diğerleri **metin**dir. Metnin kendisi değiştirilmeden saklanır.
3. Yalnızca boşluktan oluşan metin kaydedilmez.
4. Aynı içerik yeniden kopyalanırsa ikinci kayıt oluşmaz. Var olan öğenin zamanı güncellenir ve öğe başa geçer. Karşılaştırma SHA-256 özetiyle yapılır.
5. Pano, `x-kde-passwordManagerHint` türünü sunuyorsa içerik kaydedilmez. Bazı parola yöneticileri şifreleri böyle işaretler.
6. 1 MB'tan büyük metin ve 50 MB'tan büyük görüntü kaydedilmez.
7. Uygulamanın kendi kopyaladığı öğe yeni kayıt oluşturmaz, yalnızca başa geçer.
8. Dosya yöneticisinden kopyalanan dosyalar, sundukları düz metin (dosya yolu) olarak kaydedilir.

Ekran görüntüsü: GNOME'un `Print` aracı görüntüyü panoya da koyar, bu yolla yakalanır. Yalnızca dosyaya kaydeden araçların görüntüleri yakalanmaz.

Uygulama başladığında panoda zaten bulunan içerik kaydedilmez, yalnızca sonraki kopyalamalar kaydedilir.

Kayıt duraklatılmışken pencereden eski bir öğe yine kopyalanabilir. Bu, listenin sırasını değiştirmez.

## Saklama [Ö]

- Yer: `~/.local/share/pano/`. Metin ve bilgiler `pano.db`, görüntüler `goruntuler/<ozet>.png`.
- Klasör izni 0700, dosya izni 0600.
- Sabitlenmemiş öğelerden en yeni 200'ü tutulur. Sabitlenenler bu sayıya girmez ve silinmez. Sınırı aşan eski öğeler geri getirilemez. Sayı kodda tek bir sabittir.
- Sabitlemesi kaldırılan öğe geçmişe kendi zamanıyla döner, sınır hemen uygulanır.
- Öğe silinince görüntü dosyası da silinir.
- Kaynak kod `pano` çalışma klasöründe, kullanıcı verisi ondan ayrı durur.

## Pencere

```
┌──────────────────────────────────┐
│ 🔍 Ara...              ⏸ Duraklat│
│ [Tümü] [Bağlantı] [Görüntü] [Metin]
├──────────────────────────────────┤
│ SABİTLENENLER                    │
│ 🔗 https://github.com/...   📌 🗑 │
├──────────────────────────────────┤
│ GEÇMİŞ                           │
│ 🖼 [küçük resim]  2 dk önce  📌 🗑 │
│ 📝 Toplantı notu: ...        📌 🗑 │
└──────────────────────────────────┘
```

- [Ö] Yaklaşık 480x640, sistemin açık/koyu temasına uyar, arayüz sistem dilini izler: Türkçe sistemde Türkçe, diğerlerinde İngilizce.
- [Ö] Açılınca arama kutusu odaktadır, süzgeç "Tümü"dür, arama boştur, ilk öğe seçilidir.
- [Ö] Her iki bölüm de en yeniden eskiye sıralanır. Boş bölüm gizlenir.
- [Ö] Arama metin ve bağlantı içeriğinde, büyük/küçük harf ayırmadan çalışır. `I/ı` ve `İ/i` Türkçe kurala göre eşleşir. Arama doluyken görüntüler listelenmez.
- [Ö] Tıklama veya `Enter`: öğe kopyalanır, pencere kapanır. `↑` `↓`: gezinme. `Esc`, kısayola yeniden basma veya başka pencereye geçme: kapatır. GNOME'da odak fareyi izliyorsa (`focus-mode` `sloppy`/`mouse`) odak kaybı kapatmaz: pencere imlecin altında açılır ve üstte kalır.
- [Ö] Sil düğmesi sormadan siler. Birkaç saniye "Geri al" seçeneği görünür. Bu, sabitlenmiş öğeler için de geçerlidir. Pencere kapanırsa silme kesinleşir.
- [Ö] "Duraklat" kaydı durdurur ve pencerenin üstünde belirgin bir uyarı gösterir. Durum, bilgisayar yeniden başlasa da korunur. Duraklatılmışken kopyalananlar devam edince de kaydedilmez.
- [Ö] Liste boşken kısa bir açıklama gösterilir.

## Kısayol ve kurulum

- [Ö] Kısayol `Super+V`. GNOME'un özel kısayol ayarına eklenir ve `pano` komutunu çalıştırır.
- [Ö] `Super+V` şu an bildirim panelini açıyor. Kurulum onu yalnızca bu tuştan ayırır, `Super+M` kalır.
- [Ö] `kur.sh`: programı derler, `~/.local/bin/pano` olarak kurar, oturum açılışına ekler, kısayolu tanımlar, servisi başlatır. Yönetici yetkisi istemez. Yeniden çalıştırmak güvenlidir, var olan özel kısayollara dokunmaz.
- [Ö] `kaldir.sh`: bunları geri alır, `Super+V`'yi bildirim paneline döndürür. Geçmişi silmez, yerini söyler.

## Hata durumları [Ö]

- Pano okunamazsa o içerik atlanır, uygulama çalışmayı sürdürür.
- Veritabanı açılamazsa bozuk dosya silinmez. Pencerede hata gösterilir.
- Görüntü dosyası kayıpsa öğe "görüntü bulunamadı" olarak görünür ve silinebilir.
- Wayland oturumunda pencere, kaydın bu oturumda desteklenmediğini söyler.

## Doğrulama

- Sınıflandırıcı ve depo için otomatik testler: tür ayrımı, yineleme, 200 sınırı, sabitlenenin korunması, silme, Türkçe arama.
- Gerçek X11 oturumunda elle denetim: tarayıcıdan bağlantı, `Print` ile görüntü, yeniden kopyalayıp başka programa yapıştırma, duraklatma, oturumu yeniden açma.
- **Erken denenecek risk:** pencere kısayolla açılınca klavye odağını almalı. GNOME odak çalmayı engelleyebilir. İlk iş olarak bu denenir.

## Geliştiriciye bırakılanlar

Kütüphane seçimi (Rust GTK ve SQLite bağları), veritabanı şeması, dosya düzeni, küçük resim boyutu ve önbelleği, simgeler.

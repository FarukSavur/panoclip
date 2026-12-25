# Pano

Zorin OS için pano geçmişi. Kopyaladığın metinleri, bağlantıları ve ekran
görüntülerini saklar. `Super+V` ile açılır, seçtiğin öğeyi yeniden kopyalar.

## Kurulum

Gerekenler: Rust ve `sudo apt install libgtk-4-dev libadwaita-1-dev`.

```bash
./kur.sh
```

Oturum açılışında kendiliğinden başlar, uygulama menüsünde de görünür. `Super+V` bildirim panelinden alınır,
bildirim paneli `Super+M` ile açılmaya devam eder.

## Kullanım

| Tuş | İş |
|---|---|
| `Super+V` | Aç / kapat |
| Yazmak | Ara |
| `↑` `↓` | Gezin |
| `Enter` veya tıklama | Kopyala ve kapat |
| `Esc` | Kapat |

Başka bir pencereye geçince de kapanır. GNOME'da odak fareyi izliyorsa
(`focus-mode` `sloppy` veya `mouse`) imlecin altında açılır ve sen kapatana
kadar üstte kalır.

- Sabitlenmemiş en yeni 200 öğe tutulur. Sabitlenenler kendiliğinden silinmez.
- "Duraklat", sen sürdürene kadar kaydı durdurur.
- 1 MB'tan büyük metin ve 50 MB'tan büyük görüntü kaydedilmez.
- Yalnızca X11 oturumunda çalışır.

## Gizlilik

Geçmiş yalnızca bu bilgisayarda, `~/.local/share/pano` içinde durur. Uygulama
ağa bağlanmaz.

**Geçmiş şifrelenmez.** Kopyaladığın şifreler de kaydedilebilir. Yalnızca parola
yöneticisinin gizli diye işaretlediği içerik atlanır. Dosyaları senin kullanıcı
hesabın dışındaki hesaplar okuyamaz.

## Kaldırma

```bash
./kaldir.sh
```

Geçmiş silinmez. Onu da silmek için `~/.local/share/pano` klasörünü sil.

## Geliştirme

```bash
cargo test
python3 -m unittest discover -s betik
```

`PANO_VERI_KLASORU` değişkeni, denemelerde başka bir veri klasörü kullandırır.

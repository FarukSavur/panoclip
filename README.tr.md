<div align="center">

<img src="simge/io.pano.Pano.svg" width="112" alt="Panoclip ikonu">

# panoclip

**Zorin OS ve X11 üzerinde GNOME için hızlı pano geçmişi.**

Kopyaladığın her şey tek kısayol uzağında. Rust, GTK4 ve libadwaita ile yazıldı.

[English](README.md) | Türkçe

<img src="docs/images/screenshot.png" width="480" alt="Panoclip penceresi: üstte sabitlenenler, altında bağlantı, metin ve görüntülerden oluşan geçmiş">

</div>

## Özellikler

- Kopyaladığın **metin, bağlantı ve görüntüleri** saklar, GNOME ekran görüntüleri dahil.
- `Super+V` ile açılır. Seçtiğin öğeyi yeniden kopyalar.
- Yazdıkça **arar**. Bağlantı, görüntü veya metne göre süzer.
- **Sabitlediğin** öğeler kendiliğinden silinmez.
- Kaydı istediğin an **duraklatırsın**. Sildiğin öğeyi birkaç saniye içinde geri alabilirsin.
- Her şey bilgisayarında kalır: ağ bağlantısı, hesap ve telemetri yok.

Uygulama masaüstünde **Pano** adıyla görünür. Arayüz sistem dilini izler: Türkçe
sistemlerde **Türkçe**, diğerlerinde **İngilizce**.

## Gerekenler

| | |
|---|---|
| Masaüstü | **X11** oturumunda GNOME |
| Kitaplıklar | GTK 4.14 veya yenisi, libadwaita 1.5 veya yenisi |
| Derleme araçları | Rust 1.92 veya yenisi, C derleyicisi, Python 3 |

Zorin OS 18.2 (GNOME 46) üzerinde geliştirildi ve denendi. Bu koşulları sağlayan
Ubuntu 24.04 gibi dağıtımlarda da çalışması beklenir, ama denenmedi.

**Wayland desteklenmez.** GNOME 46, orada arka plandaki uygulamaların panoyu
izlemesine izin vermez. Geçmek için oturumu kapat, giriş ekranındaki dişli
simgesine tıkla ve X11 (Xorg) oturumunu seç.

## Kurulum

**Kolay yol:** [Farika](https://github.com/FarukSavur/farika)'yı kur, Pano kartındaki *Kur* düğmesine
tıkla. Güncellemeleri de o yapar, derleme gerekmez.

### Kaynaktan derleme

1. Derleme paketlerini kur:

   ```bash
   sudo apt install git build-essential pkg-config libgtk-4-dev libadwaita-1-dev
   ```

2. Rust yoksa [rustup.rs](https://rustup.rs) üzerinden kur.

3. Panoclip'i derle ve kur. Burada `sudo` kullanma, yalnızca senin kullanıcın için kurulur:

   ```bash
   git clone https://github.com/FarukSavur/panoclip.git
   cd panoclip
   ./kur.sh
   ```

İlk derleme birkaç dakika sürer. Bitince `Super+V`'ye bas.

<details>
<summary>Kurulum neleri değiştirir?</summary>

- Programı `~/.local/bin/pano` olarak kurar.
- Kullanıcın için uygulama menüsüne giriş, ikon ve otomatik başlatma ekler.
- `Super+V`'yi uygulamaya verir. GNOME bu kısayolla bildirim listesini açar, liste
  `Super+M` ile açılmaya devam eder.

</details>

### Güncelleme

```bash
git pull
./kur.sh
```

### Kaldırma

```bash
./kaldir.sh
```

Uygulamayı kaldırır ve `Super+V`'yi bildirim listesine geri verir. Geçmişin
`~/.local/share/pano` içinde kalır. Onu da silmek için bu klasörü sil.

## Kullanım

| Tuş | İş |
|---|---|
| `Super+V` | Aç / kapat |
| Yazmak | Ara |
| `↑` `↓` | Gezin |
| Tıklama | Kopyala, pencere açık kalır |
| `Enter` | Kopyala ve kapat |
| `Esc` | Kapat |

Başka bir pencereye geçince de kapanır. GNOME'da odak fareyi izliyorsa (`sloppy`
veya `mouse`) imlecin altında açılır ve sen kapatana kadar üstte kalır.

### Sınırlar

- En yeni 200 öğe tutulur. Sabitlenenler bu sayıya girmez.
- 1 MB'tan büyük metin ve 50 MB'tan büyük görüntü kaydedilmez.
- Metin, biçimi olmadan saklanır.

## Gizlilik

> [!WARNING]
> **Geçmiş şifrelenmez.** Kopyaladığın şifreler de kaydedilebilir.

- Parola yöneticisinin gizli diye işaretlediği içerik (`x-kde-passwordManagerHint`)
  atlanır. Her parola yöneticisi bu işareti koymaz. Emin değilsen kaydı duraklat
  veya öğeyi sil.
- `~/.local/share/pano` içindeki dosyaları yalnızca senin kullanıcı hesabın okuyabilir.
- Duraklatılmışken hiçbir şey kaydedilmez.

## Geliştirme

```bash
cargo test
python3 -m unittest discover -s betik
```

Bazı testler çalışan bir X11 oturumu ister. Denemelerde ayrı bir veri klasörü
kullanmak için `PANO_VERI_KLASORU` değişkenini ayarla.

Arayüz metinleri `src/dil.rs` içindedir. Yeni dil için oraya bir `Metinler` tablosu
daha ekle, dil kodunu da `dil_sec` içine yaz.

Hata bildirimleri ve katkılar için
[issue sayfasını](https://github.com/FarukSavur/panoclip/issues) kullanabilirsin.

## Lisans

[MIT](LICENSE)

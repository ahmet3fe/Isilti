# Işıltı

Monster Tulpar serisi dizüstü bilgisayarların klavye ışığını renk ve animasyonlarla yöneten Windows programı.
Sadece Monster Tulpar serisi için yazıldı; Monster Tulpar T6 V3.1 üzerinde denendi. Rust ile yazıldı. Kodun her yerinde, Rust bilmeyen birinin de anlayabileceği Türkçe açıklamalar var.

## Neler yapıyor

- 18 animasyon: nefes, gökkuşağı, ateş, kutup ışığı, şimşek, tuşa basınca parlayanlar ve diğerleri
- 24 hazır renk, ayrıca serbest renk seçimi
- Ekrandaki klavye, gerçek klavyeyle aynı anda aynı rengi gösterir
- Parlaklık ve hız ayarı
- Saatin yanında simge olarak çalışma, istenirse Windows ile açılma
- Son ayarları hatırlar

## Kurulum

[Releases](../../releases) kısmından `Isilti.exe` dosyasını indirip istediğin bir klasöre koyman yeterli.
Ayarlar aynı klasördeki `ayarlar.txt` dosyasında saklanır.

Gerekenler:

- Monster Tulpar serisi bir bilgisayar.
- Bilgisayarda Control Center kurulu olmalı. Işıltı onun sürücüsünü kullanır.
- Klavye tek parça RGB olmalı (bütün klavye tek renk yanar). Başka tipte klavyede program ışığa dokunmaz,
  pencerede sebebini yazar.

## Güvenlik

- Donanıma sadece klavye ışığı komutu gider. Fan, güç gibi ayarlara dokunulmaz.
- Control Center'ın ayarlarına hiçbir şey yazılmaz. Program kapanınca Control Center'da kayıtlı renk geri gelir.
- Tuş efektlerinde sadece "bir tuşa basıldı" bilgisi kullanılır. Hangi tuşa basıldığı saklanmaz, hiçbir yere yazılmaz.

## Koddan derleme

[Rust](https://rustup.rs) kurulu olmalı.

```
cd klavye_isigi
cargo build --release
```

Program `klavye_isigi/target/release/isilti.exe` olarak çıkar. Testler için: `cargo test`.

## Klasörler

| Klasör | İçinde ne var |
|---|---|
| `klavye_isigi` | Programın kendisi |
| `klavye_deneme` | Klavyeyle ilk konuşma denemesi (komut satırından) |
| `dersler` | Rust öğrenme dersleri |
| `docs` | Plan |
| `ornekler` | Pencerenin ilk tasarım örneği |

## Lisans

MIT. Ayrıntısı [LICENSE](LICENSE) dosyasında.

Bu program Monster ya da Control Center'ın yapımcısıyla ilgili değildir; kişisel bir projedir.

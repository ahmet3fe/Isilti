# Klavye Işığı: program planı

Tarih: 2026-12-21. Durum: onay bekliyor.

## Amaç

Monster Tulpar T6 V3.1'in klavye ışığını renk ve animasyonlarla yöneten, pencereli bir Windows programı.
İkinci amaç Rust öğrenmek: her kodun yanında, hiç Rust bilmeyen birine göre yazılmış Türkçe açıklama olacak.

## Değişmez kurallar

1. Control Center bozulmayacak. Dosyalarına, servisine ve kayıtlı ayarlarına hiçbir şey yazılmayacak.
2. Donanıma sadece klavye ışığı komutu (0x67) gidecek. Fan, güç gibi komutlar programda hiç bulunmayacak.
3. Program kapanınca arkada çalışan bir şey kalmayacak ve Control Center'da kayıtlı renk geri verilecek.
4. Tuş efektlerinde sadece "bir tuşa basıldı" bilgisi kullanılacak. Hangi tuş olduğu saklanmayacak, bir yere yazılmayacak.
5. Her şey Kpusat klasöründe duracak.

## Bilinenler

- Klavye tek parça RGB (tip 0x06): bütün klavye aynı anda tek renk yanar.
- Renk komutu: `SetDCHU_Data(0x67, [yeşil, kırmızı, mavi, 0xF0], 4)`. Gerçek klavyede denendi, renk değişti.
- Bölge denemesi yapıldı: orta ve sağ bölge komutları etkisiz. Yan yana farklı renk bu klavyede mümkün değil.
- Bir komut yaklaşık 5-7 ms sürüyor.
- Control Center'da kayıtlı parlaklık 4. Bu bir kademe, ham değer değil.

## İlk sürümde olacaklar

- `ornekler/arayuz-b.html` örneğine benzeyen pencere: üstte canlı klavye, altında animasyonlar, renkler, parlaklık, hız, ışık açma/kapama.
- 15 animasyon ve 24 hazır renk, ayrıca serbest renk seçimi.
- Seçilen animasyon ekranda ve gerçek klavyede aynı anda oynar.
- Son ayarlar program klasöründe bir dosyada saklanır, açılışta geri gelir.

## İlk sürümde olmayacaklar

- Simge durumunda (saatin yanında) çalışma ve Windows ile açılma. Animasyon sadece program açıkken oynar.
- Müziğe göre ışık.
- Donanımın parlaklık komutu. Kaydırıcı ilk sürümde rengi kısıp açarak çalışır, en fazla Control Center'daki
  kademe kadar parlak olur. Üstüne çıkılıp çıkılamadığı ayrı bir denemeyle, önce sorularak bakılacak.

## Düşünülen yollar

| Yol | Artısı | Eksisi |
|---|---|---|
| **egui (seçilen)** | Her şey Rust, öğrenmek için en iyisi | Görünüş Rust'ta yeniden çizilecek |
| Tauri | HTML örneği neredeyse aynen kullanılır | Kodun önemli kısmı Rust olmaz |

## Parçalar

| Dosya | İşi |
|---|---|
| `main.rs` | Programı başlatır, parçaları birbirine bağlar |
| `klavye.rs` | DLL ile konuşur, ışık komutu gönderen tek yer |
| `efektler.rs` | Animasyonlar. Yeni animasyon buraya eklenir |
| `renkler.rs` | Hazır renkler ve renk hesapları |
| `tuslar.rs` | Tuşa basıldığını fark eder, sadece tuş efektleri seçiliyken çalışır |
| `ayarlar.rs` | Son ayarları kaydeder ve okur |
| `arayuz.rs` | Pencere |

Işık ayrı bir iş parçacığında, saniyede en fazla 30 kez güncellenir; renk değişmediyse komut gönderilmez.
Böylece pencere takılmaz ve donanım gereksiz yorulmaz. Dışarıdan alınan tek büyük parça pencere için `eframe` (egui).

## Hata olursa

- DLL yoksa ya da klavye tek parça RGB değilse program ışığa dokunmaz, pencerede sebebini yazar.
- Program zorla kapatılırsa ışık son renkte kalabilir. Programı açıp normal kapatmak ya da Control Center'dan renk seçmek düzeltir.

## Yapım sırası

1. Animasyon ve renk hesapları, otomatik testleriyle.
2. Animasyonların gerçek klavyede denenmesi (penceresiz).
3. Pencere.
4. Tuş efektleri ve ayarların saklanması.
5. Son kontrol: kapanınca eski renk geliyor mu, Control Center'dan renk değişiyor mu, işlemciyi ne kadar kullanıyor?

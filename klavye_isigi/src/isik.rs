// IŞIK MOTORU: animasyonu hesaplayıp klavyeye gönderir.
//
// Pencereden ayrı bir "iş parçacığında" (thread) çalışır. İş parçacığı = programın aynı anda
// yürüyen ikinci kolu. Böylece pencere küçültülse bile klavyedeki animasyon devam eder.

use crate::ayarlar::Ayarlar;
use crate::efektler::{EFEKTLER, Girdi};
use crate::klavye::Klavye;
use crate::renkler::{Renk, rgb, ton};
use crate::tuslar::TusTakibi;
use std::sync::{Arc, Mutex};
use std::thread::{JoinHandle, sleep, spawn};
use std::time::{Duration, Instant};

// Pencere ile ışık motorunun birlikte kullandığı bilgiler.
pub struct Ortak {
    pub ayarlar: Ayarlar,     // pencere yazar, motor okur
    pub ekran_basisi: bool,   // ekrandaki klavyeye tıklandı mı?
    pub simdiki: Renk,        // motor yazar, pencere ekranda gösterir
    pub hata: Option<String>, // klavyeye bağlanılamadıysa sebebi
    // Pencerenin kendisi. Renk değişince "yeniden çiz" diye haber vermek için.
    // Penceresiz çalışırken None kalır.
    pub pencere: Option<eframe::egui::Context>,
    pub gizli: bool, // pencere gizliyken yeniden çizdirme, işlemci harcanmasın
    kapat: bool,     // "artık dur" işareti
}

pub struct IsikMotoru {
    // Arc = aynı bilgiye iki iş parçacığının birden sahip olmasını sağlar.
    // Mutex = kilit. Aynı anda sadece biri okuyup yazabilir, bilgiler karışmaz.
    pub ortak: Arc<Mutex<Ortak>>,
    kol: Option<JoinHandle<()>>, // çalışan iş parçacığının tutamacı
}

impl IsikMotoru {
    pub fn baslat(ayarlar: Ayarlar) -> IsikMotoru {
        let ortak = Arc::new(Mutex::new(Ortak {
            ayarlar,
            ekran_basisi: false,
            simdiki: rgb(0, 0, 0),
            hata: None,
            pencere: None,
            gizli: false,
            kapat: false,
        }));
        let motorun_kopyasi = ortak.clone(); // bilginin değil, ona ulaşan anahtarın kopyası
        // spawn = yeni iş parçacığı başlat.  move = kullandığı şeyleri yanında götürsün.
        let kol = spawn(move || calis(&motorun_kopyasi));
        IsikMotoru { ortak, kol: Some(kol) }
    }
}

// Program biterken: motora dur de ve bitmesini bekle. Motor biterken Klavye de yok olur
// ve klavye.rs'teki Drop, Control Center'daki rengi geri verir.
impl Drop for IsikMotoru {
    fn drop(&mut self) {
        if let Ok(mut o) = self.ortak.lock() {
            o.kapat = true;
        } // kilit bu parantezde kendiliğinden açılır
        if let Some(kol) = self.kol.take() {
            let _ = kol.join(); // join = bitmesini bekle.  let _ = sonucu önemseme
        }
    }
}

fn calis(ortak: &Mutex<Ortak>) {
    let mut klavye: Option<Klavye> = None; // henüz bağlanmadık
    let mut son_deneme: Option<Instant> = None;

    let mut tuslar = TusTakibi::yeni();
    let mut t = 0.0; // animasyonun zamanı
    let mut basistan_beri = 1000.0; // çok önce basılmış gibi başla, yani sönük
    let mut basis_tonu = 0.0;
    let mut onceki_efekt = usize::MAX; // hiçbir animasyona denk gelmeyen sayı
    let mut son_kare = Instant::now();

    loop {
        let kare_basi = Instant::now();
        // Önceki kareden beri kaç saniye geçti?
        let gecen = (kare_basi - son_kare).as_secs_f32();
        son_kare = kare_basi;

        // Kilidi sadece bilgileri kopyalayacak kadar tutuyoruz ki pencere beklemesin.
        let (ayar, ekran_basisi) = {
            let mut o = ortak.lock().unwrap();
            if o.kapat {
                return; // iş parçacığı burada biter
            }
            // take = değeri al, yerine boş hali (false) bırak
            (o.ayarlar, std::mem::take(&mut o.ekran_basisi))
        };
        let efekt = &EFEKTLER[ayar.efekt];

        // Klavyeye bağlan. Olmazsa program kapanmaz, 5 saniyede bir yeniden dener.
        // Windows yeni açılırken Control Center'ın sürücüsü bizden geç hazır olabilir.
        if klavye.is_none() && son_deneme.is_none_or(|an| an.elapsed() > Duration::from_secs(5)) {
            son_deneme = Some(Instant::now());
            let sonuc = Klavye::ac();
            let mut o = ortak.lock().unwrap();
            // Bağlanınca eski uyarı silinir, bağlanamazsa sebebi yazılır.
            match sonuc {
                Ok(k) => {
                    klavye = Some(k);
                    o.hata = None;
                }
                Err(sebep) => o.hata = Some(sebep),
            }
            if let Some(p) = &o.pencere {
                p.request_repaint(); // pencere durumu hemen göstersin
            }
        }

        if ayar.efekt != onceki_efekt {
            // Yeni animasyon seçildi, baştan başlat.
            onceki_efekt = ayar.efekt;
            t = 0.0;
            basistan_beri = 1000.0;
            // Seçimden önceki eski basışlar sayılmasın diye bir kez boşa okuyoruz.
            tuslar.basildi_mi();
        }

        let hiz = ayar.hiz as f32;
        t += gecen * hiz * 0.3;
        basistan_beri += gecen * (0.8 + hiz * 0.4);

        // && = "ve". Soldaki yanlışsa sağa hiç bakmaz: tuş efekti yoksa tuşlara bakılmaz.
        let klavye_basisi = efekt.tus_efekti && ayar.acik && tuslar.basildi_mi();
        if klavye_basisi || ekran_basisi {
            basistan_beri = 0.0;
            // 137.5 derece atlayınca art arda gelen renkler hep birbirinden farklı olur.
            basis_tonu = (basis_tonu + 137.5) % 360.0;
        }

        let renk = if ayar.acik {
            let girdi = Girdi {
                t,
                secili: ayar.renk,
                secili2: ayar.renk2,
                basistan_beri,
                basis_rengi: ton(basis_tonu),
            };
            (efekt.hesapla)(girdi).kis(ayar.parlaklik as f32 / 100.0)
        } else {
            rgb(0, 0, 0) // ışık kapalı
        };

        if let Some(k) = &mut klavye {
            k.boya(renk);
        }
        {
            let mut o = ortak.lock().unwrap();
            // Pencereyi sadece renk değiştiyse yeniden çizdir, işlemci boşuna çalışmasın.
            if o.simdiki != renk {
                o.simdiki = renk;
                if let Some(p) = &o.pencere
                    && !o.gizli
                {
                    p.request_repaint();
                }
            }
        }

        // Karenin kalan süresi kadar uyu. Uyurken işlemci harcanmaz.
        // saturating_sub: sonuç eksiye düşerse 0 verir.
        sleep(Duration::from_millis(efekt.kare_ms).saturating_sub(kare_basi.elapsed()));
    }
}

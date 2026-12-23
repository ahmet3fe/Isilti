// ANİMASYONLAR
//
// Her animasyon küçük bir fonksiyondur: "şu anda ışık ne renk olsun?" sorusuna cevap verir.
//
// YENİ ANİMASYON EKLEMEK İÇİN:
//   1) Aşağıya kendi fonksiyonunu yaz.
//   2) EFEKTLER listesine bir satır ekle.

// crate = bizim programımız. Yani "bizim renkler.rs dosyamızdan şunları kullan".
use crate::renkler::{Renk, gecis, rgb, ton};
use std::f32::consts::PI; // 3.14159...

// Animasyona verilen bilgiler.
#[derive(Clone, Copy)]
pub struct Girdi {
    pub t: f32,             // ilerleyen zaman. Hız ayarı arttıkça daha çabuk ilerler
    pub secili: Renk,       // kullanıcının seçtiği renk
    pub secili2: Renk,      // seçtiği ikinci renk (iki renkli animasyonlar için)
    pub basistan_beri: f32, // son tuşa basıştan beri geçen süre (hıza göre)
    pub basis_rengi: Renk,  // son basışta sırası gelen renk
}

// Bir animasyonun kimlik kartı.
pub struct Efekt {
    pub kod: &'static str,      // komut satırında yazılan kısa ad
    pub ad: &'static str,       // ekranda görünen ad
    pub aciklama: &'static str, // &'static str = program boyunca duran sabit yazı
    pub renk_sayisi: u8,        // kullanıcının seçtiği kaç rengi kullanıyor? 0, 1 ya da 2
    pub tus_efekti: bool,       // tuşa basınca mı çalışıyor? bool = true ya da false
    pub kare_ms: u64,           // kaç milisaniyede bir yeni renk? Büyüdükçe işlemci az yorulur
    pub hesapla: fn(Girdi) -> Renk, // animasyonun fonksiyonu
}

// Aşağıdaki listeyi kısa yazabilmek için yardımcı.
const fn efekt(
    kod: &'static str,
    ad: &'static str,
    aciklama: &'static str,
    renk_sayisi: u8,
    hesapla: fn(Girdi) -> Renk,
) -> Efekt {
    // 50 ms = saniyede 20 renk. Yavaş geçişler için yeterli.
    Efekt { kod, ad, aciklama, renk_sayisi, tus_efekti: false, kare_ms: 50, hesapla }
}

// Çabuk değişen animasyonlar için: saniyede yaklaşık 30 renk.
// mut e = gelen paketi değiştirebilelim. Sonra değişmiş halini geri veriyoruz.
const fn hizli(mut e: Efekt) -> Efekt {
    e.kare_ms = 33;
    e
}

// Tuşa basınca çalışan animasyonlar için. Tuşa hemen cevap versin diye hızlıdır.
const fn tusla(mut e: Efekt) -> Efekt {
    e.tus_efekti = true;
    hizli(e)
}

// static = program boyunca bellekte tek kopya duran değer.
pub static EFEKTLER: &[Efekt] = &[
    efekt("sabit", "Sabit", "Tek renk, hareketsiz.", 1, sabit),
    efekt("nefes", "Nefes", "Işık yavaşça parlayıp söner.", 1, nefes),
    efekt("rnefes", "Renkli nefes", "Her nefeste başka bir renk gelir.", 0, renkli_nefes),
    efekt("gokkusagi", "Gökkuşağı", "Bütün renkler yumuşakça birbirine döner.", 0, gokkusagi),
    hizli(efekt("sirayla", "Sırayla", "Renkler tek tek, sırayla değişir.", 0, sirayla)),
    efekt("ikirenk", "İki renk", "Seçtiğin iki renk birbirine dönüp durur.", 2, iki_renk),
    efekt("neon", "Neon", "Turuncu, yeşil, pembe ve mavi sırayla kayar.", 0, neon),
    hizli(efekt("kalp", "Kalp atışı", "Çift vuruş, sonra kısa bir ara.", 1, kalp)),
    efekt("mum", "Mum", "Sıcak, hafifçe titreyen ışık.", 0, mum),
    hizli(efekt("ates", "Ateş", "Kırmızı ile turuncu arasında canlı alev.", 0, ates)),
    efekt("gunbatimi", "Gün batımı", "Turuncudan pembeye, mordan laciverte.", 0, gun_batimi),
    efekt("kutup", "Kutup ışığı", "Yeşil, turkuaz ve mor yavaşça süzülür.", 0, kutup),
    efekt("okyanus", "Okyanus", "Mavinin tonları, yavaş bir dalgalanma.", 0, okyanus),
    hizli(efekt("simsek", "Şimşek", "Loş ışık, arada çift çakan şimşek.", 1, simsek)),
    hizli(efekt("polis", "Polis", "Kırmızı ve mavi sırayla yanar.", 0, polis)),
    tusla(efekt("tus", "Tuş parlaması", "Bir tuşa bas: klavye parlar, sonra tamamen söner.", 1, tus)),
    tusla(efekt("tusrenk", "Tuş renkleri", "Her basışta yeni bir renk parlar, sonra söner.", 0, tus_renk)),
    tusla(efekt("tusgecis", "Tuş geçişi", "Basınca beyaz parlar, 1. renge, sonra 2. renge döner ve söner.", 2, tus_gecis)),
];

// ---- YARDIMCI HESAPLAR ----

// Düzensiz ama yumuşak titreme, 0 ile 1 arası. Farklı hızda üç dalganın toplamıdır.
// sin = sinüs: sürekli -1 ile 1 arasında gidip gelen dalga.
fn titreme(t: f32) -> f32 {
    0.5 + ((t * 1.7).sin() + (t * 2.9 + 1.0).sin() + (t * 5.3 + 2.0).sin()) / 6.0
}

// "an" gelince birden yanar, sonra söner. sonme büyüdükçe daha çabuk söner.
fn vurus(t: f32, an: f32, sonme: f32) -> f32 {
    if t < an {
        0.0
    } else {
        // exp = üstel fonksiyon. Eksi değerlerde hızla sıfıra yaklaşır.
        (-(t - an) * sonme).exp()
    }
}

// Nefes: 0 iken sönük, 0.5'te en parlak, 1'de yine sönük.
fn nefes_gucu(t: f32) -> f32 {
    let dalga = 0.5 - 0.5 * (t * PI * 2.0).cos();
    0.06 + 0.94 * dalga.powf(1.4) // powf = üssünü al
}

// Basınca 1 (en parlak), 4 birim sonra tam 0 olur, yani ışık tamamen söner.
fn tus_gucu(basistan_beri: f32) -> f32 {
    // max(0.0) = eksiye düşmesin.
    let kalan = (1.0 - basistan_beri / 4.0).max(0.0);
    kalan * kalan // karesini alınca sönüş daha doğal görünür
}

// ---- ANİMASYONLAR ----
// g: Girdi = animasyona gelen bilgiler. "-> Renk" = geriye bir renk verir.

fn sabit(g: Girdi) -> Renk {
    g.secili
}

fn nefes(g: Girdi) -> Renk {
    g.secili.kis(nefes_gucu(g.t / 5.0))
}

fn renkli_nefes(g: Girdi) -> Renk {
    // floor = aşağı yuvarla. Yani kaçıncı nefeste olduğumuzu bulur, renk ona göre değişir.
    let kacinci = (g.t / 5.0).floor();
    ton(kacinci * 67.0).kis(nefes_gucu(g.t / 5.0))
}

fn gokkusagi(g: Girdi) -> Renk {
    ton(g.t * 30.0)
}

fn sirayla(g: Girdi) -> Renk {
    ton((g.t * 0.7).floor() * 30.0)
}

// Seçilen iki renk arasında yumuşakça gidip gelir.
fn iki_renk(g: Girdi) -> Renk {
    gecis(&[g.secili, g.secili2], g.t * 0.6)
}

fn neon(g: Girdi) -> Renk {
    let renkler = [rgb(255, 110, 0), rgb(0, 255, 60), rgb(255, 40, 160), rgb(0, 80, 255)];
    gecis(&renkler, g.t * 0.5)
}

fn kalp(g: Girdi) -> Renk {
    let t = g.t % 2.0; // her 2 birimde bir baştan başlar
    let ilk = vurus(t, 0.0, 6.0);
    let ikinci = 0.75 * vurus(t, 0.45, 5.0);
    g.secili.kis(ilk.max(ikinci).max(0.07))
}

fn mum(g: Girdi) -> Renk {
    rgb(255, 120, 25).kis(0.55 + 0.45 * titreme(g.t * 2.0))
}

fn ates(g: Girdi) -> Renk {
    let alev = rgb(255, 20, 0).karistir(rgb(255, 122, 0), titreme(g.t * 2.2));
    alev.kis(0.4 + 0.6 * titreme(g.t * 3.0 + 7.0))
}

fn gun_batimi(g: Girdi) -> Renk {
    let renkler = [
        rgb(255, 122, 0),
        rgb(255, 60, 60),
        rgb(255, 47, 146),
        rgb(138, 43, 255),
        rgb(34, 34, 204),
        rgb(138, 43, 255),
        rgb(255, 47, 146),
    ];
    // & = "listeyi ödünç ver". Liste kopyalanmaz, fonksiyon sadece bakar.
    gecis(&renkler, g.t * 0.35)
}

fn kutup(g: Girdi) -> Renk {
    let renkler = [
        rgb(0, 255, 102),
        rgb(0, 240, 216),
        rgb(42, 123, 255),
        rgb(154, 60, 255),
        rgb(0, 208, 160),
    ];
    gecis(&renkler, g.t * 0.4).kis(0.55 + 0.45 * titreme(g.t * 0.7))
}

fn okyanus(g: Girdi) -> Renk {
    let renkler = [rgb(0, 48, 255), rgb(0, 160, 255), rgb(0, 224, 224), rgb(0, 104, 255)];
    gecis(&renkler, g.t * 0.4).kis(0.6 + 0.4 * titreme(g.t * 0.6))
}

fn simsek(g: Girdi) -> Renk {
    let t = g.t % 5.0;
    g.secili.kis(vurus(t, 2.0, 9.0).max(vurus(t, 2.6, 4.0)).max(0.1))
}

// Göz yormasın diye en hızlı ayarda bile saniyede 3'ten az renk değişir.
fn polis(g: Girdi) -> Renk {
    if (g.t * 0.9).floor() % 2.0 == 0.0 {
        rgb(255, 0, 0)
    } else {
        rgb(0, 40, 255)
    }
}

fn tus(g: Girdi) -> Renk {
    g.secili.kis(tus_gucu(g.basistan_beri))
}

fn tus_renk(g: Girdi) -> Renk {
    g.basis_rengi.kis(tus_gucu(g.basistan_beri))
}

// Beyaz parlar, 1. renge, oradan 2. renge döner. Bu sırada söner.
fn tus_gecis(g: Girdi) -> Renk {
    let x = g.basistan_beri;
    let renk = if x < 0.5 {
        rgb(255, 255, 255).karistir(g.secili, x / 0.5)
    } else {
        // min(1.0) = 1'i geçmesin, 2. renge varınca orada kalsın.
        g.secili.karistir(g.secili2, ((x - 0.5) / 1.5).min(1.0))
    };
    renk.kis(tus_gucu(x))
}

#[cfg(test)]
mod testler {
    use super::*;

    fn girdi(t: f32) -> Girdi {
        Girdi {
            t,
            secili: rgb(255, 255, 255),
            secili2: rgb(0, 0, 255),
            basistan_beri: t,
            basis_rengi: rgb(255, 0, 0),
        }
    }

    // Listeden kısa adıyla animasyon bulup rengini hesaplar.
    fn renk(kod: &str, t: f32) -> Renk {
        let e = EFEKTLER.iter().find(|e| e.kod == kod).unwrap();
        (e.hesapla)(girdi(t))
    }

    #[test]
    fn kisa_adlar_benzersiz() {
        // HashSet = aynı şeyi iki kez içine almayan küme.
        let kume: std::collections::HashSet<_> = EFEKTLER.iter().map(|e| e.kod).collect();
        assert_eq!(kume.len(), EFEKTLER.len());
    }

    #[test]
    fn sabit_haric_hepsi_hareket_ediyor() {
        for e in EFEKTLER {
            let ilk = (e.hesapla)(girdi(0.0));
            // any = "en az biri şartı sağlıyor mu?"
            let degisti = (1..500).any(|i| (e.hesapla)(girdi(i as f32 * 0.03)) != ilk);
            // != "eşit değil". Sabit hareket etmemeli, diğerlerinin hepsi etmeli.
            assert_eq!(degisti, e.kod != "sabit", "{}", e.ad);
        }
    }

    #[test]
    fn nefes_soner_ve_parlar() {
        assert!(renk("nefes", 0.0).kirmizi < 20);
        assert_eq!(renk("nefes", 2.5).kirmizi, 255);
    }

    #[test]
    fn tus_basinca_parlar_sonra_soner() {
        for e in EFEKTLER.iter().filter(|e| e.tus_efekti) {
            assert_eq!((e.hesapla)(girdi(0.0)).kirmizi, 255, "{}", e.ad);
            assert_eq!((e.hesapla)(girdi(4.0)), rgb(0, 0, 0), "{}", e.ad); // tamamen sönük
        }
    }

    #[test]
    fn iki_renk_ikisine_de_ugrar() {
        assert_eq!(renk("ikirenk", 0.0), rgb(255, 255, 255));
        assert_eq!(renk("ikirenk", 1.0 / 0.6), rgb(0, 0, 255));
    }

    #[test]
    fn polis_goz_yormaz() {
        // En yüksek hızda zaman saniyede 3 birim ilerler. 10 saniye = 30 birim.
        let degisim = (1..3000)
            .filter(|i| renk("polis", *i as f32 * 0.01) != renk("polis", (*i - 1) as f32 * 0.01))
            .count();
        assert!(degisim > 0 && degisim < 30, "10 saniyede {degisim} değişim");
    }
}

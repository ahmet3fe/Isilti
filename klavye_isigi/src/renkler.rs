// RENKLER: renk tipi, hazır renkler ve renk hesapları.

// struct = birbiriyle ilgili değerleri tek pakette toplar.
// pub = "bu dosyanın dışından da kullanılabilsin" (public = herkese açık).
// u8 = 0-255 arası tam sayı. 0 = o renk hiç yok, 255 = en güçlü hali.
//
// #[derive(...)] = şu özellikleri Rust hazır versin:
//   Clone, Copy: kopyalanabilsin   Debug: {:?} ile ekrana yazılabilsin
//   PartialEq: iki renk == ile karşılaştırılabilsin
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Renk {
    pub kirmizi: u8,
    pub yesil: u8,
    pub mavi: u8,
}

// Kısa yoldan renk oluşturur: rgb(255, 0, 0) = kırmızı.
// const fn = sonucu program daha çalışmadan, derlenirken hesaplanabilen fonksiyon.
pub const fn rgb(kirmizi: u8, yesil: u8, mavi: u8) -> Renk {
    Renk { kirmizi, yesil, mavi }
}

// Hazır renkler. YENİ RENK EKLEMEK İÇİN buraya bir satır yazman yeterli.
// &[...] = liste.  (&str, Renk) = bir yazı ve bir renkten oluşan ikili (tuple).
pub const HAZIR_RENKLER: &[(&str, Renk)] = &[
    ("Kırmızı", rgb(255, 0, 0)),
    ("Nar", rgb(255, 31, 61)),
    ("Mercan", rgb(255, 90, 60)),
    ("Turuncu", rgb(255, 122, 0)),
    ("Kehribar", rgb(255, 168, 0)),
    ("Sarı", rgb(255, 224, 0)),
    ("Limon", rgb(200, 255, 0)),
    ("Fıstık", rgb(125, 255, 42)),
    ("Yeşil", rgb(0, 255, 42)),
    ("Zümrüt", rgb(0, 224, 122)),
    ("Nane", rgb(77, 255, 195)),
    ("Turkuaz", rgb(0, 240, 216)),
    ("Camgöbeği", rgb(0, 208, 255)),
    ("Gökyüzü", rgb(74, 168, 255)),
    ("Mavi", rgb(0, 80, 255)),
    ("Lacivert", rgb(26, 26, 255)),
    ("Çivit", rgb(75, 34, 255)),
    ("Mor", rgb(138, 43, 255)),
    ("Eflatun", rgb(192, 77, 255)),
    ("Fuşya", rgb(255, 0, 224)),
    ("Pembe", rgb(255, 79, 168)),
    ("Gül", rgb(255, 143, 184)),
    ("Sıcak beyaz", rgb(255, 210, 160)),
    ("Beyaz", rgb(255, 255, 255)),
];

// impl Renk = "Renk paketinin yapabildiği işler".
impl Renk {
    // Rengi kısar. guc: 0.0 = tamamen sönük, 1.0 = olduğu gibi.
    // f32 = küsuratlı sayı.  self = üzerinde çalıştığımız renk.
    pub fn kis(self, guc: f32) -> Renk {
        // clamp = sayıyı verilen sınırların içinde tutar.
        let guc = guc.clamp(0.0, 1.0);
        // |v| ... = isimsiz küçük fonksiyon (closure). v: içine giren değer.
        // "as f32" ve "as u8" sayının tipini değiştirir. Rust bunu kendiliğinden yapmaz.
        let carp = |v: u8| (v as f32 * guc).round() as u8;
        rgb(carp(self.kirmizi), carp(self.yesil), carp(self.mavi))
    }

    // İki rengi karıştırır. oran: 0.0 = bu renk, 1.0 = öbür renk, 0.5 = tam ortası.
    pub fn karistir(self, diger: Renk, oran: f32) -> Renk {
        let k = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * oran).round() as u8;
        rgb(
            k(self.kirmizi, diger.kirmizi),
            k(self.yesil, diger.yesil),
            k(self.mavi, diger.mavi),
        )
    }
}

// Renk çemberi: 0 = kırmızı, 120 = yeşil, 240 = mavi, 360 = yine kırmızı.
pub fn ton(derece: f32) -> Renk {
    let kanal = |n: f32| {
        // rem_euclid = bölümden kalan. Çemberde 360'ı geçince başa dönmemizi sağlar.
        let k = (n + derece / 60.0).rem_euclid(6.0);
        (255.0 * (1.0 - k.min(4.0 - k).clamp(0.0, 1.0))).round() as u8
    };
    rgb(kanal(5.0), kanal(3.0), kanal(1.0))
}

// Bir renk listesinde yumuşakça gezinir.
// yer: 0.0 = ilk renk, 1.0 = ikinci, 1.5 = ikinci ile üçüncünün ortası. Sonda başa döner.
pub fn gecis(liste: &[Renk], yer: f32) -> Renk {
    // usize = listelerde sıra numarası için kullanılan sayı tipi.
    let sira = yer.floor() as usize;
    let oran = yer - yer.floor(); // sayının virgülden sonraki kısmı
    // Bu formül geçişin başını ve sonunu yumuşatır, renk "tak" diye değişmez.
    let yumusak = oran * oran * (3.0 - 2.0 * oran);
    // % = bölümden kalan. Liste bitince baştan başlatır.
    liste[sira % liste.len()].karistir(liste[(sira + 1) % liste.len()], yumusak)
}

// ---- OTOMATİK TESTLER ----
// "cargo test" yazınca çalışır, programın kendisine dahil edilmez.
#[cfg(test)]
mod testler {
    use super::*; // yukarıdaki her şeyi burada da kullan

    // #[test] = bu fonksiyon bir testtir.
    // assert_eq! = "bu ikisi eşit olmalı". Değilse test hata verir.
    #[test]
    fn renk_cemberi_dogru() {
        assert_eq!(ton(0.0), rgb(255, 0, 0));
        assert_eq!(ton(120.0), rgb(0, 255, 0));
        assert_eq!(ton(240.0), rgb(0, 0, 255));
        assert_eq!(ton(360.0), ton(0.0));
    }

    #[test]
    fn kisma_dogru() {
        assert_eq!(rgb(200, 100, 0).kis(0.5), rgb(100, 50, 0));
        assert_eq!(rgb(200, 100, 0).kis(5.0), rgb(200, 100, 0)); // 1'i geçemez
        assert_eq!(rgb(200, 100, 0).kis(0.0), rgb(0, 0, 0));
    }

    #[test]
    fn gecis_basa_doner() {
        let liste = [rgb(0, 0, 0), rgb(200, 200, 200)];
        assert_eq!(gecis(&liste, 0.0), liste[0]);
        assert_eq!(gecis(&liste, 0.5), rgb(100, 100, 100));
        assert_eq!(gecis(&liste, 1.0), liste[1]);
        assert_eq!(gecis(&liste, 2.0), liste[0]);
    }
}

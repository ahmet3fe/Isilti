// AYARLAR: kullanıcının seçimleri. Program kapanınca kaybolmasın diye dosyada saklanır.
//
// Dosya düz yazıdır, Not Defteri ile açıp okuyabilirsin. Programın (.exe) yanında durur.

use crate::efektler::EFEKTLER;
use crate::renkler::{Renk, rgb};
use std::path::PathBuf; // dosya yolu tutan tip

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ayarlar {
    pub efekt: usize,  // EFEKTLER listesindeki sıra numarası
    pub renk: Renk,
    pub renk2: Renk,   // iki renkli animasyonların ikinci rengi
    pub parlaklik: u8, // 0-100
    pub hiz: u8,       // 1-10
    pub acik: bool,    // ışık açık mı?
}

// Default = "hiç ayar yoksa bunlarla başla".
impl Default for Ayarlar {
    fn default() -> Self {
        Ayarlar { efekt: 0, renk: rgb(255, 0, 0), renk2: rgb(255, 79, 168), parlaklik: 100, hiz: 5, acik: true }
    }
}

impl Ayarlar {
    // Ayarları yazıya çevirir. Her satır "ad=değer" şeklindedir.
    // String = uzayıp değişebilen yazı.  \n = alt satıra geç.
    fn yaziya(&self) -> String {
        let r = |r: Renk| format!("{},{},{}", r.kirmizi, r.yesil, r.mavi);
        format!(
            "efekt={}\nrenk={}\nrenk2={}\nparlaklik={}\nhiz={}\nacik={}\n",
            EFEKTLER[self.efekt].kod, r(self.renk), r(self.renk2), self.parlaklik, self.hiz, self.acik
        )
    }

    // Yazıdan ayarları okur. Bozuk satır varsa onu atlar, o ayar varsayılan kalır.
    fn yazidan(yazi: &str) -> Ayarlar {
        let mut a = Ayarlar::default();
        for satir in yazi.lines() {
            // split_once = yazıyı ilk '=' işaretinden ikiye böl.
            // let ... else = istediğimiz gibi değilse else kısmını yap.
            let Some((ad, deger)) = satir.split_once('=') else {
                continue; // bu satırı geç, sıradakine bak
            };
            let deger = deger.trim(); // baştaki ve sondaki boşlukları at
            match ad.trim() {
                "efekt" => {
                    // position = listede kaçıncı sırada olduğunu bul.
                    if let Some(sira) = EFEKTLER.iter().position(|e| e.kod == deger) {
                        a.efekt = sira;
                    }
                }
                "renk" => a.renk = renk_oku(deger).unwrap_or(a.renk),
                "renk2" => a.renk2 = renk_oku(deger).unwrap_or(a.renk2),
                // unwrap_or = çevrilemediyse eski değeri kullan.
                "parlaklik" => a.parlaklik = deger.parse().unwrap_or(a.parlaklik).min(100),
                "hiz" => a.hiz = deger.parse().unwrap_or(a.hiz).clamp(1, 10),
                "acik" => a.acik = deger.parse().unwrap_or(a.acik),
                _ => {} // tanımadığımız satır, dokunma
            }
        }
        a
    }

    pub fn oku() -> Ayarlar {
        // Dosya yoksa (ilk açılış) boş yazı okunmuş gibi davran.
        let yazi = dosya().and_then(|d| std::fs::read_to_string(d).ok()).unwrap_or_default();
        Ayarlar::yazidan(&yazi)
    }

    // () = başarılıysa geri verecek özel bir şey yok.
    pub fn kaydet(&self) -> Result<(), String> {
        let yol = dosya().ok_or("programın klasörü bulunamadı")?;
        std::fs::write(yol, self.yaziya()).map_err(|e| e.to_string())
    }
}

// "0,80,255" yazısını renge çevirir. Yazı bozuksa None verir.
fn renk_oku(yazi: &str) -> Option<Renk> {
    // Virgüllerden böl, her parçayı sayıya çevir (parse). Çevrilemeyen parçalar atlanır.
    let s: Vec<u8> = yazi.split(',').filter_map(|p| p.trim().parse().ok()).collect();
    // Tam üç sayı varsa renktir.
    if let [k, y, m] = s[..] { Some(rgb(k, y, m)) } else { None }
}

// Ayar dosyasının yeri: programın bulunduğu klasördeki ayarlar.txt
fn dosya() -> Option<PathBuf> {
    Some(std::env::current_exe().ok()?.with_file_name("ayarlar.txt"))
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn yazilan_ayar_aynen_okunur() {
        let a = Ayarlar { efekt: 7, renk: rgb(1, 2, 3), renk2: rgb(4, 5, 6), parlaklik: 42, hiz: 9, acik: false };
        assert_eq!(Ayarlar::yazidan(&a.yaziya()), a);
    }

    #[test]
    fn bozuk_dosya_programi_bozmaz() {
        let a = Ayarlar::yazidan("efekt=yok\nrenk=1,abc\nparlaklik=250\nhiz=0\nsaçma satır\nacik=belki");
        assert_eq!(a.efekt, 0);
        assert_eq!(a.renk, Ayarlar::default().renk);
        assert_eq!(a.parlaklik, 100);
        assert_eq!(a.hiz, 1);
        assert!(a.acik);
    }
}

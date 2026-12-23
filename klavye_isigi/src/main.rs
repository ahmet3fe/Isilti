// IŞILTI: klavye ışığı programı
//
//   cargo run             -> pencereyi açar
//   cargo run -- --gizli  -> pencere göstermeden, saatin yanında başlar
//   cargo run -- ates     -> penceresiz, sadece ateşi 15 saniye oynatır
//   cargo run -- liste    -> animasyonların adlarını yazar, ışığa dokunmaz

// Son sürümde (release) arkada siyah terminal penceresi açılmasın.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

// mod = "bu isimdeki dosya da programın parçası".
mod arayuz;
mod ayarlar;
mod baslangic;
mod efektler;
mod isik;
mod klavye;
mod renkler;
mod simge;
mod tuslar;

use ayarlar::Ayarlar;
use efektler::EFEKTLER;
use isik::IsikMotoru;
use std::time::Duration;

// Program buradan başlar.
// Result: ya sorunsuz biter (Ok) ya da hata yazısıyla biter (Err).
fn main() -> Result<(), String> {
    // Komutun sonuna yazılan ilk kelime. Yazılmadıysa None olur.
    let istek = std::env::args().nth(1);

    // match = duruma göre seçim yap.
    match istek.as_deref() {
        // Hiçbir şey yazılmadı ya da --gizli yazıldı: asıl programı başlat.
        None | Some(baslangic::GIZLI) => {
            // Program zaten çalışıyorsa onun penceresi açılır, bu kopya kapanır.
            let Some(zil) = baslangic::tek_kopya() else { return Ok(()) };
            let ayarlar = Ayarlar::oku();
            arayuz::ac(IsikMotoru::baslat(ayarlar), ayarlar, zil, istek.is_some())
        }
        Some("liste") => {
            for e in EFEKTLER {
                // :10 = yazıyı 10 karakterlik yere yerleştir, liste düzgün dursun.
                println!("{:10} {} - {}", e.kod, e.ad, e.aciklama);
            }
            Ok(())
        }
        Some(kod) => {
            // position = listede kaçıncı sırada?  ok_or = bulunamadıysa hataya çevir.
            let efekt = EFEKTLER
                .iter()
                .position(|e| e.kod == kod)
                .ok_or(format!("'{kod}' diye bir animasyon yok. Adlar için: cargo run -- liste"))?;
            println!("{} - {}", EFEKTLER[efekt].ad, EFEKTLER[efekt].aciklama);
            // _motor kullanılmıyor gibi görünür ama durduğu sürece ışığı o oynatır.
            let _motor = IsikMotoru::baslat(Ayarlar { efekt, ..Ayarlar::default() });
            std::thread::sleep(Duration::from_secs(15));
            Ok(())
            // Burada _motor yok olur, ışık durur ve eski renk geri gelir.
        }
    }
}

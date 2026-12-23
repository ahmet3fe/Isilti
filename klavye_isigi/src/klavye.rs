// KLAVYE: Control Center'ın DLL dosyasıyla konuşur.
//
// Işık komutu gönderen TEK yer burasıdır. Komut numarası sabit olduğu için fan ya da güç gibi
// başka bir ayara komut gidemez. Control Center'ın ayarlarına hiçbir şey yazılmaz.

use crate::renkler::{Renk, rgb};
use std::ffi::{CString, c_char, c_void};
use std::time::{Duration, Instant};

const ISIK_KOMUTU: i32 = 0x67; // 0x = 16'lık sayı. 0x67 = 103
const BILGI_KOMUTU: i32 = 0x0D; // sadece okur
const BOLGE: u8 = 0xF0;
// Renk değişmese bile bu kadar sürede bir yeniden gönder. Bilgisayar uykudan uyanınca ya da
// Control Center rengi değiştirince ışık kendi kendine düzelsin diye.
const TAZELEME: Duration = Duration::from_secs(5);
const TEK_PARCA_RGB: u8 = 0x06; // desteklediğimiz klavye tipi

// DLL'deki fonksiyonların tarifi: ne alır, ne geri verir.
type VeriGonder = unsafe extern "system" fn(i32, *const u8, i32) -> i32;
type VeriOku = unsafe extern "system" fn(i32, *mut u8) -> i32;
type AyarOku = unsafe extern "system" fn(i32, i32, i32, *mut u8) -> i32;

// Windows'un kendi fonksiyonları: DLL'i açar ve içinden fonksiyon bulur.
#[link(name = "kernel32")]
unsafe extern "system" {
    fn LoadLibraryW(yol: *const u16) -> *mut c_void;
    fn GetProcAddress(dll: *mut c_void, isim: *const c_char) -> *mut c_void;
}

pub struct Klavye {
    gonder: VeriGonder,
    ayar_oku: AyarOku,
    // Option = değer ya vardır (Some) ya yoktur (None).
    // Son gönderilen rengi ve zamanını tutar, aynı rengi boş yere tekrar göndermeyiz.
    son: Option<(Renk, Instant)>,
}

// Control Center'ın DLL dosyasının yeri. Windows başka bir diske kurulmuş olabilir,
// o yüzden Program Files klasörünü Windows'a soruyoruz.
fn dll_yolu() -> String {
    let klasor = std::env::var("ProgramFiles(x86)").unwrap_or(r"C:\Program Files (x86)".into());
    format!(r"{klasor}\ControlCenter\InsydeDCHU.dll")
}

impl Klavye {
    // DLL'i açar ve klavyenin desteklenen tip olduğunu kontrol eder.
    // Result = ya başarılı (Ok) ya hatalı (Err).
    pub fn ac() -> Result<Klavye, String> {
        // Windows yazıyı u16 listesi olarak ister, sonunda 0 olmalı.
        let dosya = dll_yolu();
        let yol: Vec<u16> = dosya.encode_utf16().chain([0]).collect();

        // unsafe = "Rust burayı kontrol edemez, sorumluluk bende".
        // Rust dışındaki bir DLL ile konuştuğumuz için gerekiyor.
        unsafe {
            let dll = LoadLibraryW(yol.as_ptr());
            if dll.is_null() {
                return Err(format!("Control Center'ın DLL dosyası açılamadı: {dosya}"));
            }
            // transmute = bulunan adresi yukarıda tarif ettiğimiz fonksiyona çevirir.
            // ? = hata varsa burada dur ve hatayı geri ver.
            let gonder = std::mem::transmute::<*mut c_void, VeriGonder>(bul(dll, "SetDCHU_Data")?);
            let oku = std::mem::transmute::<*mut c_void, VeriOku>(bul(dll, "GetDCHU_Data_Buffer")?);
            let ayar_oku = std::mem::transmute::<*mut c_void, AyarOku>(bul(dll, "ReadAppSettings")?);

            // Klavye tipini sor. Cevap rahat sığsın diye bol yer ayırıyoruz.
            let mut cevap = [0u8; 4096];
            oku(BILGI_KOMUTU, cevap.as_mut_ptr());
            let tip = cevap[0x0F];
            if tip != TEK_PARCA_RGB {
                return Err(format!("Bu klavye tipi desteklenmiyor: 0x{tip:02X}"));
            }
            Ok(Klavye { gonder, ayar_oku, son: None })
        }
    }

    // Klavyeyi verilen renge boyar.
    // &mut self = "bu paketi kullan ve içini değiştirebil" (son rengi güncelliyoruz).
    pub fn boya(&mut self, renk: Renk) {
        if self.son.is_some_and(|(eski, an)| eski == renk && an.elapsed() < TAZELEME) {
            return; // renk aynı ve yeni gönderildi, komuta gerek yok
        }
        self.son = Some((renk, Instant::now()));
        self.ham_gonder(dengele(renk));
    }

    // Klavye renkleri yeşil, kırmızı, mavi sırasıyla ister. En sona bölge gelir.
    fn ham_gonder(&self, r: Renk) {
        let veri: [u8; 4] = [r.yesil, r.kirmizi, r.mavi, BOLGE];
        unsafe { (self.gonder)(ISIK_KOMUTU, veri.as_ptr(), 4) };
    }

    // Control Center'da kayıtlı rengi okur, değiştirmez.
    fn kayitli_renk(&self) -> Renk {
        let mut k = [0u8; 3];
        unsafe { (self.ayar_oku)(2, 81, 3, k.as_mut_ptr()) };
        rgb(k[0], k[1], k[2])
    }
}

// Drop = "bu paket yok olurken şunu yap". Rust bunu kendiliğinden çağırır.
// Böylece program biterken Control Center'daki rengi geri vermeyi unutamayız.
impl Drop for Klavye {
    fn drop(&mut self) {
        self.ham_gonder(self.kayitli_renk());
    }
}

// Bu tip klavyelerde kırmızı ve mavi ışık yeşilden güçlüdür. Beyaz mora kaçmasın diye
// ikisini biraz kısıyoruz. Oranlar açık kaynaklı Tuxedo sürücüsünden alındı.
// Control Center'da kayıtlı mavinin 255 değil 200 olması da bununla uyumlu.
fn dengele(r: Renk) -> Renk {
    // u16: ara sonuç 255'i geçiyor, u8'e sığmaz.
    rgb((r.kirmizi as u16 * 180 / 255) as u8, r.yesil, (r.mavi as u16 * 200 / 255) as u8)
}

// DLL'in içinde ismi verilen fonksiyonu arar.
unsafe fn bul(dll: *mut c_void, isim: &str) -> Result<*mut c_void, String> {
    let c_isim = CString::new(isim).map_err(|e| e.to_string())?;
    let adres = unsafe { GetProcAddress(dll, c_isim.as_ptr()) };
    if adres.is_null() { Err(format!("DLL içinde {isim} bulunamadı")) } else { Ok(adres) }
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn renk_dengesi() {
        assert_eq!(dengele(rgb(255, 255, 255)), rgb(180, 255, 200));
        assert_eq!(dengele(rgb(0, 0, 255)), rgb(0, 0, 200)); // Control Center'daki mavi
    }
}

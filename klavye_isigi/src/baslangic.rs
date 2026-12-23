// BAŞLANGIÇ: Windows ile birlikte açılma ve programın tek kopya çalışması.

use std::ffi::c_void;
use winreg::RegKey; // Windows kayıt defteri için hazır paket
use winreg::enums::HKEY_CURRENT_USER;

// Windows, oturum açılınca bu kayıttaki programları başlatır. Sadece bu kullanıcıyı etkiler.
const KAYIT_YERI: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const KAYIT_ADI: &str = "Isilti";
pub const GIZLI: &str = "--gizli"; // "pencere göstermeden başla" işareti

// Kayıtta yazması gereken komut: "programın yolu" --gizli
fn komut() -> Option<String> {
    let exe = std::env::current_exe().ok()?;
    Some(format!("\"{}\" {GIZLI}", exe.display()))
}

// Windows ile başlama açık mı?
pub fn acik_mi() -> bool {
    let kayit = RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey(KAYIT_YERI)
        .and_then(|k| k.get_value::<String, _>(KAYIT_ADI))
        .ok();
    // Windows dosya yollarında büyük-küçük harf ayırmaz (C: ile c: aynıdır).
    // O yüzden ikisini de küçük harfe çevirip karşılaştırıyoruz.
    match (kayit, komut()) {
        (Some(k), Some(b)) => k.to_lowercase() == b.to_lowercase(),
        _ => false, // biri bile yoksa kapalı say
    }
}

pub fn ayarla(acik: bool) -> Result<(), String> {
    // create_subkey = varsa aç, yoksa oluştur. (kayıt, durum) ikilisi verir.
    let (kayit, _) = RegKey::predef(HKEY_CURRENT_USER)
        .create_subkey(KAYIT_YERI)
        .map_err(|e| e.to_string())?;
    if acik {
        let komut = komut().ok_or("programın yeri bulunamadı")?;
        kayit.set_value(KAYIT_ADI, &komut).map_err(|e| e.to_string())
    } else {
        kayit.delete_value(KAYIT_ADI).map_err(|e| e.to_string())
    }
}

// ---- TEK KOPYA ----
// Program zaten çalışırken ikinci kez açılırsa iki kopya ışık için kavga etmesin.
// Windows'ta isimli bir "zil" kullanıyoruz: ilk kopya zili kurup bekler,
// ikinci kopya zili çalıp kapanır, ilk kopya da penceresini gösterir.

#[link(name = "kernel32")]
unsafe extern "system" {
    fn CreateEventW(guvenlik: *const c_void, elle: i32, calik: i32, ad: *const u16) -> *mut c_void;
    fn SetEvent(zil: *mut c_void) -> i32;
    fn WaitForSingleObject(zil: *mut c_void, sure: u32) -> u32;
    fn GetLastError() -> u32;
}
const ZATEN_VAR: u32 = 183;
const SURESIZ: u32 = u32::MAX; // u32'nin en büyük değeri: "sonsuza kadar bekle"

// Zilin adresi. usize olarak tutuyoruz ki başka iş parçacığına verebilelim.
pub struct Zil(usize);

// İlk kopyaysak zili verir. Program zaten çalışıyorsa onu uyarır ve None döner.
pub fn tek_kopya() -> Option<Zil> {
    let ad: Vec<u16> = "Local\\Isilti-Goster".encode_utf16().chain([0]).collect();
    unsafe {
        let zil = CreateEventW(std::ptr::null(), 0, 0, ad.as_ptr());
        if GetLastError() == ZATEN_VAR {
            SetEvent(zil); // zili çal
            return None;
        }
        Some(Zil(zil as usize))
    }
}

impl Zil {
    // Zil her çaldığında verilen işi yapar. Ayrı iş parçacığında bekler, işlemci harcamaz.
    pub fn dinle(self, is: impl Fn() + Send + 'static) {
        std::thread::spawn(move || {
            // 0 cevabı "zil çaldı" demektir.
            while unsafe { WaitForSingleObject(self.0 as *mut c_void, SURESIZ) } == 0 {
                is();
            }
        });
    }
}

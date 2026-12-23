// KLAVYE IŞIĞI - İLK DENEME
//
//   cargo run          -> sadece OKUR, ışığa dokunmaz
//   cargo run -- dene  -> renkleri dener, sonunda eski rengi geri koyar
//   cargo run -- bolge -> klavyenin sol/orta/sağ tarafı ayrı yanabiliyor mu diye bakar
//
// Control Center'ın ayarlarına hiçbir şey YAZMAZ, sadece ışık komutu gönderir.

// use = "şu hazır parçayı kullanacağım" demek. std, Rust'ın kendi kütüphanesidir.
use std::ffi::{CString, c_char, c_void};
use std::thread::sleep; // programı bir süre bekletir
use std::time::{Duration, Instant}; // süre ve kronometre

// const = hiç değişmeyen sabit değer. İsimleri BÜYÜK harfle yazılır.
// r"..." içindeki \ işaretleri olduğu gibi kabul edilir. &str = yazı (metin).
const DLL_YOLU: &str = r"C:\Program Files (x86)\ControlCenter\InsydeDCHU.dll";

// 0x ile başlayan sayılar 16'lık sistemdedir. 0x67 = 103. Donanımda çok kullanılır.
const ISIK_KOMUTU: i32 = 0x67; // klavye ışığı komutunun numarası
const BILGI_KOMUTU: i32 = 0x0D; // "bu bilgisayarda ne var?" sorusu (sadece okur)
const BOLGE: u8 = 0xF0; // u8 = 0-255 arası sayı. Klavye tek parça, o yüzden tek bölge var

// DLL içindeki fonksiyonların tarifi: hangi bilgileri alır, ne geri verir?
// i32 = eksi de olabilen tam sayı.  -> i32 = geriye i32 verir.
// *const u8 / *mut u8 = verinin bellekteki adresi (const: okunur, mut: içine yazılır).
type VeriGonder = unsafe extern "system" fn(i32, *const u8, i32) -> i32;
type VeriOku = unsafe extern "system" fn(i32, *mut u8) -> i32;
type AyarOku = unsafe extern "system" fn(i32, i32, i32, *mut u8) -> i32;

// Windows'un kendi fonksiyonları: DLL dosyasını açar ve içinden fonksiyon bulur.
// extern = "bu fonksiyon Rust'ta değil, dışarıda yazılmış" demektir.
#[link(name = "kernel32")]
unsafe extern "system" {
    fn LoadLibraryW(yol: *const u16) -> *mut c_void;
    fn GetProcAddress(dll: *mut c_void, isim: *const c_char) -> *mut c_void;
}

// struct = birbiriyle ilgili değerleri tek pakette toplar.
// Bu pakette DLL'den bulduğumuz üç fonksiyon duruyor.
struct Klavye {
    gonder: VeriGonder,
    oku: VeriOku,
    ayar_oku: AyarOku,
}

// #[derive(...)] = bu özellikleri Rust hazır versin:
// Clone, Copy: kopyalanabilsin.  Debug: {:?} ile ekrana yazılabilsin.
#[derive(Clone, Copy, Debug)]
struct Renk {
    kirmizi: u8,
    yesil: u8,
    mavi: u8,
}

// impl = "Klavye paketinin yapabildiği işler" bölümü.
impl Klavye {
    // Result = iş ya başarılıdır (Ok) ya da hatalıdır (Err).
    // Rust hatayı görmezden gelmene izin vermez, bu yüzden programlar daha sağlam olur.
    fn ac() -> Result<Klavye, String> {
        // Windows yazıları u16 sayı listesi olarak ister, sonunda da 0 olmalı.
        // Vec = uzayıp kısalabilen liste.
        let yol: Vec<u16> = DLL_YOLU.encode_utf16().chain([0]).collect();

        // unsafe = "Rust burayı kontrol edemez, sorumluluk bende" demektir.
        // Rust dışındaki bir DLL ile konuştuğumuz için gerekiyor.
        unsafe {
            let dll = LoadLibraryW(yol.as_ptr());
            if dll.is_null() {
                // null = boş adres, yani dosya açılamadı.
                return Err(format!("DLL açılamadı: {DLL_YOLU}"));
            }
            // Sondaki ? işareti: "hata varsa burada dur ve hatayı geri ver".
            // transmute: bulduğumuz adresi, yukarıda tarif ettiğimiz fonksiyona çevirir.
            Ok(Klavye {
                gonder: std::mem::transmute::<*mut c_void, VeriGonder>(bul(dll, "SetDCHU_Data")?),
                oku: std::mem::transmute::<*mut c_void, VeriOku>(bul(dll, "GetDCHU_Data_Buffer")?),
                ayar_oku: std::mem::transmute::<*mut c_void, AyarOku>(bul(dll, "ReadAppSettings")?),
            })
        }
    }

    // Işık komutu gönderen TEK yer burası. Komut numarası sabit olduğu için
    // yanlışlıkla fan gibi başka bir ayara komut gidemez.
    // &self = "bu Klavye paketini kullan" demektir.
    fn isik_gonder(&self, veri: [u8; 4]) -> i32 {
        unsafe { (self.gonder)(ISIK_KOMUTU, veri.as_ptr(), 4) }
    }

    // Klavye renkleri yeşil, kırmızı, mavi sırasıyla istiyor. En sona bölge gelir.
    // [u8; 4] = yan yana duran 4 tane u8.
    fn renk_ver(&self, r: Renk) -> i32 {
        self.isik_gonder([r.yesil, r.kirmizi, r.mavi, BOLGE])
    }

    // Control Center'ın kayıtlı ayarını okur, değiştirmez.
    // N = kaç tane sayı okunacağı. Rust bunu çağırdığımız yerden kendisi anlar.
    fn ayar<const N: usize>(&self, baslangic: i32) -> [u8; N] {
        let mut kutu = [0u8; N]; // N tane sıfır; DLL cevabı bunun içine yazacak
        unsafe { (self.ayar_oku)(2, baslangic, N as i32, kutu.as_mut_ptr()) };
        kutu // sonunda ; olmayan son satır, fonksiyonun geri verdiği değerdir
    }

    // Donanımın bildirdiği klavye ışığı tipini okur.
    fn isik_tipi(&self) -> u8 {
        let mut kutu = [0u8; 4096]; // cevap rahat sığsın diye bol yer ayırdık
        unsafe { (self.oku)(BILGI_KOMUTU, kutu.as_mut_ptr()) };
        kutu[0x0F] // listede saymaya 0'dan başlanır; tip bilgisi 15 numaralı yerde
    }
}

// DLL'in içinde ismi verilen fonksiyonu arar.
unsafe fn bul(dll: *mut c_void, isim: &str) -> Result<*mut c_void, String> {
    let c_isim = CString::new(isim).map_err(|e| e.to_string())?;
    let adres = unsafe { GetProcAddress(dll, c_isim.as_ptr()) };
    if adres.is_null() {
        Err(format!("DLL içinde {isim} bulunamadı"))
    } else {
        Ok(adres)
    }
}

fn bekle(saniye: u64) {
    sleep(Duration::from_secs(saniye));
}

fn main() -> Result<(), String> {
    let klavye = Klavye::ac()?;

    // ---- 1) SADECE OKU ----
    let tip = klavye.isik_tipi();
    // match = değere göre seçim yapar.  _ = "yukarıdakilerin hiçbiri değilse".
    let tip_adi = match tip {
        0x01 => "tek renk (renk değişmez)",
        0x02 => "3 bölge RGB",
        0x06 => "tek parça RGB",
        0xF3 => "tuş tuş RGB",
        _ => "bilinmiyor",
    };
    let parlaklik = klavye.ayar::<1>(35)[0];
    let [kirmizi, yesil, mavi] = klavye.ayar::<3>(81);
    let eski = Renk { kirmizi, yesil, mavi };
    let mod_no = klavye.ayar::<1>(32)[0];
    let acik = klavye.ayar::<1>(84)[0];

    println!("Işık tipi        : 0x{tip:02X} -> {tip_adi}"); // :02X = 16'lık yaz
    println!("Kayıtlı renk     : {eski:?}");
    println!("Kayıtlı parlaklık: {parlaklik} (Control Center'ın kademesi)");
    println!("Kayıtlı efekt no : {mod_no} (8 = sabit renk)");
    println!("Işık açık mı     : {acik} (1 = açık)");

    // BÖLGE DENEMESİ: sola kırmızı, ortaya yeşil, sağa mavi gönder.
    // Klavye gerçekten tek parçaysa hepsi aynı renk yanar.
    if std::env::args().nth(1).as_deref() == Some("bolge") {
        // Her üçlü grup: hangi bölge, adı ve [yeşil, kırmızı, mavi] sırasıyla rengi.
        let bolgeler: [(u8, &str, [u8; 3]); 3] = [
            (0xF0, "sol KIRMIZI", [0, 255, 0]),
            (0xF1, "orta YEŞİL", [255, 0, 0]),
            (0xF2, "sağ MAVİ", [0, 0, 255]),
        ];
        for (bolge, ad, [y, k, m]) in bolgeler {
            let cevap = klavye.isik_gonder([y, k, m, bolge]);
            println!("{ad} gönderildi -> DLL cevabı: {cevap}");
        }
        bekle(10);
        // Üç bölgeye de eski rengi geri ver.
        for (bolge, _, _) in bolgeler {
            klavye.isik_gonder([eski.yesil, eski.kirmizi, eski.mavi, bolge]);
        }
        println!("Eski renk geri verildi. Bitti.");
        return Ok(());
    }

    // Komutun sonuna "dene" yazılmadıysa burada bitir.
    if std::env::args().nth(1).as_deref() != Some("dene") {
        println!("Sadece okundu, ışığa dokunulmadı.");
        return Ok(()); // () = "geri verecek bir değer yok"
    }

    // Bu deneme sadece tek parça RGB klavye için yazıldı. != "eşit değil" demektir.
    if tip != 0x06 {
        return Err(String::from("Bu klavye tek parça RGB değil, deneme yapılmadı."));
    }

    // ---- 2) RENKLERİ DENE ----
    // Her satırda bir isim ve bir renk var. Böyle ikililere tuple denir.
    let renkler = [
        ("KIRMIZI", Renk { kirmizi: 255, yesil: 0, mavi: 0 }),
        ("YEŞİL", Renk { kirmizi: 0, yesil: 255, mavi: 0 }),
        ("BEYAZ", Renk { kirmizi: 255, yesil: 255, mavi: 255 }),
    ];
    // for = listedeki her eleman için içindekileri tekrarla.
    for (isim, renk) in renkler {
        let cevap = klavye.renk_ver(renk);
        println!("{isim} (3 saniye) -> DLL cevabı: {cevap}");
        bekle(3);
    }

    println!("Hız ölçümü: maviden kırmızıya 30 adımda geçiş");
    let kronometre = Instant::now();
    // 0..30 = 0'dan 29'a kadar say
    for adim in 0..30 {
        let miktar = (adim * 255 / 29) as u8; // as u8 = sayıyı u8 tipine çevir
        klavye.renk_ver(Renk { kirmizi: miktar, yesil: 0, mavi: 255 - miktar });
    }
    // as_secs_f64 = geçen süre, küsuratlı saniye olarak. 1000 ile çarpınca milisaniye.
    let ms = kronometre.elapsed().as_secs_f64() * 1000.0 / 30.0;
    println!("  bir komut ortalama {ms:.1} ms sürdü"); // :.1 = virgülden sonra 1 basamak
    bekle(1);

    // ---- 3) ESKİ HALİNE GETİR ----
    // Parlaklığa hiç dokunmadığımız için sadece rengi geri veriyoruz.
    klavye.renk_ver(eski);
    println!("Eski renk geri verildi. Bitti.");
    Ok(())
}

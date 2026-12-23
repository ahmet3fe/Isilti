// TUŞLAR: klavyede bir tuşa basıldığını fark eder.
//
// Hangi tuş olduğunu dışarıya söylemez, kaydetmez, hiçbir yere yazmaz.
// Sadece "basıldı" ya da "basılmadı" der. Tuş efekti seçili değilken hiç çalışmaz.

#[link(name = "user32")]
unsafe extern "system" {
    // Windows'a "şu numaralı tuş basılı mı?" diye sorar. i16 = eksi de olabilen küçük tam sayı.
    fn GetAsyncKeyState(tus: i32) -> i16;
}

pub struct TusTakibi {
    // Her tuş için: son baktığımızda basılı mıydı?
    // Tuş basılı tutulunca ışık sürekli yeniden parlamasın diye gerekiyor.
    basili: [bool; 256],
}

impl TusTakibi {
    pub fn yeni() -> TusTakibi {
        TusTakibi { basili: [false; 256] }
    }

    // Son bakıştan beri yeni bir tuşa basıldı mı?
    pub fn basildi_mi(&mut self) -> bool {
        let mut yeni_basis = false;
        // 1-7 arası fare tuşlarıdır, onları atlıyoruz.
        for tus in 8..255 {
            let durum = unsafe { GetAsyncKeyState(tus) };
            // Eksi sayı: tuş şu an basılı.
            // Son basamak 1 ise: biz bakmıyorken basılıp bırakılmış (çok hızlı basış).
            let simdi = durum < 0;
            let arada = durum & 1 == 1;
            let onceki = &mut self.basili[tus as usize];
            if !*onceki && (simdi || arada) {
                yeni_basis = true;
            }
            // * = adresin gösterdiği yerdeki değer. Yeni durumu oraya yazıyoruz.
            *onceki = simdi;
        }
        yeni_basis
    }
}

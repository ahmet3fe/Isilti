// ARAYÜZ: pencere. egui paketiyle çizilir.
//
// egui gerektikçe pencereyi baştan çizer (fare oynayınca ya da ışık rengi değişince). "Düğmeyi çiz, tıklandıysa şunu yap" diye
// yukarıdan aşağıya okunur, ayrı ayrı olay tanımlamak gerekmez.

use crate::ayarlar::Ayarlar;
use crate::baslangic::{self, Zil};
use crate::efektler::EFEKTLER;
use crate::isik::IsikMotoru;
use crate::renkler::{HAZIR_RENKLER, Renk, rgb};
use crate::simge::{self, Istekler};
use eframe::egui::{
    self, Align2, Button, Color32, CornerRadius, FontId, Frame, Margin, Pos2, Rect, RichText, Sense,
    Shadow, Slider, Stroke, Ui, ViewportCommand, vec2,
};
use std::sync::Arc;
use std::sync::atomic::Ordering;
use tray_icon::TrayIcon;

// Penceredeki sabit renkler. from_rgb = kırmızı, yeşil, mavi.
const ZEMIN: Color32 = Color32::from_rgb(16, 17, 19);
const YUZEY: Color32 = Color32::from_rgb(25, 27, 30);
const CIZGI: Color32 = Color32::from_rgb(43, 46, 51);
const YAZI: Color32 = Color32::from_rgb(233, 234, 236);
const SOLUK: Color32 = Color32::from_rgb(154, 159, 168);
const UYARI: Color32 = Color32::from_rgb(255, 176, 96);

const BOSLUK: f32 = 6.0; // ekrandaki tuşların arası

// Ekrandaki klavye. Her tuş: (yazısı, genişliği). 1.0 = normal harf tuşu.
const SIRALAR: &[&[(&str, f32)]] = &[
    &[("Esc", 1.0), ("F1", 1.0), ("F2", 1.0), ("F3", 1.0), ("F4", 1.0), ("F5", 1.0), ("F6", 1.0), ("F7", 1.0), ("F8", 1.0), ("F9", 1.0), ("F10", 1.0), ("F11", 1.0), ("F12", 1.0), ("Del", 1.0)],
    &[("\"", 1.0), ("1", 1.0), ("2", 1.0), ("3", 1.0), ("4", 1.0), ("5", 1.0), ("6", 1.0), ("7", 1.0), ("8", 1.0), ("9", 1.0), ("0", 1.0), ("*", 1.0), ("-", 1.0), ("Sil", 2.0)],
    &[("Tab", 1.5), ("Q", 1.0), ("W", 1.0), ("E", 1.0), ("R", 1.0), ("T", 1.0), ("Y", 1.0), ("U", 1.0), ("I", 1.0), ("O", 1.0), ("P", 1.0), ("Ğ", 1.0), ("Ü", 1.0), ("Enter", 1.5)],
    &[("Caps", 1.8), ("A", 1.0), ("S", 1.0), ("D", 1.0), ("F", 1.0), ("G", 1.0), ("H", 1.0), ("J", 1.0), ("K", 1.0), ("L", 1.0), ("Ş", 1.0), ("İ", 1.0), (",", 1.0), ("Enter", 1.2)],
    &[("Shift", 1.3), ("<", 1.0), ("Z", 1.0), ("X", 1.0), ("C", 1.0), ("V", 1.0), ("B", 1.0), ("N", 1.0), ("M", 1.0), ("Ö", 1.0), ("Ç", 1.0), (".", 1.0), ("Shift", 2.7)],
    &[("Ctrl", 1.3), ("Fn", 1.0), ("Win", 1.0), ("Alt", 1.2), ("", 6.0), ("AltGr", 1.2), ("Ctrl", 1.0), ("←", 1.0), ("↑", 1.0), ("↓", 1.0), ("→", 1.0)],
];

pub struct Pencere {
    motor: IsikMotoru,
    kayitli: Ayarlar, // dosyaya en son yazılan ayarlar
    kayit_hatasi: Option<String>,
    istekler: Arc<Istekler>,  // saatin yanındaki simgeden gelen istekler
    simge: Option<TrayIcon>,  // simgenin kendisi. None ise kurulamamıştır
    ekran_disi: bool,         // pencere ekranın dışında mı açıldı?
    gizlenecek: bool,         // pencere birazdan gizlensin mi?
    cikiyor: bool,            // menüden "Çık" dendi mi?
    otomatik: bool,           // Windows ile başlama açık mı?
    ikinci_renk: bool, // iki renkli animasyonda şu an 2. renk mi ayarlanıyor?
}

// Pencereyi açar ve kapanana kadar bekler.
// gizli = true ise pencere görünmez, sadece saatin yanındaki simge gelir.
pub fn ac(motor: IsikMotoru, ayarlar: Ayarlar, zil: Zil, gizli: bool) -> Result<(), String> {
    let mut pencere = egui::ViewportBuilder::default()
        .with_inner_size([980.0, 860.0])
        .with_min_inner_size([720.0, 480.0])
        .with_icon(simge::pencere_logosu());
    if gizli {
        // egui ilk açılışta pencereyi bir an gösteriyor. Görünmesin diye ekranın dışında açıyoruz.
        pencere = pencere.with_position([-10000.0, -10000.0]);
    }
    let secenekler = eframe::NativeOptions {
        viewport: pencere,
        ..Default::default() // kalan seçenekler varsayılan olsun
    };
    eframe::run_native(
        "Işıltı",
        secenekler,
        // Box = değeri ayrı bir bellek kutusuna koyar. egui pencereyi böyle istiyor.
        Box::new(move |cc| {
            gorunusu_ayarla(&cc.egui_ctx);
            // Motor, renk değişince pencereye haber verebilsin.
            motor.ortak.lock().unwrap().pencere = Some(cc.egui_ctx.clone());
            let istekler = Arc::new(Istekler::default());
            let simge = simge::kur(&cc.egui_ctx, &istekler);
            if simge.is_err() {
                // Simge yoksa pencere saklı kalmasın, hemen göster.
                istekler.goster.store(true, Ordering::Relaxed);
            }
            // Program ikinci kez açılmak istenirse var olan pencereyi göster.
            let (i, ctx) = (istekler.clone(), cc.egui_ctx.clone());
            zil.dinle(move || {
                i.goster.store(true, Ordering::Relaxed);
                ctx.request_repaint();
            });
            Ok(Box::new(Pencere {
                motor,
                kayitli: ayarlar,
                // Simge yoksa gizlenen pencereye ulaşılamaz, o zaman hiç gizleme.
                gizlenecek: gizli && simge.is_ok(),
                ekran_disi: gizli,
                kayit_hatasi: simge.as_ref().err().map(|e| format!("Saatin yanına simge konamadı: {e}")),
                simge: simge.ok(),
                istekler,
                cikiyor: false,
                otomatik: baslangic::acik_mi(),
                ikinci_renk: false,
            }))
        }),
    )
    .map_err(|e| format!("Pencere açılamadı: {e}"))
}

fn gorunusu_ayarla(ctx: &egui::Context) {
    // Windows'un kendi yazı tipini kullan. Bulunamazsa egui'ninki kalır.
    if let Ok(dosya) = std::fs::read(r"C:\Windows\Fonts\segoeui.ttf") {
        let mut yazi = egui::FontDefinitions::default();
        yazi.font_data.insert("segoe".into(), Arc::new(egui::FontData::from_owned(dosya)));
        if let Some(liste) = yazi.families.get_mut(&egui::FontFamily::Proportional) {
            liste.insert(0, "segoe".into()); // ilk sıraya koy, önce bu denensin
        }
        ctx.set_fonts(yazi);
    }
    ctx.set_theme(egui::Theme::Dark);
    ctx.all_styles_mut(|s| {
        s.spacing.item_spacing = vec2(8.0, 8.0);
        s.visuals.override_text_color = None;
        s.visuals.widgets.inactive.fg_stroke.color = YAZI;
        s.visuals.widgets.noninteractive.fg_stroke.color = YAZI;
        s.visuals.widgets.inactive.bg_fill = Color32::from_rgb(70, 74, 82);
        for (_, f) in s.text_styles.iter_mut() {
            f.size = f.size.max(15.0);
        }
    });
}

fn ekran_rengi(r: Renk) -> Color32 {
    Color32::from_rgb(r.kirmizi, r.yesil, r.mavi)
}

impl eframe::App for Pencere {
    // egui bunu pencere gizliyken de çağırır. Gösterme, gizleme ve çıkma burada yapılır.
    fn logic(&mut self, ctx: &egui::Context, _cerceve: &mut eframe::Frame) {
        // swap(false) = değeri al, yerine false koy. Her istek bir kez işlenir.
        if self.istekler.cik.swap(false, Ordering::Relaxed) {
            self.cikiyor = true;
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }
        // Çarpıya basıldıysa: kapanmayı iptal et, pencereyi gizle. ! = "değil"
        if ctx.input(|i| i.viewport().close_requested()) && !self.cikiyor && self.simge.is_some() {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            self.gizlenecek = true;
        }
        if self.istekler.goster.swap(false, Ordering::Relaxed) {
            self.gizlenecek = false;
            self.motor.ortak.lock().unwrap().gizli = false;
            if std::mem::take(&mut self.ekran_disi) {
                // Gizli başlamıştı, pencereyi ekranın içine al.
                ctx.send_viewport_cmd(ViewportCommand::OuterPosition(Pos2::new(120.0, 40.0)));
            }
            ctx.send_viewport_cmd(ViewportCommand::Visible(true));
            ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd(ViewportCommand::Focus); // öne getir
        }
        if self.gizlenecek {
            self.gizlenecek = false;
            self.motor.ortak.lock().unwrap().gizli = true;
            ctx.send_viewport_cmd(ViewportCommand::Visible(false));
        }
    }

    // egui bunu her karede çağırır. Pencerenin tamamı burada çizilir.
    fn ui(&mut self, ui: &mut Ui, _cerceve: &mut eframe::Frame) {
        // Motorun bilgilerini kopyala. Kilit bu parantezin sonunda açılır.
        let (mut ayar, simdiki, hata) = {
            let o = self.motor.ortak.lock().unwrap();
            (o.ayarlar, o.simdiki, o.hata.clone())
        };
        let mut tiklandi = false;

        let zemin = Frame::new().fill(ZEMIN).inner_margin(Margin::same(24));
        egui::CentralPanel::default().frame(zemin).show(ui, |ui| {
            // Pencere küçülürse içerik kaydırılabilsin.
            egui::ScrollArea::vertical().show(ui, |ui| {
                if let Some(acik) = ust_satir(ui, &mut ayar, self.otomatik) {
                    // Kutucuk değişti: Windows kaydını güncelle, sonra gerçek durumu oku.
                    self.kayit_hatasi =
                        baslangic::ayarla(acik).err().map(|e| format!("Otomatik başlatma ayarlanamadı: {e}"));
                    self.otomatik = baslangic::acik_mi();
                }
                // chain = iki listeyi arka arkaya ekler. Varsa hataları göster.
                for h in hata.iter().chain(self.kayit_hatasi.iter()) {
                    ui.colored_label(UYARI, h);
                }
                ui.add_space(8.0);
                tiklandi = klavye_ciz(ui, simdiki);
                ui.add_space(4.0);
                ui.colored_label(SOLUK, EFEKTLER[ayar.efekt].aciklama);
                ui.add_space(8.0);
                efekt_dugmeleri(ui, &mut ayar);
                ui.add_space(16.0);
                // Alt kısmı iki sütuna böl: solda renkler, sağda kaydırıcılar.
                ui.columns(2, |sutun| {
                    renk_secimi(&mut sutun[0], &mut ayar, &mut self.ikinci_renk);
                    kaydiricilar(&mut sutun[1], &mut ayar);
                });
            });
        });

        // Yeni seçimleri ışık motoruna ver.
        {
            let mut o = self.motor.ortak.lock().unwrap();
            o.ayarlar = ayar;
            // |= : biri bile doğruysa doğru olsun
            o.ekran_basisi |= tiklandi;
        }

        // Ayar değiştiyse kaydet. Kaydırıcı sürüklenirken bekle, bırakınca bir kez yaz.
        let fare_basili = ui.input(|i| i.pointer.any_down());
        if ayar != self.kayitli && !fare_basili {
            self.kayitli = ayar;
            self.kayit_hatasi = ayar.kaydet().err().map(|e| format!("Ayarlar kaydedilemedi: {e}"));
        }
    }
}

// "Windows ile başlat" kutucuğu değiştiyse yeni halini döner, değişmediyse None.
fn ust_satir(ui: &mut Ui, ayar: &mut Ayarlar, mut otomatik: bool) -> Option<bool> {
    let mut degisti = false;
    ui.horizontal(|ui| {
        ui.label(RichText::new("Işıltı").size(21.0).strong());
        // Kalan yeri sağdan sola doldur, kutucuk sağ köşede dursun.
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            // &mut ayar.acik = kutucuk bu değeri kendisi değiştirebilsin.
            ui.checkbox(&mut ayar.acik, "Işık açık");
            ui.add_space(12.0);
            degisti = ui.checkbox(&mut otomatik, "Windows ile başlat").changed();
        });
    });
    degisti.then_some(otomatik)
}

// Ekrandaki klavyeyi çizer. Bir tuşuna tıklandıysa true döner.
fn klavye_ciz(ui: &mut Ui, renk: Renk) -> bool {
    let kenar = 14.0;
    let yukseklik = |sira: usize| if sira == 0 { 30.0 } else { 44.0 };
    // sum = topla. Bütün sıraların boyu + aralar + kenarlar.
    let boy: f32 = (0..SIRALAR.len()).map(yukseklik).sum::<f32>()
        + BOSLUK * (SIRALAR.len() - 1) as f32
        + kenar * 2.0;
    let (alan, cevap) =
        ui.allocate_exact_size(vec2(ui.available_width(), boy), Sense::click_and_drag());
    let kalem = ui.painter(); // çizim yapan araç
    kalem.rect(alan, 12.0, Color32::from_rgb(10, 11, 12), Stroke::new(1.0, CIZGI), egui::StrokeKind::Inside);

    // Işık sönükken yazılar yine de okunsun diye en az koyu gri.
    let isik = ekran_rengi(rgb(renk.kirmizi.max(48), renk.yesil.max(48), renk.mavi.max(48)));

    // Fare şu an bir yere basıyorsa neresi? Bu karede mi basıldı?
    let fare = if cevap.is_pointer_button_down_on() { ui.input(|i| i.pointer.interact_pos()) } else { None };
    let yeni_tik = ui.input(|i| i.pointer.any_pressed());
    let mut tiklandi = false;

    let mut y = alan.top() + kenar;
    for (no, sira) in SIRALAR.iter().enumerate() {
        let toplam: f32 = sira.iter().map(|tus| tus.1).sum();
        // Genişliği 1.0 olan tuş kaç piksel?
        let birim = (alan.width() - kenar * 2.0 - BOSLUK * (sira.len() - 1) as f32) / toplam;
        let mut x = alan.left() + kenar;
        for (yazi, en) in sira.iter() {
            let mut kutu = Rect::from_min_size(Pos2::new(x, y), vec2(en * birim, yukseklik(no)));
            x += en * birim + BOSLUK;
            if fare.is_some_and(|f| kutu.contains(f)) {
                tiklandi |= yeni_tik;
                kutu = kutu.translate(vec2(0.0, 2.0)); // basılmış gibi aşağı kaydır
            }
            // Önce parlama, üstüne tuş, en üste yazı.
            let parlama = Shadow { offset: [0, 0], blur: 10, spread: 1, color: isik };
            kalem.add(parlama.as_shape(kutu, CornerRadius::same(5)));
            kalem.rect_filled(kutu, 5.0, Color32::from_rgb(27, 29, 32));
            kalem.text(kutu.center(), Align2::CENTER_CENTER, *yazi, FontId::proportional(13.0), isik);
        }
        y += yukseklik(no) + BOSLUK;
    }
    tiklandi
}

fn efekt_dugmeleri(ui: &mut Ui, ayar: &mut Ayarlar) {
    let genislik = (ui.available_width() - 5.0 * 8.0) / 6.0;
    // chunks(6) = listeyi altışarlı gruplara böl. Her grup bir satır olur.
    for (satir, grup) in EFEKTLER.chunks(6).enumerate() {
        ui.horizontal(|ui| {
            for (i, efekt) in grup.iter().enumerate() {
                let no = satir * 6 + i;
                let secili = ayar.efekt == no;
                // Seçili düğme açık renk zemin, koyu yazı olur.
                let (dolgu, yazi) = if secili { (YAZI, ZEMIN) } else { (YUZEY, YAZI) };
                let dugme = Button::new(RichText::new(efekt.ad).color(yazi))
                    .fill(dolgu)
                    .stroke(Stroke::new(1.0, if secili { YAZI } else { CIZGI }))
                    .corner_radius(8.0);
                if ui.add_sized([genislik, 44.0], dugme).clicked() {
                    ayar.efekt = no;
                }
            }
        });
    }
}

fn renk_secimi(ui: &mut Ui, ayar: &mut Ayarlar, ikinci: &mut bool) {
    let renk_sayisi = EFEKTLER[ayar.efekt].renk_sayisi;
    // Animasyon kendi renklerini kullanıyorsa bu bölüm soluk ve tıklanamaz olur.
    ui.add_enabled_ui(renk_sayisi > 0, |ui| {
        if renk_sayisi == 2 {
            // İki renkli animasyon: hangisini değiştireceğini seç.
            ui.horizontal(|ui| {
                ui.radio_value(ikinci, false, "1. renk");
                ui.radio_value(ikinci, true, "2. renk");
            });
        } else {
            *ikinci = false;
            ui.label("Renk");
        }
        // Bundan sonrası seçilen rengi değiştirir. &mut = asıl değerin kendisi, kopyası değil.
        let secilen = if *ikinci { &mut ayar.renk2 } else { &mut ayar.renk };

        ui.horizontal_wrapped(|ui| {
            for (ad, renk) in HAZIR_RENKLER {
                let (alan, cevap) = ui.allocate_exact_size(vec2(30.0, 30.0), Sense::click());
                ui.painter().circle_filled(alan.center(), 12.5, ekran_rengi(*renk));
                if secilen == renk {
                    ui.painter().circle_stroke(alan.center(), 14.5, Stroke::new(2.0, Color32::WHITE));
                }
                // on_hover_text = fare üstünde durunca adını göster
                if cevap.on_hover_text(*ad).clicked() {
                    *secilen = *renk;
                }
            }
        });
        ui.horizontal(|ui| {
            // Renk seçme kutusu üç sayılık bir liste istiyor, ona çevirip geri alıyoruz.
            let mut k = [secilen.kirmizi, secilen.yesil, secilen.mavi];
            if ui.color_edit_button_srgb(&mut k).changed() {
                *secilen = rgb(k[0], k[1], k[2]);
            }
            ui.colored_label(SOLUK, "Kutuya tıkla ya da RGB ile ayarla");
        });
        // RGB kaydırıcıları: her renk 0-255 arası.
        ui.spacing_mut().slider_width = (ui.available_width() - 130.0).max(80.0);
        for (ad, deger) in [
            ("Kırmızı", &mut secilen.kirmizi),
            ("Yeşil", &mut secilen.yesil),
            ("Mavi", &mut secilen.mavi),
        ] {
            ui.horizontal(|ui| {
                ui.add_sized([56.0, 20.0], egui::Label::new(ad));
                // Sağdaki sayıya tıklayıp klavyeden de yazabilirsin.
                ui.add(Slider::new(deger, 0..=255));
            });
        }
    });
}

fn kaydiricilar(ui: &mut Ui, ayar: &mut Ayarlar) {
    ui.spacing_mut().slider_width = ui.available_width();
    ui.label(format!("Parlaklık: %{}", ayar.parlaklik));
    // 0..=100 : 0'dan 100'e kadar, 100 dahil
    ui.add(Slider::new(&mut ayar.parlaklik, 0..=100).show_value(false));
    ui.add_space(12.0);
    // Sabit renkte hızın anlamı yok.
    ui.add_enabled_ui(EFEKTLER[ayar.efekt].kod != "sabit", |ui| {
        ui.label(format!("Hız: {}", ayar.hiz));
        ui.add(Slider::new(&mut ayar.hiz, 1..=10).show_value(false));
    });
}

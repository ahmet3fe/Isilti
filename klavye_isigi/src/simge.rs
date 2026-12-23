// SİMGE: saatin yanındaki küçük logo ve sağ tık menüsü.

use eframe::egui;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use tray_icon::menu::{Menu, MenuEvent, MenuItem};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

// Simgeden pencereye giden istekler.
// AtomicBool = iki iş parçacığının güvenle paylaşabildiği true/false.
#[derive(Default)]
pub struct Istekler {
    pub goster: AtomicBool,
    pub cik: AtomicBool,
}

// Logo dosyası derlenirken programın içine konur (include_bytes), yanında taşımak gerekmez.
pub fn pencere_logosu() -> egui::IconData {
    eframe::icon_data::from_png_bytes(include_bytes!("../logo/logo-64.png")).unwrap_or_default()
}

// Simgeyi kurar. Geri verdiği TrayIcon durduğu sürece simge görünür.
pub fn kur(ctx: &egui::Context, istekler: &Arc<Istekler>) -> Result<TrayIcon, String> {
    let menu = Menu::new();
    // true = tıklanabilir, None = kısayol tuşu yok
    let goster = MenuItem::new("Pencereyi göster", true, None);
    let cik = MenuItem::new("Çık", true, None);
    menu.append_items(&[&goster, &cik]).map_err(|e| e.to_string())?;

    // İstek işaretini koyar ve pencereyi uyandırır.
    let (i, c) = (istekler.clone(), ctx.clone());
    let (goster_no, cik_no) = (goster.id().clone(), cik.id().clone());
    MenuEvent::set_event_handler(Some(Arc::new(move |olay: MenuEvent| {
        if olay.id == goster_no {
            i.goster.store(true, Ordering::Relaxed);
        } else if olay.id == cik_no {
            i.cik.store(true, Ordering::Relaxed);
        }
        c.request_repaint();
    })));

    // Simgeye sol tık: pencereyi göster.
    let (i, c) = (istekler.clone(), ctx.clone());
    TrayIconEvent::set_event_handler(Some(move |olay: TrayIconEvent| {
        // matches! = "olay şu kalıba uyuyor mu?"  .. = kalan bilgiler önemli değil
        if matches!(
            olay,
            TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. }
        ) {
            i.goster.store(true, Ordering::Relaxed);
            c.request_repaint();
        }
    }));

    let logo = eframe::icon_data::from_png_bytes(include_bytes!("../logo/logo-32.png"))
        .map_err(|e| e.to_string())?;
    let logo = Icon::from_rgba(logo.rgba, logo.width, logo.height).map_err(|e| e.to_string())?;
    TrayIconBuilder::new()
        .with_icon(logo)
        .with_tooltip("Işıltı")
        .with_menu(Box::new(menu))
        .with_menu_on_left_click(false) // menü sadece sağ tıkla açılsın
        .build()
        .map_err(|e| e.to_string())
}

// Bu dosya program derlenirken çalışır, programın içinde yer almaz.
// Görevi: logoyu .exe dosyasının simgesi yapmak.
fn main() {
    println!("cargo:rerun-if-changed=logo/logo.ico"); // logo değişirse yeniden derle
    let mut kaynak = winresource::WindowsResource::new();
    kaynak.set_icon("logo/logo.ico");
    kaynak.set("FileDescription", "Işıltı"); // Görev Yöneticisi'nde görünen ad
    kaynak.set("ProductName", "Işıltı");
    // expect = hata olursa bu yazıyla dur
    kaynak.compile().expect("logo programa eklenemedi");
}

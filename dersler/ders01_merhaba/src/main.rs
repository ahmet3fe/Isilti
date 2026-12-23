// "//" ile başlayan satırlar açıklamadır. Bilgisayar bunları okumaz, bizim içindir.

// fn  = fonksiyon, yani bir işi yapan kod parçası.
// main = programın başladığı yer. Her Rust programı buradan çalışmaya başlar.
// { } = fonksiyonun içindeki kodların başını ve sonunu gösterir.
fn main() {
    // println! ekrana bir satır yazı yazar.
    // Sonundaki ; işareti "bu komut bitti" demektir.
    println!("Merhaba! Rust çalışıyor.");

    // let = "bir değer sakla ve ona isim ver" demektir. Buna değişken denir.
    // Rust'ta değişkenin değeri normalde sonradan DEĞİŞTİRİLEMEZ.
    let renk = "mavi";

    // mut = "bu değer sonradan değişebilir" demektir (mutable = değişebilir).
    // u8  = 0 ile 255 arasında tam sayı. Renk ve ışık değerleri için çok kullanılır.
    let mut parlaklik: u8 = 100;

    // { } içine yazdığımız değişkenin değeri ekranda onun yerine gelir.
    println!("Renk: {renk}, parlaklık: {parlaklik}");

    // Değeri 50 artırıyoruz. Yukarıda mut yazmasaydık Rust burada hata verirdi.
    parlaklik += 50;
    println!("Artırdıktan sonra parlaklık: {parlaklik}");
}

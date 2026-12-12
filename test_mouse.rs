fn main() {
    println!("Mouse event testi başlıyor...");
    println!("Mouse'un yan tuşlarına basın (Ctrl+C ile çıkış)");
    
    if let Err(e) = rdev::listen(|event| {
        println!("Event: {:?}", event);
    }) {
        eprintln!("Hata: {:?}", e);
    }
}
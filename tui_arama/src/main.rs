use std::env;
use std::fs;
use std::path::Path;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        println!("Kullanım: tui_arama <aranacak_kelime> [klasor_yolu]");
        return;
    }
    let aranan = &args[1];
    let kok = args.get(2).map(String::as_str).unwrap_or(".");
    println!("'{}' dizininde '{}' aranıyor...\n", kok, aranan);

    let mut eslesme = 0;
    tara(Path::new(kok), aranan, &mut eslesme);
    println!("\nToplam {} eşleşme bulundu.", eslesme);
}

fn tara(dizin: &Path, aranan: &str, sayac: &mut usize) {
    let Ok(girdiler) = fs::read_dir(dizin) else { return };
    for girdi in girdiler.flatten() {
        let yol = girdi.path();
        if let Some(ad) = yol.file_name().and_then(|n| n.to_str()) {
            if ad.starts_with('.') || ad == "target" {
                continue;
            }
        }
        if yol.is_dir() {
            tara(&yol, aranan, sayac);
        } else if let Ok(icerik) = fs::read_to_string(&yol) {
            for (no, satir) in icerik.lines().enumerate() {
                if satir.contains(aranan) {
                    println!("{}:{} -> {}", yol.display(), no + 1, satir.trim());
                    *sayac += 1;
                }
            }
        }
    }
}

use std::collections::hash_map::DefaultHasher;
use std::env;
use std::fs;
use std::hash::{Hash, Hasher};
use std::time::{SystemTime, UNIX_EPOCH};

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        println!("Kullanım:\n  kasa_araci kilitle <dosya> <parola>\n  kasa_araci coz <dosya.kilit> <parola>\n  kasa_araci parola [uzunluk]");
        return;
    }
    match args[1].as_str() {
        "kilitle" if args.len() == 4 => {
            let veri = fs::read(&args[2]).expect("Dosya okunamadı");
            let hedef = format!("{}.kilit", args[2]);
            fs::write(&hedef, akis_sifrele(&veri, &args[3])).expect("Yazılamadı");
            println!("Kilitlendi -> {}", hedef);
        }
        "coz" if args.len() == 4 => {
            let veri = fs::read(&args[2]).expect("Dosya okunamadı");
            let hedef = args[2].strip_suffix(".kilit").unwrap_or("cozulmus_dosya");
            fs::write(hedef, akis_sifrele(&veri, &args[3])).expect("Yazılamadı");
            println!("Çözüldü -> {}", hedef);
        }
        "parola" => {
            let u: usize = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(16);
            println!("Üretilen Parola: {}", parola_uret(u));
        }
        _ => println!("Eksik veya hatalı parametre!"),
    }
}

fn akis_sifrele(veri: &[u8], parola: &str) -> Vec<u8> {
    let mut cikti = Vec::with_capacity(veri.len());
    let mut durum: u64 = 0x9E3779B97F4A7C15;
    for b in parola.as_bytes() { durum = durum.rotate_left(7) ^ (*b as u64); }
    for (i, &byte) in veri.iter().enumerate() {
        let mut h = DefaultHasher::new();
        durum.hash(&mut h); i.hash(&mut h);
        cikti.push(byte ^ ((h.finish() & 0xFF) as u8));
    }
    cikti
}

fn parola_uret(uzunluk: usize) -> String {
    let k = b"ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz23456789!@#$%&*+-=";
    let mut s = String::with_capacity(uzunluk);
    let mut tohum = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos() as u64;
    for i in 0..uzunluk {
        let mut h = DefaultHasher::new();
        tohum.hash(&mut h); i.hash(&mut h); tohum = h.finish();
        s.push(k[(tohum as usize) % k.len()] as char);
    }
    s
}

use ortak_veri::SistemDurumu;
use std::{env, io::{Read, Write}, net::TcpStream};

fn sor(yol: &str) -> Option<String> {
    let mut s = TcpStream::connect("127.0.0.1:8080").ok()?;
    let _ = s.write_all(format!("GET {} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n", yol).as_bytes());
    let mut y = String::new(); s.read_to_string(&mut y).ok()?;
    y.split("\r\n\r\n").nth(1).map(String::from)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() == 3 && args[1] == "kill" {
        println!("{}", sor(&format!("/kill/{}", args[2])).unwrap_or_else(|| "Servis kapalı!".into()));
        return;
    }
    if let Some(d) = sor("/api").and_then(|g| SistemDurumu::coz(&g)) {
        println!("RAM: {} / {} MB | CPU: %{} | Disk: {}/{} GB | Sıcaklık: {:.1}°C",
            d.ram_kul, d.ram_top, d.cpu, d.disk_kul_gb, d.disk_top_gb, d.sicaklik);
        println!("\nEn Çok RAM Kullananlar:");
        for s in d.surecler { println!("  PID {:<6} | {:<20} | {} MB", s.pid, s.ad, s.ram_mb); }
    } else { eprintln!("Servis kapalı!"); }
}

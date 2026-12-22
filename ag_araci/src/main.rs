use std::env;
use std::fs;
use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream, ToSocketAddrs};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        println!("Kullanım:\n  ag_araci tara <ip> [bas] [bit]\n  ag_araci paylas [klasor] [port]");
        return;
    }
    match args[1].as_str() {
        "tara" => {
            let hedef = args.get(2).map(String::as_str).unwrap_or("127.0.0.1");
            let bas: u16 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(1);
            let bit: u16 = args.get(4).and_then(|s| s.parse().ok()).unwrap_or(1024);
            port_tara(hedef, bas, bit);
        }
        "paylas" => {
            let klasor = args.get(2).map(String::as_str).unwrap_or(".");
            let port: u16 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(9090);
            dosya_paylas(klasor, port);
        }
        _ => println!("Bilinmeyen komut."),
    }
}

fn port_tara(hedef: &str, bas: u16, bit: u16) {
    println!("{} üzerinde {}-{} portları taranıyor...", hedef, bas, bit);
    let (tx, rx) = mpsc::channel();
    for port in bas..=bit {
        let tx = tx.clone();
        let h = hedef.to_string();
        thread::spawn(move || {
            if let Ok(mut addrs) = format!("{}:{}", h, port).to_socket_addrs() {
                if let Some(addr) = addrs.next() {
                    if TcpStream::connect_timeout(&addr, Duration::from_millis(250)).is_ok() {
                        let _ = tx.send(port);
                    }
                }
            }
        });
    }
    drop(tx);
    let mut aciklar: Vec<u16> = rx.iter().collect();
    aciklar.sort_unstable();
    println!("Açık Portlar: {:?}", aciklar);
}

fn dosya_paylas(klasor: &str, port: u16) {
    let listener = TcpListener::bind(format!("0.0.0.0:{}", port)).expect("Port bağlanamadı!");
    println!("'{}' klasörü 0.0.0.0:{} adresinden ağa açıldı!", klasor, port);
    for mut stream in listener.incoming().flatten() {
        let mut buf = [0u8; 1024];
        let n = stream.read(&mut buf).unwrap_or(0);
        let istek = String::from_utf8_lossy(&buf[..n]);
        let yol = istek.lines().next().and_then(|l| l.split_whitespace().nth(1)).unwrap_or("/");
        let temiz = yol.trim_start_matches('/').replace("..", "");
        let tam = if temiz.is_empty() { klasor.to_string() } else { format!("{}/{}", klasor, temiz) };

        if let Ok(veri) = fs::read(&tam) {
            let baslik = format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", veri.len());
            let _ = stream.write_all(baslik.as_bytes());
            let _ = stream.write_all(&veri);
        } else {
            let mut liste = String::from("<!DOCTYPE html><html><meta charset='utf-8'><body style='font-family:sans-serif;background:#18181b;color:#fff;padding:20px'><h2>antiX Dosya Paylaşımı</h2><ul>");
            if let Ok(okuyucu) = fs::read_dir(klasor) {
                for g in okuyucu.flatten() {
                    if let Ok(ad) = g.file_name().into_string() {
                        liste.push_str(&format!("<li><a style='color:#60a5fa' href='/{}'>{}</a></li>", ad, ad));
                    }
                }
            }
            liste.push_str("</ul></body></html>");
            let yanit = format!("HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", liste.len(), liste);
            let _ = stream.write_all(yanit.as_bytes());
        }
        let _ = stream.flush();
        let _ = stream.shutdown(Shutdown::Both);
    }
}

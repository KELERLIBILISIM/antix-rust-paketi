use ortak_veri::{SistemDurumu, Surec};
use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener};
use std::process::Command;
use std::time::{Duration, Instant};
use sysinfo::{Components, Disks, Pid, ProcessesToUpdate, System};

fn main() {
    let listener = TcpListener::bind("127.0.0.1:8080").expect("8080 portu kullanımda!");
    println!("Web Paneli & API 127.0.0.1:8080 üzerinde aktif...");
    let mut sys = System::new_all();
    let mut disks = Disks::new_with_refreshed_list();
    let mut comps = Components::new_with_refreshed_list();
    let mut son_uyari = Instant::now() - Duration::from_secs(120);

    for mut stream in listener.incoming().flatten() {
        let mut buf = [0u8; 512];
        let n = stream.read(&mut buf).unwrap_or(0);
        let istek = String::from_utf8_lossy(&buf[..n]);
        let yol = istek.lines().next().and_then(|l| l.split_whitespace().nth(1)).unwrap_or("/");

        sys.refresh_memory();
        sys.refresh_cpu_usage();
        sys.refresh_processes(ProcessesToUpdate::All, true);
        disks.refresh(true);
        comps.refresh(true);

        let ram_yuzde = (sys.used_memory() as f32 / sys.total_memory().max(1) as f32) * 100.0;
        if ram_yuzde >= 85.0 && son_uyari.elapsed() >= Duration::from_secs(60) {
            let _ = Command::new("notify-send")
                .args(["-u", "critical", "antiX RAM Uyarısı", &format!("Bellek kullanımı %{:.0} seviyesine ulaştı!", ram_yuzde)])
                .spawn();
            son_uyari = Instant::now();
        }

        let (tur, govde) = if let Some(pid_s) = yol.strip_prefix("/kill/") {
            let msg = pid_s.parse::<u32>().ok().and_then(|pid| sys.process(Pid::from_u32(pid)))
                .map(|p| if p.kill() { format!("Kapatıldı: {}", p.name().to_string_lossy()) } else { "Yetki yetersiz!".into() })
                .unwrap_or_else(|| "Süreç bulunamadı".into());
            ("text/plain", msg)
        } else {
            let d = veri_topla(&sys, &disks, &comps);
            if yol == "/api" { ("text/plain", d.kodla()) } else { ("text/html", html_panel(&d)) }
        };

        let yanit = format!("HTTP/1.1 200 OK\r\nContent-Type: {}; charset=utf-8\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{}", tur, govde.len(), govde);
        let _ = stream.write_all(yanit.as_bytes());
        let _ = stream.flush();
        let _ = stream.shutdown(Shutdown::Both);
    }
}

fn veri_topla(sys: &System, disks: &Disks, comps: &Components) -> SistemDurumu {
    let (mut d_top, mut d_bos) = (0, 0);
    for d in disks.list() {
        if d.mount_point().to_str() == Some("/") {
            d_top = d.total_space() / 1_073_741_824;
            d_bos = d.available_space() / 1_073_741_824;
            break;
        }
    }
    let sicaklik = comps.list().iter().filter_map(|c| c.temperature()).fold(0.0_f32, f32::max);
    let mut surecler: Vec<Surec> = sys.processes().iter().map(|(pid, p)| Surec {
        pid: pid.as_u32(), ad: p.name().to_string_lossy().into_owned(), ram_mb: p.memory() / 1024 / 1024,
    }).filter(|s| s.ram_mb > 0).collect();
    surecler.sort_by(|a, b| b.ram_mb.cmp(&a.ram_mb));
    surecler.truncate(8);

    SistemDurumu {
        ram_kul: sys.used_memory() / 1024 / 1024, ram_top: sys.total_memory() / 1024 / 1024,
        cekirdek: sys.cpus().len(), cpu: sys.global_cpu_usage(),
        disk_kul_gb: d_top.saturating_sub(d_bos), disk_top_gb: d_top, sicaklik, surecler,
    }
}

fn html_panel(d: &SistemDurumu) -> String {
    let mut satirlar = String::new();
    for s in &d.surecler {
        satirlar.push_str(&format!(
            "<tr><td>{}</td><td>{}</td><td>{} MB</td><td><button onclick=\"fetch('/kill/{}').then(()=>location.reload())\">Kapat</button></td></tr>",
            s.pid, s.ad, s.ram_mb, s.pid
        ));
    }
    format!(r#"<!DOCTYPE html><html><head><meta charset="utf-8"><meta http-equiv="refresh" content="3"><title>antiX Rust Panel</title>
<style>body{{font-family:sans-serif;background:#18181b;color:#f4f4f5;max-width:720px;margin:20px auto;padding:0 15px}}
.kart{{background:#27272a;padding:14px;border-radius:8px;margin-bottom:12px}}table{{width:100%;border-collapse:collapse}}
td,th{{padding:8px;border-bottom:1px solid #3f3f46;text-align:left}}button{{background:#dc2626;color:#fff;border:0;padding:5px 10px;border-radius:4px;cursor:pointer}}</style></head>
<body><h2>antiX Canlı Rust Sistem Paneli</h2>
<div class="kart"><b>RAM:</b> {} / {} MB &nbsp;|&nbsp; <b>CPU:</b> %{} ({} Çekirdek) &nbsp;|&nbsp; <b>Disk (/):</b> {} / {} GB &nbsp;|&nbsp; <b>Sıcaklık:</b> {:.1}°C</div>
<div class="kart"><h3>En Çok RAM Kullananlar</h3><table><tr><th>PID</th><th>Program</th><th>RAM</th><th>İşlem</th></tr>{}</table></div></body></html>"#,
        d.ram_kul, d.ram_top, d.cpu, d.cekirdek, d.disk_kul_gb, d.disk_top_gb, d.sicaklik, satirlar)
}

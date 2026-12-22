use eframe::egui;
use ortak_veri::SistemDurumu;
use std::collections::VecDeque;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::{Duration, Instant};

fn main() -> eframe::Result {
    eframe::run_native("antiX Sistem Kontrol Paneli", eframe::NativeOptions::default(), Box::new(|_| Ok(Box::new(Panel::yeni()))))
}

struct Panel {
    veri: Option<SistemDurumu>,
    zaman: Instant,
    hata: bool,
    mesaj: String,
    ram_gecmis: VecDeque<f32>,
    cpu_gecmis: VecDeque<f32>,
}

impl Panel {
    fn yeni() -> Self {
        let mut p = Self {
            veri: None, zaman: Instant::now() - Duration::from_secs(5), hata: false, mesaj: String::new(),
            ram_gecmis: VecDeque::with_capacity(60), cpu_gecmis: VecDeque::with_capacity(60),
        };
        p.yenile(); p
    }
    fn sor(yol: &str) -> Option<String> {
        let mut s = TcpStream::connect("127.0.0.1:8080").ok()?;
        let _ = s.write_all(format!("GET {} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n", yol).as_bytes());
        let mut y = String::new(); s.read_to_string(&mut y).ok()?;
        y.split("\r\n\r\n").nth(1).map(String::from)
    }
    fn yenile(&mut self) {
        if let Some(d) = Self::sor("/api").and_then(|g| SistemDurumu::coz(&g)) {
            if self.ram_gecmis.len() >= 60 { self.ram_gecmis.pop_front(); }
            if self.cpu_gecmis.len() >= 60 { self.cpu_gecmis.pop_front(); }
            self.ram_gecmis.push_back((d.ram_kul as f32 / d.ram_top.max(1) as f32) * 100.0);
            self.cpu_gecmis.push_back(d.cpu.clamp(0.0, 100.0));
            self.veri = Some(d); self.hata = false;
        } else { self.hata = true; }
        self.zaman = Instant::now();
    }
    fn grafik_ciz(ui: &mut egui::Ui, veriler: &VecDeque<f32>, renk: egui::Color32) {
        let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 38.0), egui::Sense::hover());
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 4.0, egui::Color32::from_gray(30));
        if veriler.len() < 2 { return; }
        let adim = rect.width() / 59.0;
        let noktalar: Vec<egui::Pos2> = veriler.iter().enumerate().map(|(i, &v)| {
            egui::pos2(rect.left() + i as f32 * adim, rect.bottom() - (v / 100.0) * rect.height())
        }).collect();
        painter.add(egui::Shape::line(noktalar, egui::Stroke::new(2.0, renk)));
    }
}

impl eframe::App for Panel {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        if self.zaman.elapsed() >= Duration::from_secs(1) { self.yenile(); }
        ctx.request_repaint_after(Duration::from_secs(1));

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("antiX Canlı Sistem & Süreç Yöneticisi");
            ui.separator();
            if self.hata { ui.colored_label(egui::Color32::RED, "Servis kapalı! (ag_servisi başlatın)"); return; }
            if !self.mesaj.is_empty() { ui.colored_label(egui::Color32::YELLOW, &self.mesaj); }

            let mut kapat_pid = None;
            if let Some(d) = &self.veri {
                ui.label(format!("RAM: {} / {} MB", d.ram_kul, d.ram_top));
                Self::grafik_ciz(ui, &self.ram_gecmis, egui::Color32::LIGHT_GREEN);
                ui.label(format!("CPU: %{} ({} Çekirdek) | Sıcaklık: {:.1}°C | Disk (/): {}/{} GB", d.cpu, d.cekirdek, d.sicaklik, d.disk_kul_gb, d.disk_top_gb));
                Self::grafik_ciz(ui, &self.cpu_gecmis, egui::Color32::LIGHT_BLUE);

                ui.separator();
                ui.heading("En Çok RAM Kullananlar");
                egui::Grid::new("tablo").striped(true).show(ui, |ui| {
                    ui.strong("PID"); ui.strong("Program"); ui.strong("RAM"); ui.strong("İşlem"); ui.end_row();
                    for s in &d.surecler {
                        ui.label(s.pid.to_string()); ui.label(&s.ad); ui.label(format!("{} MB", s.ram_mb));
                        if ui.button("Kapat").clicked() { kapat_pid = Some(s.pid); }
                        ui.end_row();
                    }
                });
            }
            if let Some(pid) = kapat_pid {
                if let Some(m) = Self::sor(&format!("/kill/{}", pid)) { self.mesaj = m; self.yenile(); }
            }
        });
    }
}

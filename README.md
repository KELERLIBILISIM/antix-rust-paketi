# antiX Rust Çoklu Sistem ve Uygulama Paketi

Debian/antiX Linux üzerinde geliştirilmiş, 8 modülden oluşan yüksek performanslı Rust çalışma alanı.

## Modüller
- **`ortak_veri`**: Sistem metrikleri ve süreç listesi için ortak serileştirme kütüphanesi.
- **`ag_servisi`**: RAM, CPU, disk, sıcaklık verilerini sunan, %85 RAM uyarısı veren, canlı Web Paneli (`http://127.0.0.1:8080`) ve süreç sonlandırma (`/kill/<PID>`) sağlayan arka plan servisi.
- **`gui_uygulama`**: `egui`/`eframe` tabanlı, son 60 saniyelik canlı çizgi grafiklere ve tek tıkla program kapatma tablosuna sahip masaüstü kontrol paneli.
- **`cli_araci`**: Terminalden anlık sistem raporu alan ve süreç sonlandıran CLI istemcisi.
- **`ag_araci`**: Çok iş parçacıklı hızlı port tarayıcı (`tara`) ve yerel ağ dosya paylaşım sunucusu (`paylas`).
- **`kasa_araci`**: Dosya kilitleme/çözme ve kriptografik parola üretici CLI aracı.
- **`oyun_2d`**: `macroquad` ile geliştirilmiş 60 FPS yerçekimi ve sekme fiziğine sahip 2D arcade oyunu.
- **`rust_hizlandirici`**: `PyO3` ile Python içinden doğrudan `import` edilebilen yüksek hızlı Rust uzantı modülü.

## Derleme
```bash
cargo build --release --workspace
```

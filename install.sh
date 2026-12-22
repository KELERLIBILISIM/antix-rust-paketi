#!/usr/bin/env bash
set -e

echo "=== antiX Rust Paketi Kurulumu Başlıyor ==="

echo "[1/4] Sistem kütüphaneleri kuruluyor..."
sudo apt-get update
sudo apt-get install -y build-essential curl libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev libxkbcommon-dev libssl-dev libx11-dev libxi-dev libgl1-mesa-dev libasound2-dev python3-dev

if ! command -v cargo &> /dev/null; then
    echo "[2/4] Rust kuruluyor..."
    curl --proto '=https' --tlsv1.2 -sSf https://rustup.rs | sh -s -- -y
    source "$HOME/.cargo/env"
else
    echo "[2/4] Rust zaten kurulu: $(cargo --version)"
fi

echo "[3/4] Tüm modüller release modunda derleniyor..."
cargo build --release --workspace

echo "[4/4] İkili dosyalar /usr/local/bin/ dizinine kuruluyor..."
sudo cp target/release/ag_servisi target/release/cli_araci target/release/gui_uygulama target/release/ag_araci target/release/kasa_araci target/release/oyun_2d /usr/local/bin/
cp target/release/librust_hizlandirici.so ./rust_hizlandirici.so

echo "=== Kurulum Tamamlandı! ==="
echo "Kullanılabilir komutlar: ag_servisi, gui_uygulama, cli_araci, ag_araci, kasa_araci, oyun_2d"

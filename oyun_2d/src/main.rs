use macroquad::prelude::*;

struct Kaya {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    r: f32,
}

#[macroquad::main("antiX Rust 2D Fizik Arcade")]
async fn main() {
    let mut oyuncu_x = screen_width() / 2.0;
    let mut oyuncu_y = screen_height() - 60.0;
    let mut oyuncu_vy = 0.0_f32;
    let mut kayalar: Vec<Kaya> = Vec::new();
    let mut skor = 0_u32;
    let mut oyun_bitti = false;
    let mut sayac = 0.0_f32;

    loop {
        let dt = get_frame_time();
        clear_background(Color::from_rgba(18, 18, 24, 255));

        if !oyun_bitti {
            sayac += dt;
            if is_key_down(KeyCode::Left) || is_key_down(KeyCode::A) { oyuncu_x -= 360.0 * dt; }
            if is_key_down(KeyCode::Right) || is_key_down(KeyCode::D) { oyuncu_x += 360.0 * dt; }
            if (is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W))
                && oyuncu_y >= screen_height() - 61.0
            {
                oyuncu_vy = -520.0;
            }

            // Yerçekimi fiziği
            oyuncu_vy += 1100.0 * dt;
            oyuncu_y += oyuncu_vy * dt;
            if oyuncu_y > screen_height() - 60.0 {
                oyuncu_y = screen_height() - 60.0;
                oyuncu_vy = 0.0;
            }
            oyuncu_x = oyuncu_x.clamp(20.0, screen_width() - 20.0);

            // Yeni fiziksel kaya üretimi
            if sayac >= 0.65 {
                sayac = 0.0;
                kayalar.push(Kaya {
                    x: rand::gen_range(30.0, screen_width() - 30.0),
                    y: -20.0,
                    vx: rand::gen_range(-140.0, 140.0),
                    vy: rand::gen_range(120.0, 260.0),
                    r: rand::gen_range(14.0, 28.0),
                });
                skor += 10;
            }

            // Kaya hareketi ve duvardan sekme fiziği
            for k in &mut kayalar {
                k.vy += 180.0 * dt;
                k.x += k.vx * dt;
                k.y += k.vy * dt;
                if k.x - k.r < 0.0 || k.x + k.r > screen_width() {
                    k.vx = -k.vx;
                }
                let dx = k.x - oyuncu_x;
                let dy = k.y - oyuncu_y;
                if (dx * dx + dy * dy).sqrt() < k.r + 18.0 {
                    oyun_bitti = true;
                }
            }
            kayalar.retain(|k| k.y - k.r < screen_height() + 40.0);
        } else if is_key_pressed(KeyCode::R) {
            kayalar.clear();
            skor = 0;
            oyun_bitti = false;
            oyuncu_x = screen_width() / 2.0;
        }

        // Çizimler
        draw_line(0.0, screen_height() - 40.0, screen_width(), screen_height() - 40.0, 2.0, DARKGRAY);
        draw_circle(oyuncu_x, oyuncu_y, 18.0, SKYBLUE);
        for k in &kayalar {
            draw_circle(k.x, k.y, k.r, ORANGE);
        }

        draw_text(&format!("Skor: {}  |  FPS: {}", skor, get_fps()), 16.0, 28.0, 26.0, WHITE);
        draw_text("Kontrol: A/D veya Yon Tuslari, Space: Zipla", 16.0, 52.0, 18.0, LIGHTGRAY);

        if oyun_bitti {
            draw_text("OYUN BITTI! Yeniden baslamak icin 'R' tusuna basin", 80.0, screen_height() / 2.0, 28.0, RED);
        }

        next_frame().await;
    }
}

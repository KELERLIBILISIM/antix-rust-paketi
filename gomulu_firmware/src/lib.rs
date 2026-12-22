#![no_std]

/// İşletim sistemi olmayan (bare-metal) mikrodenetleyiciler için
/// güvenli bellek yazmacı (MMIO Register) soyutlaması.
pub struct GpioPin {
    yazmac_adresi: usize,
    pin_no: u8,
}

impl GpioPin {
    pub const fn yeni(yazmac_adresi: usize, pin_no: u8) -> Self {
        Self { yazmac_adresi, pin_no }
    }

    /// Donanım yazmacına güvenli bit maskesi uygular (simülasyon/test uyumlu)
    pub fn bit_maskesi(&self, mevcut_deger: u32, yuksek: bool) -> u32 {
        if yuksek {
            mevcut_deger | (1 << self.pin_no)
        } else {
            mevcut_deger & !(1 << self.pin_no)
        }
    }

    pub const fn adres(&self) -> usize {
        self.yazmac_adresi
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn led_pin_kontrol_testi() {
        let led = GpioPin::yeni(0x4002_0014, 13);
        let acik = led.bit_maskesi(0b0000_0000, true);
        assert_eq!(acik, 1 << 13);
        let kapali = led.bit_maskesi(acik, false);
        assert_eq!(kapali, 0);
    }
}

#[derive(Debug, Clone)]
pub struct Surec {
    pub pid: u32,
    pub ad: String,
    pub ram_mb: u64,
}

#[derive(Debug, Clone)]
pub struct SistemDurumu {
    pub ram_kul: u64,
    pub ram_top: u64,
    pub cekirdek: usize,
    pub cpu: f32,
    pub disk_kul_gb: u64,
    pub disk_top_gb: u64,
    pub sicaklik: f32,
    pub surecler: Vec<Surec>,
}

impl SistemDurumu {
    pub fn kodla(&self) -> String {
        let mut s = vec![format!(
            "{};{};{};{:.1};{};{};{:.1}",
            self.ram_kul, self.ram_top, self.cekirdek, self.cpu,
            self.disk_kul_gb, self.disk_top_gb, self.sicaklik
        )];
        for p in &self.surecler {
            let ad = p.ad.replace([';', '\n', '\r'], " ");
            s.push(format!("{};{};{}", p.pid, ad, p.ram_mb));
        }
        s.join("\n")
    }

    pub fn coz(veri: &str) -> Option<Self> {
        let mut satirlar = veri.trim().lines();
        let b: Vec<&str> = satirlar.next()?.split(';').collect();
        if b.len() != 7 { return None; }

        let mut surecler = Vec::new();
        for sat in satirlar {
            let p: Vec<&str> = sat.split(';').collect();
            if p.len() == 3 {
                if let (Ok(pid), Ok(ram_mb)) = (p[0].parse(), p[2].parse()) {
                    surecler.push(Surec { pid, ad: p[1].into(), ram_mb });
                }
            }
        }
        Some(Self {
            ram_kul: b[0].parse().ok()?,
            ram_top: b[1].parse().ok()?,
            cekirdek: b[2].parse().ok()?,
            cpu: b[3].parse().ok()?,
            disk_kul_gb: b[4].parse().ok()?,
            disk_top_gb: b[5].parse().ok()?,
            sicaklik: b[6].parse().ok()?,
            surecler,
        })
    }
}

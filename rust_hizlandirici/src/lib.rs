use pyo3::prelude::*;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

#[pyfunction]
fn hizli_asal_say(ust_sinir: usize) -> usize {
    if ust_sinir < 2 { return 0; }
    let mut asal = vec![true; ust_sinir + 1];
    asal[0] = false;
    asal[1] = false;
    let mut i = 2;
    while i * i <= ust_sinir {
        if asal[i] {
            let mut j = i * i;
            while j <= ust_sinir {
                asal[j] = false;
                j += i;
            }
        }
        i += 1;
    }
    asal.into_iter().filter(|&x| x).count()
}

#[pyfunction]
fn hizli_sifrele(veri: Vec<u8>, parola: &str) -> Vec<u8> {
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

#[pymodule]
fn rust_hizlandirici(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(hizli_asal_say, m)?)?;
    m.add_function(wrap_pyfunction!(hizli_sifrele, m)?)?;
    Ok(())
}

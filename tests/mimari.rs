//! Yasak bağımlılıklar (`docs/architecture.md`, "Forbidden dependencies") kaynak taramasıyla denetlenir.

use std::fs;
use std::path::Path;

fn kaynak(ad: &str) -> String {
    let yol = Path::new(env!("CARGO_MANIFEST_DIR")).join("src").join(ad);
    fs::read_to_string(&yol).unwrap_or_else(|e| panic!("{}: {e}", yol.display()))
}

/// Yorum satırları dışındaki kodda `yasak` geçiyor mu?
fn kodda_var(metin: &str, yasak: &str) -> bool {
    metin
        .lines()
        .map(str::trim_start)
        .filter(|s| !s.starts_with("//"))
        .any(|s| s.contains(yasak))
}

fn yasakla(dosya: &str, yasaklar: &[&str]) {
    let metin = kaynak(dosya);
    for y in yasaklar {
        assert!(
            !kodda_var(&metin, y),
            "src/{dosya} yasak bağımlılık kullanıyor: `{y}`"
        );
    }
}

#[test]
fn kural1_sayim_ic_modul_ve_io_kullanmaz() {
    yasakla(
        "sayim.rs",
        &[
            "std::fs",
            "std::io",
            "flate2",
            "krilla",
            "clap",
            "crate::girdi",
            "crate::rapor",
            "crate::karsilastirma",
            "crate::hata",
            "crate::Hata",
        ],
    );
}

/// `src/` altındaki `.rs` dosyaları, `src/`'ye göre yollarıyla, sıralı (spec 0005, plan A-4).
fn rs_dosyalari() -> Vec<String> {
    fn gez(kok: &Path, dizin: &Path, sonuc: &mut Vec<String>) {
        for e in fs::read_dir(dizin).unwrap() {
            let yol = e.unwrap().path();
            if yol.is_dir() {
                gez(kok, &yol, sonuc);
            } else if yol.extension().is_some_and(|u| u == "rs") {
                let goreli = yol.strip_prefix(kok).unwrap();
                sonuc.push(goreli.to_string_lossy().replace('\\', "/"));
            }
        }
    }
    let kok = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut sonuc = Vec::new();
    gez(&kok, &kok, &mut sonuc);
    sonuc.sort();
    sonuc
}

#[test]
fn kural2_rapor_girdiyi_cagirmaz() {
    // `rapor.rs` ve `rapor/` alt modülleri (spec 0005, plan A-4).
    let dosyalar: Vec<String> = rs_dosyalari()
        .into_iter()
        .filter(|d| d == "rapor.rs" || d.starts_with("rapor/"))
        .collect();
    assert!(dosyalar.contains(&"rapor.rs".to_string()));
    for d in &dosyalar {
        yasakla(d, &["crate::girdi", "std::fs", "clap"]);
    }
}

#[test]
fn kural3_girdi_rapor_ve_karsilastirmayi_bilmez() {
    yasakla(
        "girdi.rs",
        &["crate::rapor", "crate::karsilastirma", "krilla", "clap"],
    );
}

#[test]
fn kural4_clap_yalniz_main_rs_de() {
    // `src/` altındaki her dosya, `main.rs` hariç (spec 0005, plan A-4).
    let dosyalar = rs_dosyalari();
    for beklenen in [
        "lib.rs",
        "girdi.rs",
        "hata.rs",
        "karsilastirma.rs",
        "rapor.rs",
        "rapor/genel.rs",
        "sayim.rs",
    ] {
        assert!(
            dosyalar.iter().any(|d| d == beklenen),
            "{beklenen} taranmalı"
        );
    }
    for d in dosyalar.iter().filter(|d| *d != "main.rs") {
        yasakla(d, &["clap"]);
    }
}

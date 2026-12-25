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

#[test]
fn kural2_rapor_girdiyi_cagirmaz() {
    yasakla("rapor.rs", &["crate::girdi", "std::fs", "clap"]);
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
    for dosya in [
        "lib.rs",
        "girdi.rs",
        "hata.rs",
        "karsilastirma.rs",
        "rapor.rs",
        "sayim.rs",
    ] {
        yasakla(dosya, &["clap"]);
    }
}

//! Genel grafikler sayfası, uçtan uca (spec 0006, AC-1…AC-3, AC-5).

use std::path::{Path, PathBuf};

use assert_cmd::Command;
use tempfile::TempDir;

fn veri(ad: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/veri")
        .join(ad)
}

/// Aracı çalıştırır; her sayfanın metnini döner (`tests/kromozom.rs` ile aynı yol).
fn sayfalar(ek: &[&str]) -> Vec<String> {
    let girdiler = ["kromozom_hg18.fa", "kromozom_hg19.fa", "kromozom_hg38.fa"].map(veri);
    let k = TempDir::new().unwrap();
    let cikti = k.path().join("r.pdf");
    Command::cargo_bin("genom-ref")
        .unwrap()
        .args(
            girdiler
                .iter()
                .map(PathBuf::as_path)
                .collect::<Vec<&Path>>(),
        )
        .arg("-o")
        .arg(&cikti)
        .args(ek)
        .assert()
        .success();
    let belge = lopdf::Document::load(&cikti).unwrap();
    let n = belge.get_pages().len() as u32;
    (1..=n).map(|i| belge.extract_text(&[i]).unwrap()).collect()
}

fn alt_bilgi(n: usize) -> String {
    format!("genom-ref {} · Sayfa {n}/7 \n", env!("CARGO_PKG_VERSION"))
}

/// Değer etiketleri: işaretli ya da işaretsiz virgüllü sayılar (eksen etiketleri burada tam sayıdır).
fn etiketler(sayfa: &str) -> Vec<String> {
    let mut v = cizim_sirasi(sayfa);
    v.sort();
    v
}

/// Değer etiketleri, sayfa metnindeki (çizim) sırasıyla.
fn cizim_sirasi(sayfa: &str) -> Vec<String> {
    sayfa
        .split_whitespace()
        .filter(|t| {
            let g = t.trim_start_matches(['+', '\u{2212}']);
            g.contains(',') && g.chars().all(|c| c.is_ascii_digit() || c == ',')
        })
        .map(String::from)
        .collect()
}

fn sirali(m: &[&str]) -> Vec<String> {
    let mut v: Vec<String> = m.iter().map(|s| s.replace('-', "\u{2212}")).collect();
    v.sort();
    v
}

#[test]
fn ac1_yedi_sayfa_basliklar_alt_bilgi() {
    let s = sayfalar(&[]);
    assert_eq!(s.len(), 7);
    for (i, sayfa) in s.iter().enumerate() {
        assert!(sayfa.ends_with(&alt_bilgi(i + 1)), "sayfa {}", i + 1);
    }
    assert!(s[1].starts_with("Genel grafikler"), "{:?}", &s[1][..40]);
    for (sayfa, o) in s[2..].iter().zip(["A", "T", "G", "C", "GC"]) {
        assert!(sayfa.starts_with(&format!("Kromozomlara göre {o} oranı (%)")));
    }
    for m in [
        "Baz oranları (%)",
        "hg18'e göre değişim (yüzde puan)",
        "Değişim = sürümün oranı − hg18'in oranı (yüzde puan). Kesin değerler 1. sayfadadır.",
    ] {
        assert!(s[1].contains(m), "{m}");
    }
}

#[test]
fn ac2_onceki_sayfalar_degismedi() {
    // 0005'in kromozom sayfaları, kod değişmeden önce üretildi (tests/veri/README.md).
    let beklenen = std::fs::read_to_string(veri("kromozom_sayfalari_0005.txt")).unwrap();
    let s = sayfalar(&[]);
    let govdeler: Vec<&str> = s[2..]
        .iter()
        .enumerate()
        .map(|(i, p)| p.strip_suffix(&alt_bilgi(i + 3)).expect("alt bilgi"))
        .collect();
    assert_eq!(govdeler.join("\x0c"), beklenen);
}

#[test]
fn ac3_oran_etiketleri_ve_kapsam() {
    let s = sayfalar(&[]);
    let g = &s[1];
    assert!(g.contains("hg18 · hg19 · hg38 — ana kromozomlar (1–22, X, Y, M) sayıldı."));
    // tests/veri/README.md: hg18 A/T/G/C 4/2/4/4, hg19 4/4/2/2, hg38 6/4/2/2 (varsayılan kapsam).
    let oranlar = [
        "28,57", "14,29", "28,57", "28,57", "57,14", "33,33", "33,33", "16,67", "16,67", "33,33",
        "42,86", "28,57", "14,29", "14,29", "28,57",
    ];
    let degisim = [
        "+4,76", "+19,05", "-11,90", "-11,90", "-23,81", "+14,29", "+14,29", "-14,29", "-14,29",
        "-28,57",
    ];
    let mut hepsi: Vec<&str> = oranlar.to_vec();
    hepsi.extend(degisim);
    assert_eq!(etiketler(g), sirali(&hepsi));
    // Çizim sırasıyla (VERIFY L-1): grafik 1 grup grup (A, T, G, C, GC) ve sürüm sürüm, sonra grafik 2.
    let sirasiyla = [
        "28,57", "33,33", "42,86", "14,29", "33,33", "28,57", "28,57", "16,67", "14,29", "28,57",
        "16,67", "14,29", "57,14", "33,33", "28,57", "+4,76", "+14,29", "+19,05", "+14,29",
        "-11,90", "-14,29", "-11,90", "-14,29", "-23,81", "-28,57",
    ]
    .map(|m| m.replace('-', "\u{2212}"));
    assert_eq!(cizim_sirasi(g), sirasiyla);
    // --tum-diziler: kapsam satırı ve değerler kapsamdan (hg18 yan dizi chr1_random AAAA: A 8/18).
    let t = sayfalar(&["--tum-diziler"]);
    assert!(t[1].contains("hg18 · hg19 · hg38 — dosyadaki bütün diziler sayıldı."));
    assert!(etiketler(&t[1]).contains(&"44,44".to_string()));
    assert!(
        !etiketler(&t[1]).contains(&"57,14".to_string()),
        "hg18 GC artık 44,44"
    );
}

#[test]
fn ac5_degisim_etiketleri() {
    // Yuvarlama sınırı: hg19 T 33,333… − 14,285… = 19,047… → +19,05; yuvarlanmışların farkı 19,04 olurdu.
    let s = sayfalar(&[]);
    let e = etiketler(&s[1]);
    assert!(e.contains(&"+19,05".to_string()));
    assert!(!e.contains(&"+19,04".to_string()));
    // Pozitif + ile, negatif U+2212 ile.
    assert!(e.contains(&"\u{2212}23,81".to_string()));
    assert!(!s[1].contains("-23,81"), "ASCII eksi değil");
}

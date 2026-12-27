//! Kromozom sayfaları, uçtan uca (spec 0005, AC-1…AC-3, AC-8).

use std::path::{Path, PathBuf};

use assert_cmd::Command;
use tempfile::TempDir;

/// Spec 0004 sonundaki 1. sayfa metni: değişikliklerden önce bu daldaki kodla (`main` ile aynı) üretildi;
/// alt bilgi satırı hariç (plan round 1 L-3). Fixture'ın dosya adları kısa: Dosya sütunu değişmez.
const ILK_SAYFA_0004: &str = "Referans genom A/T/G/C karşılaştırması \nhg18 · hg19 · hg38 — ana kromozomlar (1–22, X, Y, M) sayıldı. \nOranların paydası A+T+G+C; N ve diğer belirsizlik kodları paydaya girmez, ayrı sayılır. \nSürüm \nDosya \nA % \nT % \nG % \nC % \nGC % \nhg18 \ntemel.fa \n21,4286 \n21,4286 \n28,5714 \n28,5714 \n57,1429 \nhg19 \nikinci.fa \n50,0000 \n12,5000 \n12,5000 \n25,0000 \n37,5000 \nhg38 \nucuncu.fa \n10,0000 \n10,0000 \n40,0000 \n40,0000 \n80,0000 \nSürüm \nDizi \nKesin baz (A+T+G+C) \nN\nDiğer \nHariç dizi \nHariç uzunluk \nhg18 \n2\n14 \n2\n2\n0\n0\nhg19 \n1\n8\n0\n0\n0\n0\nhg38 \n1\n10 \n0\n0\n0\n0\nUyarılar \nhg18: kromozom 1 uzunluğu 12 baz, hg18 için beklenen 247.249.719 baz; dosya kesik veya farklı \nbir derleme olabilir \nhg18: dosyada eksik ana kromozom (23): 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, \n19, 20, 21, 22, X, Y, M \nhg19: kromozom 1 uzunluğu 8 baz, hg19 için beklenen 249.250.621 baz; dosya kesik veya farklı \nbir derleme olabilir \nhg19: dosyada eksik ana kromozom (24): 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, \n18, 19, 20, 21, 22, X, Y, M \nhg38: dosyada kromozom 1 yok; sürüm, kromozom 1 uzunluğundan denetlenemedi \nhg38: dosyada eksik ana kromozom (24): 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, \n17, 18, 19, 20, 21, 22, Y, M \n";

fn veri(ad: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/veri")
        .join(ad)
}

/// Aracı çalıştırır; her sayfanın metnini döner.
fn sayfalar(girdiler: [&Path; 3], ek: &[&str]) -> Vec<String> {
    let k = TempDir::new().unwrap();
    let cikti = k.path().join("r.pdf");
    Command::cargo_bin("genom-ref")
        .unwrap()
        .args(girdiler)
        .arg("-o")
        .arg(&cikti)
        .args(ek)
        .assert()
        .success();
    let belge = lopdf::Document::load(&cikti).unwrap();
    let n = belge.get_pages().len() as u32;
    (1..=n).map(|i| belge.extract_text(&[i]).unwrap()).collect()
}

fn standart() -> [PathBuf; 3] {
    [veri("temel.fa"), veri("ikinci.fa"), veri("ucuncu.fa")]
}

fn yollar(p: &[PathBuf; 3]) -> [&Path; 3] {
    [p[0].as_path(), p[1].as_path(), p[2].as_path()]
}

#[test]
fn ac2_ilk_sayfa_degismedi() {
    let p = standart();
    let s = sayfalar(yollar(&p), &[]);
    let ilk = &s[0];
    let govde = ilk
        .strip_suffix(&format!(
            "genom-ref {} · Sayfa 1/{} \n",
            env!("CARGO_PKG_VERSION"),
            s.len()
        ))
        .unwrap_or_else(|| panic!("alt bilgi beklenen biçimde değil: {ilk:?}"));
    assert_eq!(govde, ILK_SAYFA_0004);
}

fn kromozom_fixture() -> [PathBuf; 3] {
    [
        veri("kromozom_hg18.fa"),
        veri("kromozom_hg19.fa"),
        veri("kromozom_hg38.fa"),
    ]
}

/// Sayfa metnini boşluklara göre parçalar.
fn parcalar(metin: &str) -> Vec<&str> {
    metin.split_whitespace().collect()
}

/// `satir` parçaları sayfada art arda geçiyor mu? (satır adı + dört hücre)
fn satir_var(metin: &str, satir: &[&str]) -> bool {
    parcalar(metin).windows(satir.len()).any(|w| w == satir)
}

const ORANLAR: [&str; 5] = ["A", "T", "G", "C", "GC"];

#[test]
fn ac2_alti_sayfa_basliklar_alt_bilgi() {
    let p = kromozom_fixture();
    let s = sayfalar(yollar(&p), &[]);
    assert_eq!(s.len(), 7);
    for (i, sayfa) in s.iter().enumerate() {
        let alt = format!(
            "genom-ref {} · Sayfa {}/7",
            env!("CARGO_PKG_VERSION"),
            i + 1
        );
        assert!(sayfa.contains(&alt), "sayfa {}: alt bilgi yok", i + 1);
        assert!(!sayfa.contains("walking skeleton"), "sayfa {}", i + 1);
    }
    for (sayfa, o) in s[2..].iter().zip(ORANLAR) {
        let baslik = format!("Kromozomlara göre {o} oranı (%)");
        assert!(
            sayfa.starts_with(&baslik),
            "{o}: {:?}",
            &sayfa[..60.min(sayfa.len())]
        );
    }
}

#[test]
fn ac3_hucreler_elle_hesaplanan() {
    // tests/veri/README.md'deki elle hesaplanmış değerler.
    let p = kromozom_fixture();
    let s = sayfalar(yollar(&p), &[]);
    let (a, gc) = (&s[2], &s[6]);
    for satir in [
        ["1", "40,00", "25,00", "50,00", "+10,00"],
        ["2", "0,00", "yok", "25,00", "+25,00"],
        ["Y", "yok", "yok", "yok", "yok"],
        ["M", "yok", "50,00", "yok", "yok"],
        ["3", "yok", "yok", "yok", "yok"],
    ] {
        assert!(satir_var(a, &satir), "A sayfasında satır yok: {satir:?}");
    }
    for satir in [
        ["1", "40,00", "50,00", "20,00", "\u{2212}20,00"],
        ["2", "100,00", "yok", "50,00", "\u{2212}50,00"],
        ["M", "yok", "0,00", "yok", "yok"],
    ] {
        assert!(satir_var(gc, &satir), "GC sayfasında satır yok: {satir:?}");
    }
    // 25 satır R-1 sırasıyla: satır adları art arda (her biri dört hücreyle).
    let p = parcalar(a);
    let mut konum = 0;
    for ad in [
        "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16",
        "17", "18", "19", "20", "21", "22", "X", "Y", "M",
    ] {
        let bul = p[konum..]
            .windows(5)
            .position(|w| w[0] == ad && w[1..].iter().all(|h| *h == "yok" || h.contains(',')))
            .unwrap_or_else(|| panic!("{ad} satırı sırada yok"));
        konum += bul + 5;
    }
}

#[test]
fn ac1_ad_bicimleri_ayni_hucreler() {
    // UCSC, Ensembl ve RefSeq adlı aynı içerik: kromozom sayfaları birebir aynı (I-1).
    let metinler: Vec<Vec<String>> = ["adlar_ucsc.fa", "adlar_ensembl.fa", "adlar_refseq.fa"]
        .iter()
        .map(|ad| {
            let f = veri(ad);
            sayfalar([f.as_path(), f.as_path(), f.as_path()], &[])[2..].to_vec()
        })
        .collect();
    assert_eq!(metinler[0], metinler[1]);
    assert_eq!(metinler[0], metinler[2]);
    // chr1 = ACGT (N oranlara girmez): A %25.
    assert!(satir_var(
        &metinler[0][0],
        &["1", "25,00", "25,00", "25,00", "0,00"]
    ));
}

#[test]
fn ac8_notlar() {
    let p = kromozom_fixture();
    let ana = sayfalar(yollar(&p), &[]);
    let tum = sayfalar(yollar(&p), &["--tum-diziler"]);
    let sira_notu = "Her satırda üstten alta hg18, hg19, hg38. Eksen sıfırdan başlamaz.";
    let tum_notu = "Kromozom olmayan diziler bu sayfada gösterilmez";
    for s in &ana[2..] {
        assert!(s.contains(sira_notu));
        assert!(!s.contains(tum_notu));
    }
    for s in &tum[2..] {
        assert!(s.contains(sira_notu));
        assert!(s.contains(tum_notu));
    }
    // Yan dizi kromozom satırlarına girmez: --tum-diziler'de de chr1 hücreleri aynı.
    assert!(satir_var(
        &tum[2],
        &["1", "40,00", "25,00", "50,00", "+10,00"]
    ));
    assert!(!ana[0].contains(tum_notu) && !tum[0].contains(tum_notu));
}

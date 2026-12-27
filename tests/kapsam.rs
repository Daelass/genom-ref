//! Uçtan uca kapsam, ad tanıma, sürüm ve tekrar testleri (spec 0003, AC-1…AC-9).
//!
//! Gerçek uzunlukta chr1 (247–249 M baz) gereken dosyalar çalışma anında üretilir: 1 MiB'lık `A`
//! bloğunun gzip parçası bir kez sıkıştırılıp art arda yazılır (çok parçalı gzip, ~250 KB; plan R2).
//! Legacy farkı (plan R6): eksik kromozomlar chr1 tutmasa da listelenir; sayımlar legacy ile aynıdır.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use assert_cmd::Command;
use flate2::Compression;
use tempfile::TempDir;

const KROMOZOMLAR: [&str; 25] = [
    "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16", "17",
    "18", "19", "20", "21", "22", "X", "Y", "M",
];
const HG18: u64 = 247_249_719;
const HG19: u64 = 249_250_621;
const HG38: u64 = 248_956_422;

fn veri(ad: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/veri")
        .join(ad)
}

fn gz(metin: &[u8]) -> Vec<u8> {
    let mut k = flate2::write::GzEncoder::new(Vec::new(), Compression::default());
    k.write_all(metin).unwrap();
    k.finish().unwrap()
}

/// chr1'i `chr1` baz (hepsi `A`) olan çok parçalı gzip; `tam` ise diğer 24 ana kromozom da vardır.
fn buyuk_gz(chr1: u64, tam: bool) -> Vec<u8> {
    const BLOK: usize = 1 << 20;
    let blok = gz(&vec![b'A'; BLOK]);
    let mut bayt = gz(b">chr1\n");
    for _ in 0..chr1 / BLOK as u64 {
        bayt.extend_from_slice(&blok);
    }
    let mut son = vec![b'A'; (chr1 % BLOK as u64) as usize];
    son.push(b'\n');
    if tam {
        for k in &KROMOZOMLAR[1..] {
            son.extend_from_slice(format!(">chr{k}\nACGT\n").as_bytes());
        }
    }
    bayt.extend(gz(&son));
    bayt
}

struct Calisma {
    kod: i32,
    stdout: String,
    stderr: String,
    pdf: Option<String>,
}

/// Aracı çalıştırır; PDF oluştuysa ilk sayfanın metnini döner (tek sayfa denetlenir).
fn calistir(girdiler: [&Path; 3], ek: &[&str]) -> Calisma {
    let klasor = TempDir::new().unwrap();
    let cikti = klasor.path().join("rapor.pdf");
    let sonuc = Command::cargo_bin("genom-ref")
        .unwrap()
        .args(girdiler)
        .arg("-o")
        .arg(&cikti)
        .args(ek)
        .output()
        .unwrap();
    let pdf = cikti.exists().then(|| {
        let belge = lopdf::Document::load(&cikti).unwrap();
        assert_eq!(
            belge.get_pages().len(),
            7,
            "özet + genel grafikler + beş kromozom sayfası (spec 0006, R-1)"
        );
        belge.extract_text(&[1]).unwrap()
    });
    if pdf.is_none() {
        assert_eq!(
            fs::read_dir(klasor.path()).unwrap().count(),
            0,
            "dosya kaldı"
        );
    }
    Calisma {
        kod: sonuc.status.code().unwrap(),
        stdout: String::from_utf8(sonuc.stdout).unwrap(),
        stderr: String::from_utf8(sonuc.stderr).unwrap(),
        pdf,
    }
}

fn yollar(p: &[PathBuf; 3]) -> [&Path; 3] {
    [p[0].as_path(), p[1].as_path(), p[2].as_path()]
}

/// Sayı tablosu (başlıktan sonrası).
fn sayi_tablosu(pdf: &str) -> &str {
    let i = pdf.find("Hariç uzunluk").expect("sayı tablosu başlığı");
    &pdf[i + "Hariç uzunluk".len()..]
}

/// Bir sürümün sayı satırı: sürüm, dizi, kesin, N, diğer, hariç dizi, hariç uzunluk.
fn sayi_satiri(pdf: &str, satir: [&str; 7]) {
    let tablo = sayi_tablosu(pdf);
    let sozcukler: Vec<&str> = tablo.split_whitespace().collect();
    let i = sozcukler
        .iter()
        .position(|s| *s == satir[0])
        .unwrap_or_else(|| panic!("{} satırı yok:\n{tablo}", satir[0]));
    assert_eq!(sozcukler[i..i + 7], satir, "sayı satırı:\n{tablo}");
}

fn uyari_satirlari(stderr: &str) -> Vec<&str> {
    stderr
        .lines()
        .filter(|s| s.starts_with("Uyarı: "))
        .collect()
}

fn ikinci_ucuncu() -> [PathBuf; 2] {
    [veri("ikinci.fa"), veri("ucuncu.fa")]
}

#[test]
fn ac1_varsayilan_kapsam() {
    let [b, c] = ikinci_ucuncu();
    let r = calistir([&veri("yan_diziler.fa"), &b, &c], &[]);
    assert_eq!(r.kod, 0, "{}", r.stderr);
    let pdf = r.pdf.unwrap();
    // chr1 (ACGTN) + chr2 (GGCC) sayılır; chr1_random (4), chrUn (6), chr6_apd_hap1 (4) hariç.
    sayi_satiri(&pdf, ["hg18", "2", "8", "1", "0", "3", "14"]);
    // R-9: kapsam (5 + 4) + hariç (14) = dosyadaki bütün diziler (23).
    let toplam: usize = fs::read_to_string(veri("yan_diziler.fa"))
        .unwrap()
        .lines()
        .filter(|s| !s.starts_with('>'))
        .map(str::len)
        .sum();
    assert_eq!(toplam, 5 + 4 + 14);
    assert!(
        pdf.contains("ana kromozomlar (1–22, X, Y, M) sayıldı"),
        "{pdf}"
    );
    assert!(r.stdout.starts_with(
        "hg18\tyan_diziler.fa\tA %12,5000\tT %12,5000\tG %37,5000\tC %37,5000\tGC %75,0000\n"
    ));
}

#[test]
fn ac2_tum_diziler() {
    let [b, c] = ikinci_ucuncu();
    let r = calistir([&veri("yan_diziler.fa"), &b, &c], &["--tum-diziler"]);
    assert_eq!(r.kod, 0, "{}", r.stderr);
    let pdf = r.pdf.unwrap();
    // A: 1+4 = 5, T: 1+6 = 7, G: 1+2 = 3, C: 1+2+2 = 5 → payda 20; N 2, diğer (R) 1.
    sayi_satiri(&pdf, ["hg18", "5", "20", "2", "1", "0", "0"]);
    assert!(pdf.contains("dosyadaki bütün diziler sayıldı"), "{pdf}");
    assert!(!pdf.contains("ana kromozomlar (1–22"), "{pdf}");
    assert!(r.stdout.starts_with(
        "hg18\tyan_diziler.fa\tA %25,0000\tT %35,0000\tG %15,0000\tC %25,0000\tGC %40,0000\n"
    ));
}

/// Dosya adından arındırılmış çıktı: konsol özeti (dosya sütunu atılır), PDF metni, uyarılar.
fn arindir(r: &Calisma, adlar: &[&str]) -> (Vec<String>, String, String) {
    let ozet = r
        .stdout
        .lines()
        .take(3)
        .map(|s| {
            let mut a: Vec<&str> = s.split('\t').collect();
            a.remove(1);
            a.join("\t")
        })
        .collect();
    let mut pdf = r.pdf.clone().unwrap();
    for ad in adlar {
        pdf = pdf.replace(ad, "");
    }
    (ozet, pdf, r.stderr.clone())
}

#[test]
fn ac3_ad_bicimleri_ayni_sayim() {
    let [b, c] = ikinci_ucuncu();
    let adlar = ["adlar_ucsc.fa", "adlar_ensembl.fa", "adlar_refseq.fa"];
    let sonuclar: Vec<_> = adlar
        .iter()
        .map(|ad| {
            let r = calistir([&veri(ad), &b, &c], &[]);
            assert_eq!(r.kod, 0, "{ad}: {}", r.stderr);
            sayi_satiri(
                r.pdf.as_ref().unwrap(),
                ["hg18", "5", "21", "2", "0", "1", "4"],
            );
            arindir(&r, &adlar)
        })
        .collect();
    assert_eq!(sonuclar[0], sonuclar[1], "UCSC = Ensembl");
    assert_eq!(sonuclar[0], sonuclar[2], "UCSC = RefSeq");
    // Eksik listesi aynı: 1, 2, X, Y, M tanındı.
    assert!(sonuclar[0].2.contains(
        "Uyarı: hg18: dosyada eksik ana kromozom (20): 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22\n"
    ));

    // NC_001807.4 = M.
    let r = calistir([&veri("adlar_m_eski.fa"), &b, &c], &[]);
    sayi_satiri(
        r.pdf.as_ref().unwrap(),
        ["hg18", "2", "8", "0", "0", "0", "0"],
    );
    // hg18 satırı M'yi eksik saymaz: NC_001807.4 M olarak tanındı.
    assert!(
        r.stderr.lines().any(|s| s
            == "Uyarı: hg18: dosyada eksik ana kromozom (23): 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, X, Y"),
        "M tanınmalı: {}",
        r.stderr
    );

    // Ana kromozom sayılmayan adlar: CHR1, chrx, chr1_random, NT_187361.1, NC_000025.1, NC_+1.
    let r = calistir([&veri("adlar_yabanci.fa"), &b, &c], &[]);
    sayi_satiri(
        r.pdf.as_ref().unwrap(),
        ["hg18", "1", "4", "0", "0", "6", "16"],
    );
}

fn hata_tek_satir(r: &Calisma, yol: &Path, icerik: &str) {
    assert_eq!(r.kod, 1, "stderr: {}", r.stderr);
    assert!(r.pdf.is_none(), "PDF oluştu");
    assert!(r.stdout.is_empty(), "stdout: {}", r.stdout);
    let beklenen = format!("Hata: {}: {icerik}\n", yol.display());
    assert_eq!(r.stderr, beklenen);
}

#[test]
fn ac4_tekrar_kromozom() {
    let [b, c] = ikinci_ucuncu();
    for (ad, mesaj) in [
        ("tekrar_ayni.fa", "kromozom 1 dosyada iki kez: chr1, chr1"),
        ("tekrar_chr1_1.fa", "kromozom 1 dosyada iki kez: chr1, 1"),
        ("tekrar_m_mt.fa", "kromozom M dosyada iki kez: chrM, MT"),
    ] {
        for ek in [&[][..], &["--tum-diziler"]] {
            let r = calistir([&veri(ad), &b, &c], ek);
            hata_tek_satir(&r, &veri(ad), mesaj);
        }
    }
    let r = calistir([&veri("tekrar_yan.fa"), &b, &c], &[]);
    assert_eq!(r.kod, 0, "yan dizinin tekrarı hata değil: {}", r.stderr);
    sayi_satiri(
        r.pdf.as_ref().unwrap(),
        ["hg18", "1", "4", "0", "0", "2", "4"],
    );
}

#[test]
fn ac5_ana_kromozom_yok() {
    let [b, c] = ikinci_ucuncu();
    let yol = veri("ana_yok.fa");
    let r = calistir([&yol, &b, &c], &[]);
    hata_tek_satir(
        &r,
        &yol,
        "dosyada ana kromozom (1-22, X, Y, M) yok; dizi adları farklıysa bütün dizileri saymak için --tum-diziler seçeneğini kullanın",
    );
    let r = calistir([&yol, &b, &c], &["--tum-diziler"]);
    assert_eq!(r.kod, 0, "{}", r.stderr);
    sayi_satiri(
        r.pdf.as_ref().unwrap(),
        ["hg18", "2", "10", "0", "0", "0", "0"],
    );
}

#[test]
fn ac6_sira_karisik() {
    let klasor = TempDir::new().unwrap();
    let hg38_dosyasi = klasor.path().join("aslinda_hg38.fa.gz");
    fs::write(&hg38_dosyasi, buyuk_gz(HG38, false)).unwrap();
    let r = calistir([&veri("temel.fa"), &hg38_dosyasi, &veri("ucuncu.fa")], &[]);
    hata_tek_satir(
        &r,
        &hg38_dosyasi,
        "hg19 yerine hg38 dosyası verilmiş (kromozom 1 uzunluğu hg38 ile aynı); sıra hg18 hg19 hg38 olmalı",
    );
    let r = calistir(
        [&veri("temel.fa"), &hg38_dosyasi, &veri("ucuncu.fa")],
        &["--tum-diziler"],
    );
    assert_eq!(r.kod, 1, "--tum-diziler ile de denetlenir");
}

#[test]
fn ac7_chr1_uyarisi() {
    let klasor = TempDir::new().unwrap();
    let dogru = klasor.path().join("hg38.fa.gz");
    fs::write(&dogru, buyuk_gz(HG38, false)).unwrap();
    // hg18: chr1 12 baz (uymuyor) · hg19: chr1 yok · hg38: chr1 doğru.
    let r = calistir([&veri("temel.fa"), &veri("ucuncu.fa"), &dogru], &[]);
    assert_eq!(r.kod, 0, "{}", r.stderr);
    let uyarilar = uyari_satirlari(&r.stderr);
    assert!(uyarilar.contains(
        &"Uyarı: hg18: kromozom 1 uzunluğu 12 baz, hg18 için beklenen 247.249.719 baz; dosya kesik veya farklı bir derleme olabilir"
    ), "{uyarilar:?}");
    assert!(uyarilar.contains(
        &"Uyarı: hg19: dosyada kromozom 1 yok; sürüm, kromozom 1 uzunluğundan denetlenemedi"
    ));
    assert!(
        !uyarilar
            .iter()
            .any(|u| u.starts_with("Uyarı: hg38: kromozom 1")),
        "doğru chr1 uyarı vermez: {uyarilar:?}"
    );
    let pdf = r.pdf.unwrap();
    assert!(pdf.contains("Uyarılar"), "{pdf}");
    assert!(pdf.contains("hg19: dosyada kromozom 1 yok"), "{pdf}");
    assert_eq!(
        r.stderr.lines().count(),
        uyarilar.len(),
        "yalnız uyarı satırları"
    );
}

#[test]
fn ac8_eksik_liste_ve_uyarisiz_calisma() {
    let [b, c] = ikinci_ucuncu();
    let r = calistir([&veri("temel.fa"), &b, &c], &[]);
    let uyarilar = uyari_satirlari(&r.stderr);
    assert_eq!(
        uyarilar,
        [
            "Uyarı: hg18: kromozom 1 uzunluğu 12 baz, hg18 için beklenen 247.249.719 baz; dosya kesik veya farklı bir derleme olabilir",
            "Uyarı: hg18: dosyada eksik ana kromozom (23): 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, X, Y, M",
            "Uyarı: hg19: kromozom 1 uzunluğu 8 baz, hg19 için beklenen 249.250.621 baz; dosya kesik veya farklı bir derleme olabilir",
            "Uyarı: hg19: dosyada eksik ana kromozom (24): 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, X, Y, M",
            "Uyarı: hg38: dosyada kromozom 1 yok; sürüm, kromozom 1 uzunluğundan denetlenemedi",
            "Uyarı: hg38: dosyada eksik ana kromozom (24): 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, Y, M",
        ]
    );

    // 25 ana kromozomun hepsi ve doğru chr1: hiç uyarı yok.
    let klasor = TempDir::new().unwrap();
    let tam: [PathBuf; 3] = [("hg18", HG18), ("hg19", HG19), ("hg38", HG38)].map(|(s, u)| {
        let yol = klasor.path().join(format!("{s}.fa.gz"));
        fs::write(&yol, buyuk_gz(u, true)).unwrap();
        yol
    });
    let r = calistir(yollar(&tam), &[]);
    assert_eq!(r.kod, 0);
    assert_eq!(r.stderr, "", "uyarı olmamalı");
    let pdf = r.pdf.unwrap();
    assert!(!pdf.contains("Uyarılar"), "{pdf}");
    sayi_satiri(&pdf, ["hg38", "25", "248.956.518", "0", "0", "0", "0"]);
}

#[test]
fn ac9_hatada_uyari_yok() {
    // hg18 ve hg38 uyarı üretecek dosyalar; hg19 tekrar hatası.
    let yol = veri("tekrar_chr1_1.fa");
    let r = calistir([&veri("temel.fa"), &yol, &veri("ucuncu.fa")], &[]);
    hata_tek_satir(&r, &yol, "kromozom 1 dosyada iki kez: chr1, 1");
}

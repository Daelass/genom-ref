//! Uçtan uca CLI testleri (spec 0001, AC-1, AC-2, AC-5…AC-8). Her test kendi geçici klasörünü kullanır.

use std::fs;
use std::path::{Path, PathBuf};

use assert_cmd::Command;
use tempfile::TempDir;

fn veri(ad: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/veri")
        .join(ad)
}

fn arac() -> Command {
    Command::cargo_bin("genom-ref").expect("genom-ref ikilisi")
}

/// Üç girdi dosyasıyla, `-o` ile çalıştırır.
fn calistir(girdiler: [&Path; 3], cikti: &Path) -> assert_cmd::assert::Assert {
    arac().args(girdiler).arg("-o").arg(cikti).assert()
}

fn standart() -> [PathBuf; 3] {
    [veri("temel.fa"), veri("ikinci.fa"), veri("ucuncu.fa")]
}

fn yollar(p: &[PathBuf; 3]) -> [&Path; 3] {
    [p[0].as_path(), p[1].as_path(), p[2].as_path()]
}

/// PDF'i açar: sayfa sayısı ve ilk sayfanın metni.
fn pdf_oku(yol: &Path) -> (usize, String) {
    let bayt = fs::read(yol).unwrap_or_else(|e| panic!("{}: {e}", yol.display()));
    assert!(bayt.starts_with(b"%PDF-"), "PDF başlığı yok");
    let belge = lopdf::Document::load_mem(&bayt).expect("PDF açılabilmeli");
    let sayfalar = belge.get_pages().len();
    let metin = belge.extract_text(&[1]).expect("ilk sayfanın metni");
    (sayfalar, metin)
}

fn sira(metin: &str, parcalar: &[&str]) {
    let mut onceki = 0;
    for p in parcalar {
        let i = metin[onceki..]
            .find(p)
            .unwrap_or_else(|| panic!("`{p}` sırasıyla bulunamadı. Metin:\n{metin}"));
        onceki += i + p.len();
    }
}

/// Oran tablosunun başlığından sonrası: alt başlıktaki sabit "hg18 · hg19 · hg38" eşleşmesin (review L-1).
fn tablo(metin: &str) -> &str {
    let i = metin
        .find("GC %")
        .unwrap_or_else(|| panic!("tablo başlığı yok:\n{metin}"));
    &metin[i..]
}

fn klasor_bos(klasor: &Path) -> Vec<String> {
    fs::read_dir(klasor)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect()
}

#[test]
fn ac1_uc_dosya_tek_sayfa_pdf() {
    let gecici = TempDir::new().unwrap();
    let cikti = gecici.path().join("rapor.pdf");
    let girdiler = standart();
    calistir(yollar(&girdiler), &cikti).success().code(0);
    let (sayfalar, metin) = pdf_oku(&cikti);
    assert_eq!(
        sayfalar, 7,
        "özet + genel grafikler + beş kromozom sayfası (spec 0006, R-1)"
    );
    sira(
        tablo(&metin),
        &["hg18", "temel.fa", "hg19", "ikinci.fa", "hg38", "ucuncu.fa"],
    );
}

#[test]
fn ac2_yuzdeler_rapor_ve_ozet() {
    let gecici = TempDir::new().unwrap();
    let cikti = gecici.path().join("rapor.pdf");
    let girdiler = standart();
    // temel.fa: A=3 T=3 G=4 C=4 (payda 14), N=2 ve R,Y paydaya girmez.
    let sonuc = calistir(yollar(&girdiler), &cikti).success();
    let ozet = String::from_utf8(sonuc.get_output().stdout.clone()).unwrap();
    let satirlar: Vec<_> = ozet.lines().collect();
    assert_eq!(
        satirlar[..3],
        [
            "hg18\ttemel.fa\tA %21,4286\tT %21,4286\tG %28,5714\tC %28,5714\tGC %57,1429",
            "hg19\tikinci.fa\tA %50,0000\tT %12,5000\tG %12,5000\tC %25,0000\tGC %37,5000",
            "hg38\tucuncu.fa\tA %10,0000\tT %10,0000\tG %40,0000\tC %40,0000\tGC %80,0000",
        ]
    );
    assert_eq!(satirlar[3], format!("Rapor yazıldı: {}", cikti.display()));
    let (_, metin) = pdf_oku(&cikti);
    let metin = tablo(&metin).to_string();
    sira(
        &metin,
        &[
            "hg18", "21,4286", "21,4286", "28,5714", "28,5714", "57,1429",
        ],
    );
    sira(
        &metin,
        &[
            "hg19", "50,0000", "12,5000", "12,5000", "25,0000", "37,5000",
        ],
    );
    sira(
        &metin,
        &[
            "hg38", "10,0000", "10,0000", "40,0000", "40,0000", "80,0000",
        ],
    );
}

#[test]
fn ac5_binlik_raporda() {
    let gecici = TempDir::new().unwrap();
    let cikti = gecici.path().join("rapor.pdf");
    let girdiler = [veri("binlik.fa"), veri("ikinci.fa"), veri("ucuncu.fa")];
    calistir(yollar(&girdiler), &cikti).success();
    let (_, metin) = pdf_oku(&cikti);
    assert!(metin.contains("1.234"), "binlik nokta yok:\n{metin}");
}

#[test]
fn ac6_varsayilan_cikti_adi() {
    let gecici = TempDir::new().unwrap();
    let [a, b, c] = standart();
    arac()
        .current_dir(gecici.path())
        .args([&a, &b, &c])
        .assert()
        .success();
    assert_eq!(klasor_bos(gecici.path()), ["atgc_raporu.pdf"]);
    assert_eq!(pdf_oku(&gecici.path().join("atgc_raporu.pdf")).0, 7);
}

/// Hata vakası: çıkış kodu 1, Türkçe `Hata:` ve dosya adı, çıktı klasöründe hiçbir dosya yok.
fn hata_bekle(girdiler: [&Path; 3], cikti: &Path, dosya_adi: &str) {
    let klasor = cikti.parent().unwrap();
    let onceki = if klasor.exists() {
        klasor_bos(klasor)
    } else {
        vec![]
    };
    let sonuc = calistir(girdiler, cikti).failure().code(1);
    let hata = String::from_utf8(sonuc.get_output().stderr.clone()).unwrap();
    assert!(hata.starts_with("Hata: "), "stderr: {hata}");
    assert!(
        hata.contains(dosya_adi),
        "`{dosya_adi}` mesajda yok: {hata}"
    );
    if klasor.exists() {
        assert_eq!(klasor_bos(klasor), onceki, "çıktı klasöründe dosya kaldı");
    }
    assert!(!cikti.exists());
}

#[test]
fn ac7_hata_durumlari() {
    let [_, b, c] = standart();
    let gecici = TempDir::new().unwrap();
    let cikti = gecici.path().join("rapor.pdf");
    let ilk = |ad: &Path| [ad.to_path_buf(), b.clone(), c.clone()];

    let yok = gecici.path().join("yok.fa");
    hata_bekle(yollar(&ilk(&yok)), &cikti, "yok.fa");

    for ad in [
        "basliksiz.fa",
        "on_metin.fa",
        "izinsiz_u.fa",
        "izinsiz_tire.fa",
        "izinsiz_yildiz.fa",
        "izinsiz_rakam.fa",
        "izinsiz_buyuktur.fa",
        "yalniz_n.fa",
    ] {
        hata_bekle(yollar(&ilk(&veri(ad))), &cikti, ad);
    }

    // 64 KB'ı aşan başlık (65537 bayt): örnek dosya çalışırken üretilir.
    let girdi_klasoru = TempDir::new().unwrap();
    let uzun = girdi_klasoru.path().join("uzun_baslik.fa");
    let mut icerik = vec![b'>'];
    icerik.extend(std::iter::repeat_n(b'x', 64 * 1024 + 1));
    icerik.extend_from_slice(b"\nACGT\n");
    fs::write(&uzun, icerik).unwrap();
    hata_bekle(yollar(&ilk(&uzun)), &cikti, "uzun_baslik.fa");

    // Çıktı klasörü yok.
    let olmayan = gecici.path().join("olmayan_klasor").join("rapor.pdf");
    hata_bekle(yollar(&standart()), &olmayan, "rapor.pdf");
    assert!(!gecici.path().join("olmayan_klasor").exists());
}

#[cfg(unix)]
#[test]
fn ac7_cikti_klasoru_yazilamiyor() {
    use std::os::unix::fs::PermissionsExt;
    let gecici = TempDir::new().unwrap();
    let klasor = gecici.path().join("salt_okunur");
    fs::create_dir(&klasor).unwrap();
    fs::set_permissions(&klasor, fs::Permissions::from_mode(0o555)).unwrap();
    // root izinleri yok sayar; bu vaka orada anlamsızdır (plan A-6).
    let root = fs::write(klasor.join(".deneme"), b"").is_ok();
    if !root {
        hata_bekle(yollar(&standart()), &klasor.join("rapor.pdf"), "rapor.pdf");
    }
    fs::set_permissions(&klasor, fs::Permissions::from_mode(0o755)).unwrap();
}

#[test]
fn ac7_arguman_sayisi_kod_2() {
    let gecici = TempDir::new().unwrap();
    let [a, b, c] = standart();
    for argumanlar in [vec![&a, &b], vec![&a, &b, &c, &a], vec![]] {
        let sonuc = arac()
            .current_dir(gecici.path())
            .args(argumanlar)
            .assert()
            .failure()
            .code(2);
        let hata = String::from_utf8(sonuc.get_output().stderr.clone()).unwrap();
        assert!(hata.starts_with("Hata: "), "stderr: {hata}");
        assert!(hata.contains("Kullanım: genom-ref"), "stderr: {hata}");
    }
    assert!(klasor_bos(gecici.path()).is_empty(), "PDF oluşmamalı");
}

#[test]
fn ac8_ayni_girdi_ayni_bayt() {
    let gecici = TempDir::new().unwrap();
    let (ilk, ikinci) = (gecici.path().join("bir.pdf"), gecici.path().join("iki.pdf"));
    let girdiler = standart();
    calistir(yollar(&girdiler), &ilk).success();
    calistir(yollar(&girdiler), &ikinci).success();
    assert_eq!(fs::read(&ilk).unwrap(), fs::read(&ikinci).unwrap());
}

/// `rename` aşamasında hata (hedef var olan bir klasör): geçici dosya kalmaz, yarım PDF yok
/// (VERIFY round 1, L-1; plan A-2).
#[test]
fn ac7_tasima_hatasinda_gecici_dosya_kalmaz() {
    let gecici = TempDir::new().unwrap();
    let hedef = gecici.path().join("hedef_klasor");
    fs::create_dir(&hedef).unwrap();
    let sonuc = calistir(yollar(&standart()), &hedef).failure().code(1);
    let hata = String::from_utf8(sonuc.get_output().stderr.clone()).unwrap();
    assert!(hata.starts_with("Hata: "), "stderr: {hata}");
    assert!(hata.contains("hedef_klasor"), "stderr: {hata}");
    assert_eq!(
        klasor_bos(gecici.path()),
        ["hedef_klasor"],
        "geçici dosya kaldı"
    );
    assert!(klasor_bos(&hedef).is_empty());
}

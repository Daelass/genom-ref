//! Terminale giden dış metnin temizlenmesi, uçtan uca (spec 0004, AC-1…AC-3, AC-5).
//!
//! Denetim karakterli dosya adları ve başlıklar çalışma anında geçici klasörde üretilir; repoya ham ESC'li
//! dosya girmez (plan 0004, Files).

use std::fs;
use std::path::{Path, PathBuf};

use assert_cmd::Command;
use tempfile::TempDir;

const ESC: char = '\u{1b}';
const RLO: char = '\u{202e}';

fn veri(ad: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/veri")
        .join(ad)
}

struct Cikis {
    kod: i32,
    stdout: String,
    stderr: String,
}

fn calistir(hg18: &Path, cikti: &Path, ek: &[&str]) -> Cikis {
    let c = Command::cargo_bin("genom-ref")
        .unwrap()
        .arg(hg18)
        .arg(veri("ikinci.fa"))
        .arg(veri("ucuncu.fa"))
        .arg("-o")
        .arg(cikti)
        .args(ek)
        .output()
        .unwrap();
    Cikis {
        kod: c.status.code().unwrap(),
        stdout: String::from_utf8(c.stdout).unwrap(),
        stderr: String::from_utf8(c.stderr).unwrap(),
    }
}

/// Hiçbir akışta ham denetim veya yön karakteri yok (satır sonu ve özetin kendi sekme ayırıcısı hariç).
fn ham_yok(c: &Cikis) {
    for (ad, akis) in [("stdout", &c.stdout), ("stderr", &c.stderr)] {
        let ham: Vec<char> = akis
            .chars()
            .filter(|&k| {
                (k.is_control() && !matches!(k, '\n' | '\t'))
                    || matches!(k, '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}')
            })
            .collect();
        assert!(ham.is_empty(), "{ad} ham karakter içeriyor: {ham:?}");
    }
}

/// Hata yolunda: tek satır, `Hata:` ile başlar; stdout boş.
fn tek_hata(c: &Cikis) -> &str {
    assert_eq!(c.kod, 1, "stderr: {:?}", c.stderr);
    assert_eq!(c.stdout, "");
    let satirlar: Vec<&str> = c.stderr.lines().collect();
    assert_eq!(satirlar.len(), 1, "tek satır: {:?}", c.stderr);
    assert!(satirlar[0].starts_with("Hata: "), "{:?}", satirlar[0]);
    satirlar[0]
}

#[test]
fn ac1_dosya_adi_temizlenir() {
    let k = TempDir::new().unwrap();
    let girdi = k.path().join(format!("a{ESC}[31mb{RLO}c.fa"));
    fs::write(&girdi, "FASTA değil\n").unwrap();
    let c = calistir(&girdi, &k.path().join("r.pdf"), &[]);
    ham_yok(&c);
    let satir = tek_hata(&c);
    assert!(satir.contains("a?[31mb?c.fa"), "{satir:?}");
}

#[test]
fn ac2_dizi_adi_temizlenir() {
    let k = TempDir::new().unwrap();
    // İzinsiz karakter hatası: dizi adında ESC.
    let izinsiz = k.path().join("izinsiz.fa");
    fs::write(&izinsiz, format!(">chr{ESC}[2J1 x\nACGU\n")).unwrap();
    for kapsam in [&[][..], &["--tum-diziler"][..]] {
        let c = calistir(&izinsiz, &k.path().join("r.pdf"), kapsam);
        ham_yok(&c);
        let satir = tek_hata(&c);
        assert!(satir.contains("'chr?[2J1' dizisinde"), "{satir:?}");
    }
    // Tekrar kromozom hatası: RefSeq sürüm eki serbest, ESC taşıyabilir (plan R2).
    let tekrar = k.path().join("tekrar.fa");
    fs::write(
        &tekrar,
        format!(">chr1\nACGT\n>NC_000001.{ESC}]0;x{RLO}\nACGT\n"),
    )
    .unwrap();
    for kapsam in [&[][..], &["--tum-diziler"][..]] {
        let c = calistir(&tekrar, &k.path().join("r.pdf"), kapsam);
        ham_yok(&c);
        let satir = tek_hata(&c);
        assert!(
            satir.contains("kromozom 1 dosyada iki kez: chr1, NC_000001.?]0;x?"),
            "{satir:?}"
        );
    }
}

#[test]
fn ac3_rapor_yolu_temizlenir_dosya_ham_adla() {
    let k = TempDir::new().unwrap();
    let cikti = k.path().join(format!("r{ESC}[1mp{RLO}.pdf"));
    let c = calistir(&veri("temel.fa"), &cikti, &[]);
    assert_eq!(c.kod, 0, "stderr: {:?}", c.stderr);
    ham_yok(&c);
    let gosterilen = format!("{}/r?[1mp?.pdf", k.path().display());
    assert!(
        c.stdout
            .lines()
            .any(|s| s == format!("Rapor yazıldı: {gosterilen}")),
        "{:?}",
        c.stdout
    );
    // Rapor istenen ham adla yazıldı; temizlenmiş adla bir dosya yok (R-4).
    assert!(fs::read(&cikti).unwrap().starts_with(b"%PDF-"));
    let adlar: Vec<_> = fs::read_dir(k.path())
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    assert_eq!(adlar, [cikti.file_name().unwrap()]);
}

#[test]
fn ac5_normal_metin_birebir() {
    let k = TempDir::new().unwrap();
    let klasor = k.path().join("çğ ış>klasör");
    fs::create_dir(&klasor).unwrap();
    // Hata yolunda: Türkçe, boşluk ve `>` içeren yol ve dizi adı aynen görünür.
    let girdi = klasor.join("Türkçe ad.fa");
    fs::write(&girdi, ">şçğ_İı>ö x\nACGU\n").unwrap();
    let c = calistir(&girdi, &klasor.join("r.pdf"), &[]);
    let satir = tek_hata(&c);
    assert_eq!(
        satir,
        format!(
            "Hata: {}: 'şçğ_İı>ö' dizisinde beklenmeyen karakter: 'U'",
            girdi.display()
        )
    );
    // Başarı yolunda: rapor yolu aynen görünür.
    let cikti = klasor.join("Rapor ğü.pdf");
    let c = calistir(&veri("temel.fa"), &cikti, &[]);
    assert_eq!(c.kod, 0, "stderr: {:?}", c.stderr);
    assert!(
        c.stdout
            .lines()
            .any(|s| s == format!("Rapor yazıldı: {}", cikti.display())),
        "{:?}",
        c.stdout
    );
    assert!(cikti.exists());
}

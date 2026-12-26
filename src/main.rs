//! Komut satırı katmanı (`cli`): argümanlar, iş parçacıkları, atomik yazma, çıkış kodları.
#![forbid(unsafe_code)]

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::thread;

use clap::Parser;
use clap::error::ErrorKind;
use genom_ref::Hata;
use genom_ref::girdi;
use genom_ref::karsilastirma::{Genom, Karsilastirma, SURUMLER};
use genom_ref::rapor;

/// hg18, hg19 ve hg38 referans genomlarının A/T/G/C oranlarını karşılaştırıp PDF rapor üretir.
///
/// Girdiler düz veya gzip (`.fa.gz`, çok parçalı dahil) FASTA dosyalarıdır ve bu sırayla verilir.
#[derive(Parser)]
#[command(name = "genom-ref", version)]
struct Secenekler {
    /// hg18 FASTA dosyası
    hg18: PathBuf,
    /// hg19 FASTA dosyası
    hg19: PathBuf,
    /// hg38 FASTA dosyası
    hg38: PathBuf,
    /// Oluşturulacak PDF dosyası
    #[arg(short = 'o', long = "cikti", default_value = "atgc_raporu.pdf")]
    cikti: PathBuf,
}

const KULLANIM: &str = "Kullanım: genom-ref <HG18.fa> <HG19.fa> <HG38.fa> [-o <rapor.pdf>]";

fn main() -> ExitCode {
    let s = match Secenekler::try_parse() {
        Ok(s) => s,
        Err(e) if matches!(e.kind(), ErrorKind::DisplayHelp | ErrorKind::DisplayVersion) => {
            let _ = e.print();
            return ExitCode::SUCCESS;
        }
        Err(e) => {
            eprintln!(
                "Hata: {}. Sırasıyla üç FASTA dosyası (hg18, hg19, hg38) beklenir.",
                arguman_hatasi(e.kind())
            );
            eprintln!("{KULLANIM}");
            return ExitCode::from(2);
        }
    };
    match calistir(&s) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("Hata: {e}");
            ExitCode::FAILURE
        }
    }
}

/// clap'ın hata türünü Türkçe anlatır (spec 0001, R-7; plan A-5).
fn arguman_hatasi(tur: ErrorKind) -> &'static str {
    match tur {
        ErrorKind::MissingRequiredArgument => "eksik argüman",
        ErrorKind::UnknownArgument | ErrorKind::TooManyValues | ErrorKind::ArgumentConflict => {
            "fazla veya bilinmeyen argüman"
        }
        ErrorKind::InvalidValue | ErrorKind::InvalidUtf8 => "geçersiz argüman değeri",
        _ => "argümanlar geçersiz",
    }
}

fn calistir(s: &Secenekler) -> Result<(), Hata> {
    let yollar = [&s.hg18, &s.hg19, &s.hg38];
    // Her genom kendi iş parçacığında okunur.
    let sonuclar: Vec<Result<Genom, Hata>> = thread::scope(|kapsam| {
        let isler: Vec<_> = SURUMLER
            .iter()
            .zip(yollar)
            .map(|(&surum, yol)| (surum, kapsam.spawn(move || genom_oku(surum, yol))))
            .collect();
        isler
            .into_iter()
            .map(|(surum, is)| {
                is.join().unwrap_or_else(|_| {
                    Err(Hata::IsParcacigi {
                        surum: surum.into(),
                    })
                })
            })
            .collect()
    });
    let mut genomlar = Vec::with_capacity(3);
    for r in sonuclar {
        genomlar.push(r?);
    }
    let genomlar: [Genom; 3] = genomlar
        .try_into()
        .map_err(|_| Hata::Pdf("üç genom bekleniyordu".into()))?;
    let k = Karsilastirma { genomlar };

    let pdf = rapor::pdf(&k)?;
    yaz_atomik(&s.cikti, &pdf)?;

    // Rapor hazır; özetin yazılamaması (ör. kapanmış boru hattı) hata sayılmaz.
    let mut cikti = std::io::stdout().lock();
    for g in &k.genomlar {
        let _ = writeln!(cikti, "{}", rapor::ozet(g));
    }
    let _ = writeln!(cikti, "Rapor yazıldı: {}", s.cikti.display());
    Ok(())
}

fn genom_oku(surum: &'static str, yol: &Path) -> Result<Genom, Hata> {
    let diziler = girdi::dosya_oku(yol)?;
    let dosya = yol
        .file_name()
        .map(|a| a.to_string_lossy().into_owned())
        .unwrap_or_else(|| yol.display().to_string());
    Genom::olustur(surum, dosya, &diziler).map_err(|e| match e {
        // Mesajda kullanıcının verdiği yol görünsün.
        Hata::KesinBazYok { .. } => Hata::KesinBazYok {
            dosya: yol.display().to_string(),
        },
        diger => diger,
    })
}

/// Çıktıyı aynı klasörde geçici bir dosyaya yazıp yerine taşır: yarım PDF kalmaz (plan A-2).
fn yaz_atomik(hedef: &Path, icerik: &[u8]) -> Result<(), Hata> {
    let hata = |kaynak: std::io::Error| Hata::Yazma {
        yol: hedef.display().to_string(),
        kaynak,
    };
    let ad = hedef.file_name().ok_or_else(|| {
        hata(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "dosya adı yok",
        ))
    })?;
    let klasor = match hedef.parent() {
        Some(p) if !p.as_os_str().is_empty() => p.to_path_buf(),
        _ => PathBuf::from("."),
    };
    let gecici = klasor.join(format!(
        ".{}.{}.tmp",
        ad.to_string_lossy(),
        std::process::id()
    ));
    // Açılamazsa (ör. aynı adlı bir dosya zaten var) dosya bizim değildir: silinmez (review L-2).
    let mut f = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&gecici)
        .map_err(hata)?;
    let sonuc = f
        .write_all(icerik)
        .and_then(|()| f.sync_all())
        .and_then(|()| {
            drop(f);
            fs::rename(&gecici, hedef)
        });
    if let Err(e) = sonuc {
        let _ = fs::remove_file(&gecici);
        return Err(hata(e));
    }
    Ok(())
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn baskasinin_gecici_dosyasi_silinmez() {
        let klasor = tempfile::TempDir::new().unwrap();
        let hedef = klasor.path().join("rapor.pdf");
        let gecici = klasor
            .path()
            .join(format!(".rapor.pdf.{}.tmp", std::process::id()));
        fs::write(&gecici, b"onceki").unwrap();
        assert!(matches!(
            yaz_atomik(&hedef, b"%PDF-"),
            Err(Hata::Yazma { .. })
        ));
        assert_eq!(fs::read(&gecici).unwrap(), b"onceki");
        assert!(!hedef.exists());
    }

    #[test]
    fn basarida_yalniz_hedef_kalir() {
        let klasor = tempfile::TempDir::new().unwrap();
        let hedef = klasor.path().join("rapor.pdf");
        yaz_atomik(&hedef, b"%PDF-").unwrap();
        let adlar: Vec<_> = fs::read_dir(klasor.path())
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect();
        assert_eq!(adlar, ["rapor.pdf"]);
    }
}

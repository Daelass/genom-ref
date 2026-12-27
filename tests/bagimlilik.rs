//! Bağımlılık denetimi `araclar/bagimlilik-denetle` ve `deny.toml` (spec 0009, 0010).
//!
//! Ağsızdır: gerçek cargo-deny yerine PATH'e sahte bir `cargo-deny` konur. PATH her komutta açıkça kurulur, yerelde
//! kurulu gerçek araç bulunmaz (plan A-3). Lisans, RustSec ve kaynak kurallarının (CB-1…CB-4) kanıtı ağ ister:
//! VERIFY'da bilinçli kırma ve CI `deny` işi (plan R4).

use std::collections::BTreeSet;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use tempfile::TempDir;

const SURUM: &str = "0.22.3";
const TABAN_PATH: &str = "/usr/bin:/bin";

fn kok() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn oku(yol: &str) -> String {
    fs::read_to_string(kok().join(yol)).unwrap_or_else(|e| panic!("{yol}: {e}"))
}

/// Sürümünü `surum` diye bildiren, `check` çağrısında argümanlarını `args` dosyasına yazan sahte cargo-deny.
fn sahte_arac(surum: &str) -> TempDir {
    let d = TempDir::new().unwrap();
    let args = d.path().join("args");
    let betik = format!(
        "#!/bin/sh\nif [ \"$1\" = --version ]; then echo 'cargo-deny {surum}'; exit 0; fi\n\
         printf '%s\\n' \"$@\" > '{}'\nexit 0\n",
        args.display()
    );
    let yol = d.path().join("cargo-deny");
    fs::write(&yol, betik).unwrap();
    fs::set_permissions(&yol, fs::Permissions::from_mode(0o755)).unwrap();
    d
}

fn denetle(path: &str) -> Output {
    Command::new(kok().join("araclar/bagimlilik-denetle"))
        .env_clear()
        .env("PATH", path)
        .output()
        .expect("bagimlilik-denetle")
}

fn yazilan_args(d: &Path) -> Option<Vec<String>> {
    fs::read_to_string(d.join("args"))
        .ok()
        .map(|s| s.lines().map(str::to_owned).collect())
}

#[test]
fn cb5_sabit_surum_ve_bayraklar() {
    let d = sahte_arac(SURUM);
    let c = denetle(&format!("{}:{TABAN_PATH}", d.path().display()));
    assert_eq!(c.status.code(), Some(0), "{c:?}");
    assert_eq!(
        yazilan_args(d.path()).expect("check çağrılmadı"),
        ["--locked", "check", "-W", "unmaintained", "-W", "notice"]
    );
}

/// Spec 0010 CB-1: `unsound` uyarıya çevrilmez ve deny.toml'da kapsamdadır; ikisi birlikte onu kırmızı yapar.
#[test]
fn cb1_unsound_uyariya_cevrilmez() {
    let d = sahte_arac(SURUM);
    let c = denetle(&format!("{}:{TABAN_PATH}", d.path().display()));
    assert_eq!(c.status.code(), Some(0), "{c:?}");
    let args = yazilan_args(d.path()).expect("check çağrılmadı");
    assert!(!args.iter().any(|a| a.contains("unsound")), "{args:?}");

    let toml = oku("deny.toml");
    let bas = toml.find("\n[advisories]").expect("[advisories]");
    let bolum = &toml[bas + 1..];
    let bolum = &bolum[..bolum[1..].find("\n[").map_or(bolum.len(), |i| i + 1)];
    assert!(
        bolum.lines().any(|l| l.trim() == r#"unsound = "all""#),
        "{bolum}"
    );
}

/// Spec 0010 CB-2: belge `unsound`'u kırmızı listesinde sayar; uyarı cümlesinde geçmez (A-1).
#[test]
fn cb2_belge_unsound_kirmizi() {
    let belge = oku("docs/security.md");
    let bas = belge.find("## Dependencies").expect("Dependencies");
    let bolum = &belge[bas..];
    let bolum = &bolum[..bolum[3..].find("\n## ").map_or(bolum.len(), |i| i + 3)];
    let duz = bolum.split_whitespace().collect::<Vec<_>>().join(" ");

    let kirmizi = duz
        .split(". ")
        .flat_map(|c| c.split("; "))
        .find(|c| c.contains("kırmızıdır"))
        .expect("kırmızı cümlesi");
    assert!(kirmizi.contains("unsound"), "{kirmizi}");
    let uyari = duz
        .split(". ")
        .flat_map(|c| c.split("; "))
        .find(|c| c.contains("uyarıdır") && c.contains("notice"))
        .expect("uyarı cümlesi");
    assert!(!uyari.contains("unsound"), "{uyari}");
    assert!(
        !duz.contains("notice ve unsound kayıtları uyarıdır"),
        "{duz}"
    );
}

#[test]
fn cb5_yanlis_surum_reddedilir() {
    let d = sahte_arac("0.21.0");
    let c = denetle(&format!("{}:{TABAN_PATH}", d.path().display()));
    assert_eq!(c.status.code(), Some(2), "{c:?}");
    assert!(
        yazilan_args(d.path()).is_none(),
        "yanlış sürümle check çağrıldı"
    );
    let hata = String::from_utf8(c.stderr).unwrap();
    assert!(hata.contains(SURUM) && hata.contains("0.21.0"), "{hata}");
}

#[test]
fn cb5_arac_yoksa_hata() {
    let c = denetle(TABAN_PATH);
    assert_eq!(c.status.code(), Some(2), "{c:?}");
    assert!(c.stdout.is_empty());
    let hata = String::from_utf8(c.stderr).unwrap();
    assert!(
        hata.contains(&format!("cargo install --locked cargo-deny@{SURUM}")),
        "{hata}"
    );
}

#[test]
fn cb5_belge_ve_ci_ayni_komut() {
    for yol in ["docs/security.md", ".github/workflows/check.yml"] {
        let s = oku(yol);
        assert!(s.contains("araclar/bagimlilik-denetle"), "{yol}: komut yok");
        assert!(s.contains(SURUM), "{yol}: sürüm {SURUM} yok");
    }
    assert!(oku("araclar/bagimlilik-denetle").contains(&format!("SURUM={SURUM}")));
}

#[test]
fn pb1_check_ag_okumaz() {
    let mut adlar = BTreeSet::new();
    for satir in oku("scripts/check.conf").lines() {
        let t = satir.trim();
        if t.is_empty()
            || t.starts_with('#')
            || t.starts_with("requires ")
            || t.starts_with("inputs ")
        {
            continue;
        }
        let (ad, komut) = t.split_once(": ").expect("adım satırı");
        let ad = ad.trim_end_matches(" [fast]");
        for yasak in ["cargo-deny", "cargo deny", "bagimlilik-denetle"] {
            assert!(!komut.contains(yasak), "{ad} adımı {yasak} çalıştırıyor");
        }
        adlar.insert(ad.to_owned());
    }
    let beklenen: BTreeSet<String> = ["fmt", "lint", "unit", "gizlilik", "integration"]
        .map(String::from)
        .into();
    assert_eq!(adlar, beklenen);
}

#[test]
fn pb3_lisans_listesi_ayni() {
    // docs/security.md: "- İzinli lisanslar: <SPDX>, <SPDX>, …; yazı tipi için …" (SIL OFL bir crate lisansı değil).
    let belge = oku("docs/security.md");
    let satir = belge
        .lines()
        .find_map(|l| l.strip_prefix("- İzinli lisanslar: "))
        .expect("İzinli lisanslar satırı");
    let belgedeki: BTreeSet<String> = satir
        .split(';')
        .next()
        .unwrap()
        .split(',')
        .map(|s| s.trim().to_owned())
        .collect();

    let toml = oku("deny.toml");
    let bas = toml.find("\nallow = [").expect("deny.toml allow");
    let liste = &toml[bas..];
    let liste = &liste[liste.find('[').unwrap() + 1..liste.find(']').unwrap()];
    let tomldaki: BTreeSet<String> = liste
        .split(',')
        .map(|s| s.trim().trim_matches('"').to_owned())
        .filter(|s| !s.is_empty())
        .collect();

    assert_eq!(belgedeki, tomldaki);
    assert_eq!(tomldaki.len(), 7, "{tomldaki:?}");
}

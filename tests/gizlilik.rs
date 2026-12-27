//! Repo gizliliği taraması `araclar/gizlilik-tara` (spec 0004, AC-6, AC-7).
//!
//! Betik geçici git repolarında çalıştırılır. Kişisel kalıp örnekleri kaynakta `concat!` ile parçalanır:
//! böylece bu dosya gerçek repo taramasında ihlal sayılmaz (plan R3). Gerçek repo taramasını `gizlilik`
//! adımı kanıtlar (plan, round 1 L-1).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use tempfile::TempDir;

fn kok() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn git(dizin: &Path, args: &[&str]) {
    let c = Command::new("git")
        .arg("-C")
        .arg(dizin)
        .args(args)
        .output()
        .expect("git");
    assert!(c.status.success(), "git {args:?}: {c:?}");
}

/// Dosyaları yazıp `git add` eden geçici repo.
fn repo(dosyalar: &[(&str, &str)]) -> TempDir {
    let k = TempDir::new().unwrap();
    git(k.path(), &["init", "-q"]);
    for (ad, icerik) in dosyalar {
        let yol = k.path().join(ad);
        fs::create_dir_all(yol.parent().unwrap()).unwrap();
        fs::write(yol, icerik).unwrap();
    }
    git(k.path(), &["add", "-A"]);
    k
}

struct Sonuc {
    kod: i32,
    stdout: String,
    stderr: String,
}

fn tara(dizin: &Path) -> Sonuc {
    let c = Command::new(kok().join("araclar/gizlilik-tara"))
        .arg(dizin)
        .output()
        .expect("gizlilik-tara");
    Sonuc {
        kod: c.status.code().unwrap(),
        stdout: String::from_utf8(c.stdout).unwrap(),
        stderr: String::from_utf8(c.stderr).unwrap(),
    }
}

/// Kırmızı: yalnız beklenen `dosya:satır` satırları; sızan metin hiçbir akışta yok (R-6, G-4).
fn kirmizi(dosyalar: &[(&str, &str)], beklenen: &[&str], sizanlar: &[&str]) {
    let r = repo(dosyalar);
    let s = tara(r.path());
    assert_eq!(s.kod, 1, "stdout {:?} stderr {:?}", s.stdout, s.stderr);
    assert_eq!(s.stdout.lines().collect::<Vec<_>>(), beklenen);
    for m in sizanlar {
        assert!(
            !s.stdout.contains(m) && !s.stderr.contains(m),
            "sızan metin çıktıda"
        );
    }
}

#[test]
fn ac6_kaliplar_kirmizi() {
    let ev = concat!("/ho", "me/ali/");
    let mac = concat!("/Us", "ers/ali/");
    let win = concat!("C:", "\\Us", "ers\\ali\\");
    let eposta = concat!("kisi", "@", "ornek.com");
    let metin = format!("yol {ev}x\nmac {mac}x\nwin {win}x\nposta {eposta}\ntemiz\n");
    kirmizi(
        &[("a.md", &metin), ("gizli/.ayar", &format!("x {eposta}\n"))],
        &["a.md:1", "a.md:2", "a.md:3", "a.md:4", "gizli/.ayar:1"],
        &[ev, mac, win, eposta],
    );
}

#[test]
fn ac6_istisnalar_yesil() {
    let lisans = concat!("Yazar <yazar", "@", "ornek.org>\n");
    let metin = "\
noreply@anthropic.com ve 12345+ad@users.noreply.github.com
selftest@example.invalid, a@example.com, b@alt.example.org, c@x.test, d@a.localhost, e@EXAMPLE.NET
yer tutucu: /home/<ad>/ ve /Users/<ad>/ ve C:\\Users\\<ad>\\
actions/checkout@v4 ve paket@latest
";
    let r = repo(&[("b.md", metin), ("fonts/LICENSE.txt", lisans)]);
    let s = tara(r.path());
    assert_eq!(
        (s.kod, s.stdout.as_str(), s.stderr.as_str()),
        (0, "", ""),
        "istisnalar kırmızı yapmamalı"
    );
}

#[test]
fn ac6_ayni_satir_kirmizi() {
    // Karar adres başına (round 1 L-2) ve ayrılmış alan etiket sınırlı (round 2 L-2).
    let kisi = concat!("kisi", "@", "ornek.com");
    let sahte_noreply = concat!("xnoreply", "@", "ornek.com");
    let notexample = concat!("a", "@", "notexample.com");
    let alt_test = concat!("b", "@", "a.test.com");
    let metin = format!(
        "noreply@github.com ve {kisi}\n{sahte_noreply}\n{notexample}\n{alt_test}\nselftest@example.invalid\n"
    );
    kirmizi(
        &[("c.txt", &metin)],
        &["c.txt:1", "c.txt:2", "c.txt:3", "c.txt:4"],
        &[kisi, sahte_noreply, notexample, alt_test],
    );
}

#[test]
fn ac6_hata_yolu_kapali() {
    // Git reposu olmayan kök ve bir reponun alt klasörü: tarama yapılamaz, çıkış 2 (round 2 M-1).
    let bos = TempDir::new().unwrap();
    let s = tara(bos.path());
    assert_eq!((s.kod, s.stdout.as_str()), (2, ""), "{:?}", s.stderr);
    assert_eq!(s.stderr.lines().count(), 1);

    let r = repo(&[("alt/d.md", "temiz\n")]);
    let s = tara(&r.path().join("alt"));
    assert_eq!((s.kod, s.stdout.as_str()), (2, ""), "{:?}", s.stderr);
}

#[test]
fn ac6_okunamayan_dosya_kirmizi() {
    // git grep okuyamadığı dosyada da 1 ("eşleşme yok") döner; betik bunu temiz saymaz (review round 1 L-1).
    use std::os::unix::fs::PermissionsExt;
    let eposta = concat!("kisi", "@", "ornek.com");
    let r = repo(&[("e.md", &format!("{eposta}\n")), ("f.md", "temiz\n")]);
    let yol = r.path().join("e.md");
    fs::set_permissions(&yol, fs::Permissions::from_mode(0o000)).unwrap();
    if fs::read(&yol).is_ok() {
        // root gibi izinleri aşan bir kullanıcıda vaka kurulamaz; izin geri verilir.
        fs::set_permissions(&yol, fs::Permissions::from_mode(0o644)).unwrap();
        eprintln!("ac6_okunamayan_dosya_kirmizi: izinler aşılıyor, vaka kurulamadı");
        return;
    }
    let s = tara(r.path());
    fs::set_permissions(&yol, fs::Permissions::from_mode(0o644)).unwrap();
    assert_eq!((s.kod, s.stdout.as_str()), (2, ""), "{:?}", s.stderr);
    assert!(!s.stderr.contains(eposta), "sızan metin çıktıda");
}

#[test]
fn ac7_yerel_yol_yok() {
    let agents = fs::read_to_string(kok().join("AGENTS.md")).unwrap();
    assert!(agents.lines().count() <= 40, "AGENTS.md 40 satırı aşmaz");
    assert!(
        agents.contains("`yerel.md`"),
        "AGENTS.md yerel dosyayı gösterir"
    );
    let plan = fs::read_to_string(kok().join("specs/plans/0001-plan.md")).unwrap();
    for (ad, metin) in [("AGENTS.md", &agents), ("0001-plan.md", &plan)] {
        for kalip in [concat!("/ho", "me/"), concat!("/Us", "ers/")] {
            assert!(!metin.contains(kalip), "{ad} mutlak yol içeriyor");
        }
    }
    let c = Command::new("git")
        .arg("-C")
        .arg(kok())
        .args(["check-ignore", "-q", "yerel.md"])
        .status()
        .unwrap();
    assert!(c.success(), "yerel.md gitignore'lu olmalı");
}

// ---- spec 0007: kör noktalar (CB-1…CB-4, PB-3) ----

#[test]
fn cb1_ayracsiz_yol_kirmizi() {
    let ev = concat!("/ho", "me/ali");
    let mac = concat!("/Us", "ers/ali");
    let metin = format!(
        "{ev}\n\"{ev}\"\n({mac})\nyol {ev} burada\n{mac},x\n{ev}:x\nyer tutucu /home/<ad> ve /home/ ve /Users/<ad>\n"
    );
    kirmizi(
        &[("a.md", &metin)],
        &["a.md:1", "a.md:2", "a.md:3", "a.md:4", "a.md:5", "a.md:6"],
        &[ev, mac],
    );
}

#[test]
fn cb2_windows_harf_duyarsiz_kirmizi() {
    let kucuk = concat!("c:", "\\us", "ers\\ali");
    let json = concat!("C:", "\\\\Us", "ers\\\\ali\\\\x");
    let ileri = concat!("C:", "/Us", "ers/ali");
    let buyuk = concat!("D:", "\\US", "ERS\\ali\\");
    let duz = concat!("C:", "\\Us", "ers\\ali");
    let metin = format!(
        "{kucuk}\n\"{json}\"\n{ileri}\n{buyuk}\n({duz})\nyer tutucu C:\\Users\\<ad> ve C:\\\\Users\\\\<ad>\n"
    );
    kirmizi(
        &[("w.json", &metin)],
        &["w.json:1", "w.json:2", "w.json:3", "w.json:4", "w.json:5"],
        &[kucuk, json, ileri, buyuk, duz],
    );
}

#[cfg(unix)]
fn bagla(k: &Path, hedef: &str, ad: &str) {
    std::os::unix::fs::symlink(hedef, k.join(ad)).unwrap();
}

#[cfg(unix)]
#[test]
fn cb3_sembolik_bag_kirmizi() {
    let ev = concat!("/ho", "me/ali");
    let win = concat!("c:", "\\us", "ers\\ali");
    // Standart yazılış: `users` küçük harf olmadığından yalnız `nocasematch` ile eşleşir (review L-1).
    let winbuyuk = concat!("C:", "\\Us", "ers\\ali");
    let r = repo(&[("temiz.md", "temiz\n")]);
    bagla(r.path(), ev, "ev");
    bagla(r.path(), win, "win");
    bagla(r.path(), winbuyuk, "winbuyuk");
    bagla(r.path(), "../veri", "goreli");
    bagla(r.path(), "/usr/share/x", "sistem");
    git(r.path(), &["add", "-A"]);
    let s = tara(r.path());
    assert_eq!(s.kod, 1, "{:?} {:?}", s.stdout, s.stderr);
    assert_eq!(
        s.stdout.lines().collect::<Vec<_>>(),
        ["ev:1", "win:1", "winbuyuk:1"]
    );
    for m in [ev, win, winbuyuk] {
        assert!(
            !s.stdout.contains(m) && !s.stderr.contains(m),
            "sızan metin çıktıda"
        );
    }
}

#[cfg(unix)]
#[test]
fn cb3_bag_agacta_degisse_de_kirmizi() {
    // Git bağı index'te izler; çalışma ağacı ne olursa olsun commit'e giden hedef denetlenir (plan round 1 M-1, I-2).
    let ev = concat!("/ho", "me/ali");
    let r = repo(&[("duz", "temiz\n")]);
    bagla(r.path(), ev, "silinen");
    bagla(r.path(), ev, "dosyalasan");
    git(r.path(), &["add", "-A"]);
    fs::remove_file(r.path().join("silinen")).unwrap();
    fs::remove_file(r.path().join("dosyalasan")).unwrap();
    fs::write(r.path().join("dosyalasan"), "merhaba\n").unwrap();
    // Index'te düz dosya, ağaçta kişisel hedefli bağ.
    fs::remove_file(r.path().join("duz")).unwrap();
    bagla(r.path(), ev, "duz");
    let s = tara(r.path());
    assert_eq!(s.kod, 1, "{:?} {:?}", s.stdout, s.stderr);
    assert_eq!(
        s.stdout.lines().collect::<Vec<_>>(),
        ["dosyalasan:1", "duz:1", "silinen:1"]
    );
    assert!(!s.stdout.contains(ev) && !s.stderr.contains(ev));
}

#[cfg(unix)]
#[test]
fn pb3_bag_blobu_okunamazsa_hata() {
    // Bağın blob'u okunamazsa tarama yapılamamıştır: çıkış 2, hedef hiçbir akışta yok (plan A-2).
    let ev = concat!("/ho", "me/ali");
    let r = repo(&[("a.md", "temiz\n")]);
    bagla(r.path(), ev, "bag");
    git(r.path(), &["add", "-A"]);
    let c = Command::new("git")
        .arg("-C")
        .arg(r.path())
        .args(["ls-files", "-s", "bag"])
        .output()
        .unwrap();
    let satir = String::from_utf8(c.stdout).unwrap();
    let oid = satir.split_whitespace().nth(1).unwrap().to_string();
    let obje = r
        .path()
        .join(".git/objects")
        .join(&oid[..2])
        .join(&oid[2..]);
    fs::remove_file(obje).unwrap();
    // Bağ çalışma ağacından da kalkar: hedef yalnız index'te.
    fs::remove_file(r.path().join("bag")).unwrap();
    let s = tara(r.path());
    assert_eq!((s.kod, s.stdout.as_str()), (2, ""), "{:?}", s.stderr);
    assert!(!s.stderr.contains(ev), "sızan metin çıktıda");
}

#[test]
fn cb4_guvenlik_belgesi_kaliplari() {
    let belge = fs::read_to_string(kok().join("docs/security.md")).unwrap();
    for m in [
        "ayraçsız",
        "harf duyarsız",
        "C:\\\\Users\\\\<ad>",
        "sembolik bağ",
    ] {
        assert!(belge.contains(m), "docs/security.md şunu saymıyor: {m}");
    }
}

// ---- spec 0008: commit'e giden index kopyası da taranır (CB-1…CB-3, PB-2, PB-3) ----

/// Dosyaları index'e ekler, sonra çalışma ağacında `sonra` içeriğine çevirir (`None`: siler).
fn index_kirli(r: &Path, dosyalar: &[(&str, &str, Option<&str>)]) {
    for (ad, once, _) in dosyalar {
        let yol = r.join(ad);
        fs::create_dir_all(yol.parent().unwrap()).unwrap();
        fs::write(&yol, once).unwrap();
    }
    git(r, &["add", "-A"]);
    for (ad, _, sonra) in dosyalar {
        match sonra {
            Some(m) => fs::write(r.join(ad), m).unwrap(),
            None => fs::remove_file(r.join(ad)).unwrap(),
        }
    }
}

#[test]
fn cb1_index_kopyasi_kirmizi() {
    let ev = concat!("/ho", "me/ali");
    let win = concat!("C:", "\\Us", "ers\\ali");
    let eposta = concat!("kisi", "@", "ornek.com");
    let a = format!("x\n{ev}\n");
    let b = format!("{ev}\n");
    let c = format!("{eposta}\n");
    let g = format!("{win}\n");
    let r = repo(&[("temiz.md", "temiz\n")]);
    index_kirli(
        r.path(),
        &[
            ("a.md", &a, Some("x\ntemiz\n")),
            ("b.md", &b, None),
            ("c.md", &c, Some("temiz\n")),
            ("g.md", &g, Some("temiz\n")),
        ],
    );
    let s = tara(r.path());
    assert_eq!(s.kod, 1, "{:?} {:?}", s.stdout, s.stderr);
    assert_eq!(
        s.stdout.lines().collect::<Vec<_>>(),
        ["a.md:2", "b.md:1", "c.md:1", "g.md:1"]
    );
    for m in [ev, win, eposta] {
        assert!(
            !s.stdout.contains(m) && !s.stderr.contains(m),
            "sızan metin çıktıda"
        );
    }
}

#[test]
fn cb2_agac_kopyasi_ve_tekrar() {
    let ev = concat!("/ho", "me/ali");
    let kirli = format!("{ev}\n");
    let r = repo(&[("temiz.md", "temiz\n")]);
    index_kirli(
        r.path(),
        &[
            // Index temiz, çalışma ağacı kirli (eklenmemiş değişiklik).
            ("d.md", "temiz\n", Some(&kirli)),
            // İki kopyada aynı satırda kirli: tek satır.
            ("e.md", &kirli, Some(&kirli)),
            // İki kopyada farklı satırlarda kirli: iki gerçek konum (G-2).
            ("f.md", &kirli, Some(&format!("x\n{ev}\n"))),
        ],
    );
    let s = tara(r.path());
    assert_eq!(s.kod, 1, "{:?} {:?}", s.stdout, s.stderr);
    assert_eq!(
        s.stdout.lines().collect::<Vec<_>>(),
        ["d.md:1", "e.md:1", "f.md:1", "f.md:2"]
    );
}

#[test]
fn cb3_guvenlik_belgesi_index() {
    let belge = fs::read_to_string(kok().join("docs/security.md")).unwrap();
    assert!(
        belge.contains("commit'e giden index kopyası"),
        "docs/security.md index taramasını söylemiyor"
    );
}

#[test]
fn pb2_index_istisnalari_yesil() {
    let ev = concat!("/ho", "me/ali/");
    let lisans = format!("{ev}\n");
    let ikili = format!("a\0b\n{ev}\n");
    let r = repo(&[("temiz.md", "temiz\n")]);
    index_kirli(
        r.path(),
        &[
            ("fonts/LICENSE.txt", &lisans, Some("temiz\n")),
            ("veri.bin", &ikili, Some("a\0b\n")),
        ],
    );
    let s = tara(r.path());
    assert_eq!((s.kod, s.stdout.as_str()), (0, ""), "{:?}", s.stderr);
}

#[test]
fn pb3_index_blobu_okunamazsa_hata() {
    // Çalışma ağacı temiz ve okunur; yalnız index kopyası okunamaz: tarama yapılamamıştır (PB-3).
    let r = repo(&[("a.md", "temiz\n")]);
    let c = Command::new("git")
        .arg("-C")
        .arg(r.path())
        .args(["ls-files", "-s", "a.md"])
        .output()
        .unwrap();
    let satir = String::from_utf8(c.stdout).unwrap();
    let oid = satir.split_whitespace().nth(1).unwrap().to_string();
    fs::remove_file(
        r.path()
            .join(".git/objects")
            .join(&oid[..2])
            .join(&oid[2..]),
    )
    .unwrap();
    let s = tara(r.path());
    assert_eq!((s.kod, s.stdout.as_str()), (2, ""), "{:?}", s.stderr);
    assert!(
        !s.stderr.contains(&oid) && !s.stderr.contains("a.md"),
        "{:?}",
        s.stderr
    );
}

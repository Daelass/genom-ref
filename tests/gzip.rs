//! Uçtan uca gzip testleri (spec 0002, AC-2…AC-8). Gzip türevleri çalışma anında `tests/veri/*.fa`'dan
//! `flate2` ile üretilir; tek istisna bağımsız kodlayıcıyla üretilmiş `cok_parcali_python.fa.gz`.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use assert_cmd::Command;
use flate2::{Compression, GzBuilder};
use tempfile::TempDir;

const GZIP_HATASI: &str = "gzip açılamadı (bozuk veya kesik dosya)";

fn veri(ad: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/veri")
        .join(ad)
}

fn oku(ad: &str) -> Vec<u8> {
    fs::read(veri(ad)).unwrap()
}

fn gz(metin: &[u8]) -> Vec<u8> {
    let mut k = flate2::write::GzEncoder::new(Vec::new(), Compression::default());
    k.write_all(metin).unwrap();
    k.finish().unwrap()
}

/// Çok parçalı gzip: `sinirlar`'da bölünür; 2. parça FNAME, 3. parça FEXTRA (BGZF `BC`) taşır;
/// sonda içeriği boş bir parça (BGZF dosya sonu bloğu gibi) bulunur.
fn cok_parcali(metin: &[u8], sinirlar: [usize; 2]) -> Vec<u8> {
    let [a, b] = sinirlar;
    let mut adli = GzBuilder::new()
        .filename("parca.fa")
        .write(Vec::new(), Compression::fast());
    adli.write_all(&metin[a..b]).unwrap();
    let mut ekli = GzBuilder::new()
        .extra(vec![b'B', b'C', 2, 0, 0, 0])
        .write(Vec::new(), Compression::best());
    ekli.write_all(&metin[b..]).unwrap();
    [
        gz(&metin[..a]),
        adli.finish().unwrap(),
        ekli.finish().unwrap(),
        gz(b""),
    ]
    .concat()
}

/// Üçte bir ve üçte iki noktalarından bölünmüş çok parçalı gzip.
fn ucte(metin: &[u8]) -> Vec<u8> {
    cok_parcali(metin, [metin.len() / 3, 2 * metin.len() / 3])
}

struct Klasor(TempDir);

impl Klasor {
    fn new() -> Self {
        Klasor(TempDir::new().unwrap())
    }

    fn yaz(&self, ad: &str, bayt: &[u8]) -> PathBuf {
        let yol = self.0.path().join(ad);
        fs::write(&yol, bayt).unwrap();
        yol
    }

    fn cikti(&self) -> PathBuf {
        self.0.path().join("rapor.pdf")
    }
}

fn arac() -> Command {
    Command::cargo_bin("genom-ref").expect("genom-ref ikilisi")
}

/// Başarılı çalışmanın dosya adından arındırılmış sonucu: konsol özet satırları (dosya sütunu
/// atılır) ve PDF metni (dosya adları silinir).
fn sayilar(girdiler: [&Path; 3], cikti: &Path) -> (Vec<String>, String) {
    let sonuc = arac()
        .args(girdiler)
        .arg("-o")
        .arg(cikti)
        .assert()
        .success()
        .code(0);
    let ozet = String::from_utf8(sonuc.get_output().stdout.clone()).unwrap();
    let satirlar: Vec<String> = ozet
        .lines()
        .take(3)
        .map(|s| {
            let mut alanlar: Vec<&str> = s.split('\t').collect();
            alanlar.remove(1);
            alanlar.join("\t")
        })
        .collect();
    assert_eq!(satirlar.len(), 3, "özet: {ozet}");
    let belge = lopdf::Document::load(cikti).expect("PDF açılabilmeli");
    assert_eq!(
        belge.get_pages().len(),
        7,
        "özet + genel grafikler + beş kromozom sayfası (spec 0006, R-1)"
    );
    let mut metin = belge.extract_text(&[1]).unwrap();
    for g in girdiler {
        let ad = g.file_name().unwrap().to_string_lossy();
        metin = metin.replace(ad.as_ref(), "");
    }
    fs::remove_file(cikti).unwrap();
    (satirlar, metin)
}

fn duz_standart() -> [PathBuf; 3] {
    [veri("temel.fa"), veri("ikinci.fa"), veri("ucuncu.fa")]
}

fn yollar(p: &[PathBuf; 3]) -> [&Path; 3] {
    [p[0].as_path(), p[1].as_path(), p[2].as_path()]
}

fn beklenen(k: &Klasor) -> (Vec<String>, String) {
    sayilar(yollar(&duz_standart()), &k.cikti())
}

#[test]
fn ac2_tek_parcali_gzip_ayni_rapor() {
    let k = Klasor::new();
    let beklenen = beklenen(&k);
    let gzler = [
        k.yaz("temel.fa.gz", &gz(&oku("temel.fa"))),
        k.yaz("ikinci.fa.gz", &gz(&oku("ikinci.fa"))),
        k.yaz("ucuncu.fa.gz", &gz(&oku("ucuncu.fa"))),
    ];
    assert_eq!(sayilar(yollar(&gzler), &k.cikti()), beklenen);
}

#[test]
fn ac3_cok_parcali_gzip_ayni_rapor() {
    let k = Klasor::new();
    let beklenen = beklenen(&k);
    let temel = oku("temel.fa");
    // temel.fa: 9 = "AAT|TGG" dizi ortası, 22 = ">ch|r2" başlık ortası.
    assert_eq!(&temel[..9], b">chr1\nAAT");
    assert_eq!(&temel[19..22], b">ch");
    let gzler = [
        k.yaz("temel.fa.gz", &cok_parcali(&temel, [9, 22])),
        k.yaz("ikinci.fa.gz", &ucte(&oku("ikinci.fa"))),
        k.yaz("ucuncu.fa.gz", &ucte(&oku("ucuncu.fa"))),
    ];
    assert_eq!(sayilar(yollar(&gzler), &k.cikti()), beklenen);
}

#[test]
fn ac3_bagimsiz_kodlayici_ornegi() {
    let k = Klasor::new();
    let beklenen = beklenen(&k);
    let girdiler = [
        veri("cok_parcali_python.fa.gz"),
        veri("ikinci.fa"),
        veri("ucuncu.fa"),
    ];
    assert_eq!(&oku("cok_parcali_python.fa.gz")[..2], [0x1f, 0x8b]);
    assert_eq!(sayilar(yollar(&girdiler), &k.cikti()), beklenen);
}

#[test]
fn ac4_icerikten_tanima() {
    let k = Klasor::new();
    let beklenen = beklenen(&k);
    let girdiler = [
        k.yaz("gizli_gzip.fa", &gz(&oku("temel.fa"))),
        k.yaz("aslinda_duz.fa.gz", &oku("ikinci.fa")),
        veri("ucuncu.fa"),
    ];
    assert_eq!(sayilar(yollar(&girdiler), &k.cikti()), beklenen);
}

#[test]
fn ac5_karisik_girdi() {
    let k = Klasor::new();
    let beklenen = beklenen(&k);
    let girdiler = [
        veri("temel.fa"),
        k.yaz("ikinci.fa.gz", &gz(&oku("ikinci.fa"))),
        k.yaz("ucuncu.fa.gz", &ucte(&oku("ucuncu.fa"))),
    ];
    assert_eq!(sayilar(yollar(&girdiler), &k.cikti()), beklenen);
}

/// Hata vakası: kod 1, tek satırlık `Hata: <yol>: …` mesajı döner; PDF ve geçici dosya kalmaz.
fn hata(ilk: &Path) -> String {
    let k = Klasor::new();
    let cikti = k.cikti();
    let sonuc = arac()
        .arg(ilk)
        .args([veri("ikinci.fa"), veri("ucuncu.fa")])
        .arg("-o")
        .arg(&cikti)
        .assert()
        .failure()
        .code(1);
    assert!(sonuc.get_output().stdout.is_empty(), "stdout boş olmalı");
    let mesaj = String::from_utf8(sonuc.get_output().stderr.clone()).unwrap();
    let onek = format!("Hata: {}: ", ilk.display());
    assert!(mesaj.starts_with(&onek), "`{onek}` ile başlamıyor: {mesaj}");
    assert!(!cikti.exists(), "PDF oluştu");
    assert_eq!(fs::read_dir(k.0.path()).unwrap().count(), 0, "dosya kaldı");
    mesaj[onek.len()..].to_string()
}

#[test]
fn ac6_acilan_icerige_fasta_kurallari() {
    let k = Klasor::new();
    let mut uzun = vec![b'>'];
    uzun.extend(std::iter::repeat_n(b'x', 64 * 1024 + 1));
    uzun.extend_from_slice(b"\nACGT\n");
    for (ad, icerik) in [
        ("basliksiz", oku("basliksiz.fa")),
        ("bos", Vec::new()),
        ("izinsiz_u", oku("izinsiz_u.fa")),
        ("uzun_baslik", uzun),
    ] {
        let duz = hata(&k.yaz(&format!("{ad}.fa"), &icerik));
        let acilan = hata(&k.yaz(&format!("{ad}.fa.gz"), &gz(&icerik)));
        assert_eq!(acilan, duz, "{ad}: gzip ile düz aynı hatayı vermeli");
        assert!(!acilan.contains(GZIP_HATASI), "{ad}: {acilan}");
    }
}

#[test]
fn ac7_bozuk_gzip() {
    let k = Klasor::new();
    let temel = oku("temel.fa");
    let iyi = cok_parcali(&temel, [9, 22]);
    let son = iyi.len();
    let mut vakalar: Vec<(&str, Vec<u8>)> = vec![("kesik", iyi[..son - 10].to_vec())];
    // crc: son veri parçasının CRC'si — sondaki boş parçanın (gz(b"")) ve CRC+ISIZE'ın (8 bayt) önü
    // (review round 1, L-1); veri: ilk parçanın deflate verisi.
    let crc = son - gz(b"").len() - 8;
    let mut beklenen_crc = flate2::Crc::new();
    beklenen_crc.update(&temel[22..]);
    assert_eq!(
        iyi[crc..crc + 4],
        beklenen_crc.sum().to_le_bytes(),
        "konum son veri parçasının CRC'si olmalı"
    );
    for (ad, konum) in [("crc", crc), ("veri", 12)] {
        let mut b = iyi.clone();
        b[konum] ^= 0xff;
        vakalar.push((ad, b));
    }
    vakalar.push(("cop", [iyi.as_slice(), b"cop\n"].concat()));
    vakalar.push(("sifir_dolgu", [iyi.as_slice(), &[0u8; 64]].concat()));
    for (ad, bayt) in vakalar {
        let mesaj = hata(&k.yaz(&format!("{ad}.fa.gz"), &bayt));
        assert_eq!(mesaj, format!("{GZIP_HATASI}\n"), "{ad}");
    }
}

#[test]
fn ac8_bir_ve_iki_bayt() {
    let k = Klasor::new();
    let bir = hata(&k.yaz("bir.fa", &[0x1f]));
    assert!(bir.contains("'>' başlığıyla başlamıyor"), "1 bayt: {bir}");
    let iki = hata(&k.yaz("iki.fa", &[0x1f, 0x8b]));
    assert_eq!(iki, format!("{GZIP_HATASI}\n"));
}

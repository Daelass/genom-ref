//! Karşılaştırma modelinden tek sayfalık PDF ve konsol özeti üretir.
//!
//! Hesap yapmaz: oranlar `karsilastirma` modelinden hazır gelir; burada yalnız biçimlenir (plan A-1).
//! PDF tarih ve değişken metadata taşımaz; aynı model aynı baytları verir (spec 0001, R-8).

use krilla::Document;
use krilla::color::rgb;
use krilla::geom::{PathBuilder, Point};
use krilla::page::PageSettings;
use krilla::paint::Stroke;
use krilla::text::{Font, TextDirection};

use crate::hata::Hata;
use crate::karsilastirma::{Genom, Kapsam, Karsilastirma, Uyari};

const NORMAL: &[u8] = include_bytes!("../fonts/LiberationSans-Regular.ttf");
const KALIN: &[u8] = include_bytes!("../fonts/LiberationSans-Bold.ttf");

/// A4, punto cinsinden.
const SAYFA: (f32, f32) = (595.0, 842.0);
const SOL: f32 = 50.0;
const SAG: f32 = 545.0;

// ------------------------------------------------------------------ biçimleme

/// Binlik ayırıcı nokta: `3080436051` → `3.080.436.051`.
pub fn binlik(v: u64) -> String {
    let r = v.to_string();
    let mut s = String::with_capacity(r.len() + r.len() / 3);
    for (i, c) in r.chars().enumerate() {
        if i > 0 && (r.len() - i).is_multiple_of(3) {
            s.push('.');
        }
        s.push(c);
    }
    s
}

/// 4 ondalık basamak, ondalık virgül: `40.91234` → `40,9123`.
pub fn yuzde4(v: f64) -> String {
    format!("{v:.4}").replace('.', ",")
}

/// Dosya adı gibi dışarıdan gelen metni temizler: denetim karakterleri ve yön değiştiriciler
/// (U+202A–U+202E, U+2066–U+2069) `?` olur (`docs/security.md`, Input & output; review M-2).
pub fn temiz(m: &str) -> String {
    m.chars()
        .map(|c| {
            let yon = matches!(c, '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}');
            if c.is_control() || yon { '?' } else { c }
        })
        .collect()
}

/// Uzun dosya adlarını sütuna sığdırır.
fn kisalt(m: &str, en_fazla: usize) -> String {
    if m.chars().count() <= en_fazla {
        m.into()
    } else {
        m.chars().take(en_fazla - 1).chain(['…']).collect()
    }
}

/// Konsol özeti: bir genom, bir satır.
pub fn ozet(g: &Genom) -> String {
    let [a, t, gg, c] = g.yuzdeler.map(yuzde4);
    format!(
        "{}\t{}\tA %{a}\tT %{t}\tG %{gg}\tC %{c}\tGC %{}",
        g.surum,
        temiz(&g.dosya),
        yuzde4(g.gc)
    )
}

/// Raporun tabloları, hücre metinleri olarak (PDF'ten bağımsız denetlenebilir).
pub struct Tablolar {
    pub oranlar: Vec<[String; 7]>,
    pub sayilar: Vec<[String; 7]>,
}

pub const ORAN_BASLIKLARI: [&str; 7] = ["Sürüm", "Dosya", "A %", "T %", "G %", "C %", "GC %"];
pub const SAYI_BASLIKLARI: [&str; 7] = [
    "Sürüm",
    "Dizi",
    "Kesin baz (A+T+G+C)",
    "N",
    "Diğer",
    "Hariç dizi",
    "Hariç uzunluk",
];

pub fn tablolar(k: &Karsilastirma) -> Tablolar {
    let oranlar = k
        .genomlar
        .iter()
        .map(|g| {
            let [a, t, gg, c] = g.yuzdeler.map(yuzde4);
            [
                g.surum.into(),
                kisalt(&temiz(&g.dosya), 26),
                a,
                t,
                gg,
                c,
                yuzde4(g.gc),
            ]
        })
        .collect();
    let sayilar = k
        .genomlar
        .iter()
        .map(|g| {
            [
                g.surum.into(),
                binlik(g.dizi_sayisi as u64),
                binlik(g.sayim.kesin()),
                binlik(g.sayim.n),
                binlik(g.sayim.diger),
                binlik(g.haric_dizi as u64),
                binlik(g.haric_uzunluk),
            ]
        })
        .collect();
    Tablolar { oranlar, sayilar }
}

/// Alt başlık: hangi diziler sayıldı (spec 0003, R-8).
pub fn kapsam_metni(kapsam: Kapsam) -> &'static str {
    match kapsam {
        Kapsam::Ana => "hg18 · hg19 · hg38 — ana kromozomlar (1–22, X, Y, M) sayıldı.",
        Kapsam::Tum => "hg18 · hg19 · hg38 — dosyadaki bütün diziler sayıldı.",
    }
}

/// Bir uyarının metni; dosya adı içermez, dosyayı sürüm etiketi tanımlar (plan A-1).
fn uyari_metni(u: &Uyari, surum: &str) -> String {
    match u {
        Uyari::Chr1Uyumsuz { uzunluk, beklenen } => format!(
            "kromozom 1 uzunluğu {} baz, {surum} için beklenen {} baz; dosya kesik veya farklı bir derleme olabilir",
            binlik(*uzunluk),
            binlik(*beklenen)
        ),
        Uyari::Chr1Yok => {
            "dosyada kromozom 1 yok; sürüm, kromozom 1 uzunluğundan denetlenemedi".into()
        }
        Uyari::EksikKromozom(eksik) => format!(
            "dosyada eksik ana kromozom ({}): {}",
            eksik.len(),
            eksik.join(", ")
        ),
    }
}

/// Uyarılar, `"<sürüm>: <metin>"` biçiminde; sürüm sırası, her sürümde modeldeki sıra (spec 0003, R-7).
/// Konsol ve PDF aynı satırları kullanır.
pub fn uyari_satirlari(k: &Karsilastirma) -> Vec<String> {
    k.genomlar
        .iter()
        .flat_map(|g| {
            g.uyarilar
                .iter()
                .map(move |u| format!("{}: {}", g.surum, uyari_metni(u, g.surum)))
        })
        .collect()
}

/// Uyarı satırının PDF'te bir satıra sığan en çok karakter sayısı (9 pt; plan A-2, test ölçer).
const UYARI_KARAKTER: usize = 95;

/// Satırı sözcük sınırlarından `en_fazla` karakterlik parçalara böler.
fn kaydir(metin: &str, en_fazla: usize) -> Vec<String> {
    let mut satirlar = Vec::new();
    let mut satir = String::new();
    for sozcuk in metin.split(' ') {
        let uzunluk = satir.chars().count();
        if uzunluk > 0 && uzunluk + 1 + sozcuk.chars().count() > en_fazla {
            satirlar.push(std::mem::take(&mut satir));
        }
        if !satir.is_empty() {
            satir.push(' ');
        }
        satir.push_str(sozcuk);
    }
    if !satir.is_empty() {
        satirlar.push(satir);
    }
    satirlar
}

/// Tablo sütunlarının sol kenarları (punto).
const ORAN_X: [f32; 7] = [SOL, 95.0, 260.0, 317.0, 374.0, 431.0, 488.0];
const SAYI_X: [f32; 7] = [SOL, 96.0, 136.0, 252.0, 322.0, 367.0, 426.0];

/// "Uyarılar" bölümünün sayfadaki yeri.
const UYARI_UST: f32 = 360.0;
const UYARI_SATIR: f32 = 12.0;
/// Alt bilginin (805) üstünde kalınacak sınır.
const UYARI_ALT_SINIR: f32 = 790.0;
// Uyarılar sayı tablosunun (üst 250, ilk satır +22, 3 satır × 18) altında başlar: derleme anında.
const _: () = assert!(UYARI_UST > 250.0 + 22.0 + 3.0 * 18.0);

// ------------------------------------------------------------------ PDF

/// Tek sayfalık PDF'i bellekte üretir.
pub fn pdf(k: &Karsilastirma) -> Result<Vec<u8>, Hata> {
    let normal =
        Font::new(NORMAL.into(), 0).ok_or_else(|| Hata::Pdf("yazı tipi yüklenemedi".into()))?;
    let kalin = Font::new(KALIN.into(), 0)
        .ok_or_else(|| Hata::Pdf("kalın yazı tipi yüklenemedi".into()))?;
    let ayar =
        PageSettings::from_wh(SAYFA.0, SAYFA.1).ok_or_else(|| Hata::Pdf("sayfa boyutu".into()))?;
    let t = tablolar(k);

    let mut belge = Document::new();
    let mut sayfa = belge.start_page_with(ayar);
    let mut y = Yuzey {
        s: sayfa.surface(),
        normal,
        kalin,
    };

    y.yazi(
        SOL,
        70.0,
        18.0,
        true,
        "Referans genom A/T/G/C karşılaştırması",
    );
    y.yazi(SOL, 92.0, 10.0, false, kapsam_metni(k.kapsam));
    y.yazi(
        SOL,
        106.0,
        10.0,
        false,
        "Oranların paydası A+T+G+C; N ve diğer belirsizlik kodları paydaya girmez, ayrı sayılır.",
    );

    y.tablo(
        140.0,
        &ORAN_X,
        &ORAN_BASLIKLARI,
        t.oranlar.iter().map(|r| r.as_slice()),
    );

    y.tablo(
        250.0,
        &SAYI_X,
        &SAYI_BASLIKLARI,
        t.sayilar.iter().map(|r| r.as_slice()),
    );

    let uyarilar: Vec<String> = uyari_satirlari(k)
        .iter()
        .flat_map(|u| kaydir(u, UYARI_KARAKTER))
        .collect();
    if !uyarilar.is_empty() {
        y.yazi(SOL, UYARI_UST, 11.0, true, "Uyarılar");
        let mut satir_y = UYARI_UST + 18.0;
        for u in &uyarilar {
            if satir_y > UYARI_ALT_SINIR {
                return Err(Hata::Pdf("uyarılar sayfaya sığmıyor".into()));
            }
            y.yazi(SOL, satir_y, 9.0, false, u);
            satir_y += UYARI_SATIR;
        }
    }

    let alt = format!(
        "genom-ref {} · walking skeleton (spec 0001)",
        env!("CARGO_PKG_VERSION")
    );
    y.yazi(SOL, 805.0, 8.0, false, &alt);

    y.bitir();
    sayfa.finish();
    belge.finish().map_err(|e| Hata::Pdf(format!("{e:?}")))
}

struct Yuzey<'a> {
    s: krilla::surface::Surface<'a>,
    normal: Font,
    kalin: Font,
}

impl Yuzey<'_> {
    fn bitir(self) {
        self.s.finish();
    }

    fn yazi(&mut self, x: f32, y: f32, boy: f32, kalin: bool, metin: &str) {
        let font = if kalin {
            self.kalin.clone()
        } else {
            self.normal.clone()
        };
        self.s.draw_text(
            Point::from_xy(x, y),
            font,
            boy,
            metin,
            false,
            TextDirection::Auto,
        );
    }

    fn cizgi(&mut self, y: f32) {
        let mut pb = PathBuilder::new();
        pb.move_to(SOL, y);
        pb.line_to(SAG, y);
        if let Some(yol) = pb.finish() {
            self.s.set_stroke(Some(Stroke {
                paint: rgb::Color::new(150, 150, 150).into(),
                width: 0.7,
                ..Default::default()
            }));
            self.s.draw_path(&yol);
            self.s.set_stroke(None);
        }
    }

    fn tablo<'r>(
        &mut self,
        ust: f32,
        x: &[f32],
        basliklar: &[&str],
        satirlar: impl Iterator<Item = &'r [String]>,
    ) {
        for (xi, b) in x.iter().zip(basliklar) {
            self.yazi(*xi, ust, 10.0, true, b);
        }
        self.cizgi(ust + 6.0);
        let mut y = ust + 22.0;
        for satir in satirlar {
            for (xi, h) in x.iter().zip(satir) {
                self.yazi(*xi, y, 10.0, false, h);
            }
            y += 18.0;
        }
        self.cizgi(y - 10.0);
    }
}

#[cfg(test)]
mod testler {
    use super::*;
    use crate::karsilastirma::Kapsam;
    use crate::sayim::Sayim;

    fn genom(surum: &'static str, a: u64, t: u64, g: u64, c: u64) -> Genom {
        let sayim = Sayim {
            a,
            t,
            g,
            c,
            n: 1_000,
            diger: 7,
        };
        Genom {
            surum,
            dosya: format!("{surum}.fa"),
            sayim,
            dizi_sayisi: 2,
            haric_dizi: 0,
            haric_uzunluk: 0,
            yuzdeler: sayim.yuzdeler().unwrap(),
            gc: sayim.gc().unwrap(),
            uyarilar: Vec::new(),
        }
    }

    fn model() -> Karsilastirma {
        Karsilastirma {
            genomlar: [
                genom("hg18", 3, 3, 4, 4),
                genom("hg19", 4, 1, 1, 2),
                genom("hg38", 1, 1, 4, 4),
            ],
            kapsam: Kapsam::Ana,
        }
    }

    #[test]
    fn binlik_nokta_ondalik_virgul() {
        assert_eq!(binlik(0), "0");
        assert_eq!(binlik(999), "999");
        assert_eq!(binlik(1_234), "1.234");
        assert_eq!(binlik(3_080_436_051), "3.080.436.051");
        assert_eq!(yuzde4(40.912_345), "40,9123");
        assert_eq!(yuzde4(100.0 * 3.0 / 14.0), "21,4286");
        assert_eq!(yuzde4(50.0), "50,0000");
    }

    #[test]
    fn ozet_satiri_turkce_bicimde() {
        let g = genom("hg18", 3, 3, 4, 4);
        assert_eq!(
            ozet(&g),
            "hg18\thg18.fa\tA %21,4286\tT %21,4286\tG %28,5714\tC %28,5714\tGC %57,1429"
        );
    }

    #[test]
    fn tablolar_surum_sirasinda_ve_bicimli() {
        let t = tablolar(&model());
        let surumler: Vec<_> = t.oranlar.iter().map(|r| r[0].as_str()).collect();
        assert_eq!(surumler, ["hg18", "hg19", "hg38"]);
        assert_eq!(t.oranlar[1][2], "50,0000");
        assert_eq!(t.sayilar[0][3], "1.000", "N sütunu");
        assert_eq!(
            t.sayilar[0][4], "7",
            "Diğer sütunu N değil diğer kodları gösterir (VERIFY L-2)"
        );
        assert_eq!(t.sayilar[0][2], "14", "kesin baz sütunu");
        assert_eq!(t.sayilar[0].len(), SAYI_BASLIKLARI.len());
        let mut k = model();
        k.genomlar[1].haric_dizi = 3;
        k.genomlar[1].haric_uzunluk = 1_234_567;
        let t = tablolar(&k);
        assert_eq!(
            (t.sayilar[1][5].as_str(), t.sayilar[1][6].as_str()),
            ("3", "1.234.567"),
            "hariç dizi ve hariç uzunluk sütunları (spec 0003, R-8)"
        );
        assert_eq!(
            (t.sayilar[0][5].as_str(), t.sayilar[0][6].as_str()),
            ("0", "0")
        );
    }

    #[test]
    fn alt_baslik_kapsami_soyler() {
        assert!(kapsam_metni(Kapsam::Ana).contains("ana kromozomlar (1–22, X, Y, M) sayıldı"));
        assert!(kapsam_metni(Kapsam::Tum).contains("dosyadaki bütün diziler sayıldı"));
        let mut k = model();
        for (kapsam, beklenen) in [
            (Kapsam::Ana, "ana kromozomlar (1–22, X, Y, M) sayıldı"),
            (Kapsam::Tum, "dosyadaki bütün diziler sayıldı"),
        ] {
            k.kapsam = kapsam;
            let metin = pdf_metni(&pdf(&k).unwrap());
            assert!(metin.contains(beklenen), "{kapsam:?}: {metin}");
        }
    }

    #[test]
    fn uyari_satirlari_surum_sirasinda() {
        let mut k = model();
        k.genomlar[2].uyarilar = vec![Uyari::Chr1Yok, Uyari::EksikKromozom(vec!["1", "Y"])];
        k.genomlar[0].uyarilar = vec![Uyari::Chr1Uyumsuz {
            uzunluk: 1_234,
            beklenen: 247_249_719,
        }];
        assert_eq!(
            uyari_satirlari(&k),
            [
                "hg18: kromozom 1 uzunluğu 1.234 baz, hg18 için beklenen 247.249.719 baz; dosya kesik veya farklı bir derleme olabilir",
                "hg38: dosyada kromozom 1 yok; sürüm, kromozom 1 uzunluğundan denetlenemedi",
                "hg38: dosyada eksik ana kromozom (2): 1, Y",
            ]
        );
    }

    fn pdf_metni(bayt: &[u8]) -> String {
        let belge = lopdf::Document::load_mem(bayt).unwrap();
        assert_eq!(belge.get_pages().len(), 1, "tek sayfa");
        belge.extract_text(&[1]).unwrap()
    }

    #[test]
    fn uyari_yoksa_bolum_yok() {
        let metin = pdf_metni(&pdf(&model()).unwrap());
        assert!(!metin.contains("Uyarılar"), "{metin}");
        let mut k = model();
        k.genomlar[1].uyarilar = vec![Uyari::Chr1Yok];
        let metin = pdf_metni(&pdf(&k).unwrap());
        assert!(metin.contains("Uyarılar"), "{metin}");
        assert!(metin.contains("hg19: dosyada kromozom 1 yok"), "{metin}");
    }

    /// Yazı tipinin gerçek glif genişlikleriyle satır genişliği (punto): `cmap` (biçim 4) ve `hmtx`.
    fn genislik(font: &[u8], metin: &str, boy: f32) -> f32 {
        let u16_ = |o: usize| u16::from_be_bytes([font[o], font[o + 1]]) as usize;
        let u32_ = |o: usize| u32::from_be_bytes(font[o..o + 4].try_into().unwrap()) as usize;
        let tablo = |etiket: &[u8; 4]| {
            (0..u16_(4))
                .map(|i| 12 + 16 * i)
                .find(|&o| &font[o..o + 4] == etiket)
                .map(|o| u32_(o + 8))
                .unwrap()
        };
        let (head, hhea, hmtx, cmap) = (
            tablo(b"head"),
            tablo(b"hhea"),
            tablo(b"hmtx"),
            tablo(b"cmap"),
        );
        let em = u16_(head + 18) as f32;
        let metrik_sayisi = u16_(hhea + 34);
        let alt = (0..u16_(cmap + 2))
            .map(|i| cmap + 4 + 8 * i)
            .find(|&o| u16_(o) == 3 && u16_(o + 2) == 1)
            .map(|o| cmap + u32_(o + 4))
            .unwrap();
        assert_eq!(u16_(alt), 4, "cmap biçim 4");
        let parca = u16_(alt + 6) / 2;
        let (son, bas) = (alt + 14, alt + 16 + 2 * parca);
        let (delta, aralik) = (bas + 2 * parca, bas + 4 * parca);
        let glif = |c: char| -> usize {
            let k = c as usize;
            let i = (0..parca).find(|&i| u16_(son + 2 * i) >= k).unwrap();
            if u16_(bas + 2 * i) > k {
                return 0;
            }
            let ro = u16_(aralik + 2 * i);
            let g = if ro == 0 {
                k
            } else {
                u16_(aralik + 2 * i + ro + 2 * (k - u16_(bas + 2 * i)))
            };
            (g + u16_(delta + 2 * i)) & 0xffff
        };
        metin
            .chars()
            .map(|c| {
                let g = glif(c);
                assert_ne!(g, 0, "yazı tipinde glif yok: {c:?}");
                u16_(hmtx + 4 * g.min(metrik_sayisi - 1)) as f32
            })
            .sum::<f32>()
            / em
            * boy
    }

    #[test]
    fn uyarilar_tek_sayfaya_sigar() {
        // En kötü durum (plan A-2): her genomda chr1 uyarısı (en uzun sayı) + 25 eksik kromozom.
        let mut k = model();
        for g in &mut k.genomlar {
            g.uyarilar = vec![
                Uyari::Chr1Uyumsuz {
                    uzunluk: u64::MAX,
                    beklenen: 249_250_621,
                },
                Uyari::Chr1Yok,
                Uyari::EksikKromozom(crate::karsilastirma::KROMOZOMLAR.to_vec()),
            ];
        }
        let satirlar: Vec<String> = uyari_satirlari(&k)
            .iter()
            .flat_map(|u| kaydir(u, UYARI_KARAKTER))
            .collect();
        for s in &satirlar {
            let w = genislik(NORMAL, s, 9.0);
            assert!(w <= SAG - SOL, "{w} pt > {} pt: {s}", SAG - SOL);
        }
        let son = UYARI_UST + 18.0 + UYARI_SATIR * (satirlar.len() as f32 - 1.0);
        assert!(son <= UYARI_ALT_SINIR, "son satır {son} pt");
        let metin = pdf_metni(&pdf(&k).unwrap());
        assert!(metin.contains("Uyarılar"));
    }

    #[test]
    fn sayi_tablosu_sutunlari_tasmaz() {
        // Her sütunun kalın başlığı ve gerçek genomda beklenebilecek en geniş değeri bir sonraki
        // sütundan (4 pt boşlukla) veya sayfa kenarından önce biter.
        let en_genis = [
            "hg38",
            "9.999",
            "9.999.999.999",
            "999.999.999",
            "99.999",
            "9.999",
            "9.999.999.999",
        ];
        for i in 0..SAYI_X.len() {
            let sinir = SAYI_X.get(i + 1).copied().unwrap_or(SAG) - 4.0;
            let w =
                genislik(KALIN, SAYI_BASLIKLARI[i], 10.0).max(genislik(NORMAL, en_genis[i], 10.0));
            assert!(
                SAYI_X[i] + w <= sinir,
                "{}: {} > {sinir}",
                SAYI_BASLIKLARI[i],
                SAYI_X[i] + w
            );
        }
        for i in 0..ORAN_X.len() {
            let sinir = ORAN_X.get(i + 1).copied().unwrap_or(SAG) - 4.0;
            let deger = match i {
                0 => "hg38".to_string(),
                1 => "a".repeat(25) + "…",
                _ => "100,0000".into(),
            };
            let w = genislik(KALIN, ORAN_BASLIKLARI[i], 10.0).max(genislik(NORMAL, &deger, 10.0));
            assert!(
                ORAN_X[i] + w <= sinir,
                "{}: {} > {sinir}",
                ORAN_BASLIKLARI[i],
                ORAN_X[i] + w
            );
        }
    }

    #[test]
    fn kaydirma_sozcuk_sinirinda() {
        assert_eq!(kaydir("a bb ccc", 4), ["a bb", "ccc"]);
        assert_eq!(kaydir("tek", 2), ["tek"]);
        let uzun = "x ".repeat(100);
        assert!(
            kaydir(uzun.trim(), 95)
                .iter()
                .all(|s| s.chars().count() <= 95)
        );
    }

    #[test]
    fn dosya_adi_denetim_ve_yon_karakterlerinden_temizlenir() {
        assert_eq!(temiz("a\u{1b}b\u{202e}c\u{2066}d\ne.fa"), "a?b?c?d?e.fa");
        assert_eq!(temiz("çğıöşü-hg38.fa"), "çğıöşü-hg38.fa");
        let mut g = genom("hg18", 3, 3, 4, 4);
        g.dosya = "k\u{1b}z.fa".into();
        assert!(ozet(&g).contains("\tk?z.fa\t"));
        let k = Karsilastirma {
            genomlar: [g, genom("hg19", 1, 1, 1, 1), genom("hg38", 1, 1, 1, 1)],
            kapsam: Kapsam::Ana,
        };
        assert_eq!(tablolar(&k).oranlar[0][1], "k?z.fa");
    }

    #[test]
    fn uzun_dosya_adi_kisaltilir() {
        assert_eq!(kisalt("kisa.fa", 26), "kisa.fa");
        let uzun = "a".repeat(40);
        assert_eq!(kisalt(&uzun, 26).chars().count(), 26);
        assert!(kisalt(&uzun, 26).ends_with('…'));
    }

    #[test]
    fn pdf_gecerli_ve_belirlenimci() {
        let a = pdf(&model()).unwrap();
        assert!(a.starts_with(b"%PDF-"));
        assert_eq!(a, pdf(&model()).unwrap(), "aynı model aynı baytlar");
    }
}

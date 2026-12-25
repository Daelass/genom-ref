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
use crate::karsilastirma::{Genom, Karsilastirma};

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
    pub sayilar: Vec<[String; 5]>,
}

pub const ORAN_BASLIKLARI: [&str; 7] = ["Sürüm", "Dosya", "A %", "T %", "G %", "C %", "GC %"];
pub const SAYI_BASLIKLARI: [&str; 5] = ["Sürüm", "Dizi", "Kesin baz (A+T+G+C)", "N", "Diğer"];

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
            ]
        })
        .collect();
    Tablolar { oranlar, sayilar }
}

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
    y.yazi(
        SOL,
        92.0,
        10.0,
        false,
        "hg18 · hg19 · hg38 — dosyadaki bütün diziler sayıldı.",
    );
    y.yazi(
        SOL,
        106.0,
        10.0,
        false,
        "Oranların paydası A+T+G+C; N ve diğer belirsizlik kodları paydaya girmez, ayrı sayılır.",
    );

    let oran_x = [SOL, 95.0, 260.0, 317.0, 374.0, 431.0, 488.0];
    y.tablo(
        140.0,
        &oran_x,
        &ORAN_BASLIKLARI,
        t.oranlar.iter().map(|r| r.as_slice()),
    );

    let sayi_x = [SOL, 95.0, 160.0, 330.0, 430.0];
    y.tablo(
        250.0,
        &sayi_x,
        &SAYI_BASLIKLARI,
        t.sayilar.iter().map(|r| r.as_slice()),
    );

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
            yuzdeler: sayim.yuzdeler().unwrap(),
            gc: sayim.gc().unwrap(),
        }
    }

    fn model() -> Karsilastirma {
        Karsilastirma {
            genomlar: [
                genom("hg18", 3, 3, 4, 4),
                genom("hg19", 4, 1, 1, 2),
                genom("hg38", 1, 1, 4, 4),
            ],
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

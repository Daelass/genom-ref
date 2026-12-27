//! Kromozom sayfaları (spec 0005): sayfa modeli, eksen, biçim ve şekil listesi.
//!
//! Hesap yapmaz: oranlar ve fark `karsilastirma`'dan hazır gelir (mimari kural 2, plan round 1 M-4); burada yalnız
//! biçim ve düzen vardır. Şekil listesi PDF'ten bağımsızdır, testler onun üzerinde çalışır.

use crate::karsilastirma::{KROMOZOMLAR, Kapsam, Karsilastirma, Oran};

/// Sürüm renkleri (sRGB): hg18 mavi, hg19 turuncu, hg38 yeşil — legacy'nin renk körlüğü açısından sınanmış üçlüsü (R-6).
pub const SURUM_RENK: [(u8, u8, u8); 3] =
    [(0x25, 0x7d, 0xe0), (0xf4, 0x72, 0x30), (0x00, 0xb8, 0x94)];

// Düzen sabitleri, punto (plan R6, A-3, A-5). A4 dikey: 595 × 842.
pub const SOL: f32 = 50.0;
pub const BASLIK_Y: f32 = 62.0;
pub const BASLIK_BOY: f32 = 15.0;
pub const NOT_Y: [f32; 2] = [80.0, 92.0];
pub const SUTUN_BASLIK_Y: f32 = 118.0;
pub const SATIR_UST: f32 = 150.0;
pub const SATIR_ADIM: f32 = 25.0;
pub const TABLO_BOY: f32 = 9.0;
pub const IZGARA_UST: f32 = 138.0;
pub const IZGARA_ALT: f32 = 762.0;
pub const EKSEN_ETIKET_Y: f32 = 778.0;
pub const EKSEN_BOY: f32 = 8.0;
pub const CIZIM_SOL: f32 = 78.0;
pub const CIZIM_SAG: f32 = 320.0;
pub const YARICAP: f32 = 3.0;
/// Sürüm başına dikey kayma: hg18 üstte, hg38 altta (R-4).
pub const KAYMA: [f32; 3] = [-6.0, 0.0, 6.0];
/// Tablo sütunlarının sağ kenarları: hg18, hg19, hg38, hg38 − hg18 (A-3, A-7: 4 pt sütun boşluğuyla).
pub const SUTUN_SAG: [f32; 4] = [370.0, 430.0, 485.0, 545.0];
/// Tablonun sol sınırı: çizim alanından sonra.
pub const TABLO_SOL: f32 = 330.0;
// Noktalar tabloya taşmaz, satırlar alt bilgiye inmez (derleme anında; R-8).
const _: () = assert!(CIZIM_SAG + YARICAP < TABLO_SOL);
const _: () = assert!(EKSEN_ETIKET_Y < 805.0 - 10.0);
pub const SUTUN_BASLIKLARI: [&str; 4] = ["hg18", "hg19", "hg38", "hg38 − hg18"];

pub const NOT_SIRA: &str = "Her satırda üstten alta hg18, hg19, hg38. Eksen sıfırdan başlamaz.";
pub const NOT_TUM: &str =
    "Kromozom olmayan diziler bu sayfada gösterilmez; toplamları 1. sayfadadır.";

/// İzinli eksen adımları, yüzde (R-5): 1'in altında en çok iki ondalık, 1 ve üstünde ondalıksız.
pub const ADIMLAR: [f64; 14] = [
    0.01, 0.02, 0.05, 0.1, 0.2, 0.25, 0.5, 1.0, 2.0, 5.0, 10.0, 20.0, 25.0, 50.0,
];

/// Türkçe ondalık, iki basamak: `41,23` (R-4).
pub fn yuzde2(v: f64) -> String {
    format!("{v:.2}").replace('.', ",")
}

/// hg38 − hg18 farkı (yüzde puan): `+0,05`, `−0,12` (U+2212), yuvarlanınca sıfırsa `0,00`, yoksa `yok` (R-4).
pub fn fark_metni(fark: Option<f64>) -> String {
    let Some(f) = fark else {
        return "yok".into();
    };
    let mutlak = yuzde2(f.abs());
    if mutlak == "0,00" {
        mutlak
    } else if f > 0.0 {
        format!("+{mutlak}")
    } else {
        format!("\u{2212}{mutlak}")
    }
}

/// Yatay eksen: sınırlar `adim`'ın tam katlarıdır (`alt_k × adim` … `ust_k × adim`; plan R1).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Eksen {
    pub alt_k: i64,
    pub ust_k: i64,
    pub adim: f64,
}

impl Eksen {
    pub fn alt(&self) -> f64 {
        self.alt_k as f64 * self.adim
    }

    pub fn ust(&self) -> f64 {
        self.ust_k as f64 * self.adim
    }

    /// Değerin çizim alanındaki yatay konumu.
    pub fn x(&self, v: f64) -> f32 {
        let oran = (v - self.alt()) / (self.ust() - self.alt());
        CIZIM_SOL + (oran as f32) * (CIZIM_SAG - CIZIM_SOL)
    }

    /// `k`. çizginin etiketi: adım < 1 → iki ondalık, değilse ondalıksız (R-5, G-2).
    pub fn etiket(&self, k: i64) -> String {
        let v = k as f64 * self.adim;
        if self.adim < 1.0 {
            yuzde2(v)
        } else {
            format!("{v:.0}")
        }
    }
}

/// Sayfanın değerlerinden ekseni kurar (R-5; plan R1, R2, A-1, A-2).
pub fn eksen(degerler: &[f64]) -> Eksen {
    let Some(lo) = degerler.iter().copied().reduce(f64::min) else {
        return Eksen {
            alt_k: 0,
            ust_k: 5,
            adim: 20.0,
        };
    };
    let hi = degerler.iter().copied().fold(lo, f64::max);
    if hi == lo {
        // Bütün değerler eşit: değeri içeren tek bir adım (R-5'in sınır vakası).
        let alt = (lo.floor() as i64).min(99);
        return Eksen {
            alt_k: alt,
            ust_k: alt + 1,
            adim: 1.0,
        };
    }
    let hedef = (hi - lo) / 5.0;
    let adim = ADIMLAR
        .iter()
        .copied()
        .find(|&a| a >= hedef)
        .unwrap_or(50.0);
    let en_cok = (100.0 / adim).round() as i64;
    let mut alt_k = ((lo / adim + 1e-9).floor() as i64).max(0);
    let mut ust_k = ((hi / adim - 1e-9).ceil() as i64).min(en_cok);
    if ust_k <= alt_k {
        ust_k = alt_k + 1;
    }
    // En az 3 aralık: iki yana birer adım; [0, 100] dışına taşan adım karşı tarafa eklenir (A-1, A-2).
    while ust_k - alt_k < 3 {
        let mut eklenen = 0;
        if alt_k > 0 {
            alt_k -= 1;
            eklenen += 1;
        }
        if ust_k < en_cok {
            ust_k += 1;
            eklenen += 1;
        }
        if eklenen == 0 {
            break;
        }
    }
    Eksen { alt_k, ust_k, adim }
}

/// Bir kromozom satırı: ad, üç sürümün değeri (yuvarlanmamış) ve tablo hücreleri.
#[derive(Debug, Clone, PartialEq)]
pub struct Satir {
    pub ad: &'static str,
    pub degerler: [Option<f64>; 3],
    pub hucreler: [String; 4],
}

#[derive(Debug, Clone, PartialEq)]
pub struct Sayfa {
    pub baslik: String,
    pub notlar: Vec<&'static str>,
    pub eksen: Eksen,
    pub satirlar: Vec<Satir>,
}

/// Bir oranın kromozom sayfası: 25 satır, `KROMOZOMLAR` sırasıyla (R-2…R-6).
pub fn sayfa(k: &Karsilastirma, oran: Oran) -> Sayfa {
    let satirlar: Vec<Satir> = KROMOZOMLAR
        .iter()
        .enumerate()
        .map(|(i, &ad)| {
            let degerler = k
                .genomlar
                .each_ref()
                .map(|g| g.kromozom_oranlari[i].map(|o| o[oran.sira()]));
            let [a, b, c] = degerler.map(|d| d.map_or("yok".into(), yuzde2));
            Satir {
                ad,
                degerler,
                hucreler: [a, b, c, fark_metni(k.kromozom_farki(i, oran))],
            }
        })
        .collect();
    let hepsi: Vec<f64> = satirlar
        .iter()
        .flat_map(|s| s.degerler.iter().flatten().copied())
        .collect();
    let mut notlar = vec![NOT_SIRA];
    if k.kapsam == Kapsam::Tum {
        notlar.push(NOT_TUM);
    }
    Sayfa {
        baslik: format!("Kromozomlara göre {} oranı (%)", oran.ad()),
        notlar,
        eksen: eksen(&hepsi),
        satirlar,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hiza {
    Sol,
    Orta,
    Sag,
}

/// Çizilecek şekiller; `y` metinde taban çizgisi, noktada merkezdir.
#[derive(Debug, Clone, PartialEq)]
pub enum Sekil {
    Yazi {
        x: f32,
        y: f32,
        boy: f32,
        kalin: bool,
        hiza: Hiza,
        metin: String,
    },
    /// Sürüm noktası (dolu daire, `YARICAP`).
    Nokta { x: f32, y: f32, surum: usize },
    /// Gösterge karesi (8 × 8, sol üst köşe).
    Kare { x: f32, y: f32, surum: usize },
    /// Dolu çubuk (genel sayfa, spec 0006): `y` üst kenar, `en > 0`, `boy ≥ 0` (plan 0006 A-1).
    Cubuk {
        x: f32,
        y: f32,
        en: f32,
        boy: f32,
        surum: usize,
    },
    /// Gri çizgi; `ton` 0 siyah … 255 beyaz.
    Cizgi {
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
        kalinlik: f32,
        ton: u8,
    },
}

/// Satır `i`'nin metin taban çizgisi.
pub fn satir_y(i: usize) -> f32 {
    SATIR_UST + SATIR_ADIM * i as f32
}

/// Satırın nokta merkezi (metnin orta yüksekliği).
pub fn satir_merkez(i: usize) -> f32 {
    satir_y(i) - 3.0
}

fn yazi(x: f32, y: f32, boy: f32, kalin: bool, hiza: Hiza, metin: impl Into<String>) -> Sekil {
    Sekil::Yazi {
        x,
        y,
        boy,
        kalin,
        hiza,
        metin: metin.into(),
    }
}

/// Sayfanın şekil listesi; sıra çizim sırasıdır (ızgara, aralık çizgileri, noktalar, metin).
pub fn cizim(s: &Sayfa) -> Vec<Sekil> {
    let mut v = vec![yazi(SOL, BASLIK_Y, BASLIK_BOY, true, Hiza::Sol, &s.baslik)];
    for (y, n) in NOT_Y.iter().zip(&s.notlar) {
        v.push(yazi(SOL, *y, TABLO_BOY, false, Hiza::Sol, *n));
    }
    // Sütun başlıkları ve gösterge: her sürüm sütununun başlığının solunda kendi renginde bir kare.
    v.push(yazi(SOL, SUTUN_BASLIK_Y, TABLO_BOY, true, Hiza::Sol, "Kr."));
    for (j, b) in SUTUN_BASLIKLARI.iter().enumerate() {
        v.push(yazi(
            SUTUN_SAG[j],
            SUTUN_BASLIK_Y,
            TABLO_BOY,
            true,
            Hiza::Sag,
            *b,
        ));
        if j < 3 {
            v.push(Sekil::Kare {
                x: SUTUN_SAG[j] - 34.0,
                y: SUTUN_BASLIK_Y - 7.5,
                surum: j,
            });
        }
    }
    let e = s.eksen;
    for k in e.alt_k..=e.ust_k {
        let x = e.x(k as f64 * e.adim);
        v.push(Sekil::Cizgi {
            x1: x,
            y1: IZGARA_UST,
            x2: x,
            y2: IZGARA_ALT,
            kalinlik: 0.5,
            ton: 220,
        });
        v.push(yazi(
            x,
            EKSEN_ETIKET_Y,
            EKSEN_BOY,
            false,
            Hiza::Orta,
            e.etiket(k),
        ));
    }
    for (i, satir) in s.satirlar.iter().enumerate() {
        let var: Vec<f64> = satir.degerler.iter().flatten().copied().collect();
        if var.len() >= 2 {
            let (lo, hi) = var
                .iter()
                .fold((f64::MAX, f64::MIN), |(a, b), &d| (a.min(d), b.max(d)));
            v.push(Sekil::Cizgi {
                x1: e.x(lo),
                y1: satir_merkez(i),
                x2: e.x(hi),
                y2: satir_merkez(i),
                kalinlik: 0.8,
                ton: 160,
            });
        }
    }
    for (i, satir) in s.satirlar.iter().enumerate() {
        for (surum, d) in satir.degerler.iter().enumerate() {
            if let Some(d) = d {
                v.push(Sekil::Nokta {
                    x: e.x(*d),
                    y: satir_merkez(i) + KAYMA[surum],
                    surum,
                });
            }
        }
    }
    for (i, satir) in s.satirlar.iter().enumerate() {
        v.push(yazi(SOL, satir_y(i), TABLO_BOY, false, Hiza::Sol, satir.ad));
        for (j, h) in satir.hucreler.iter().enumerate() {
            v.push(yazi(
                SUTUN_SAG[j],
                satir_y(i),
                TABLO_BOY,
                false,
                Hiza::Sag,
                h,
            ));
        }
    }
    v
}

#[cfg(test)]
mod testler {
    use super::*;
    use crate::karsilastirma::{Genom, ORANLAR};
    use crate::rapor::{KALIN, NORMAL};
    use crate::sayim::{Dizi, Sayim};

    fn dizi(ad: &str, a: u64, t: u64, g: u64, c: u64, n: u64) -> Dizi {
        Dizi {
            ad: ad.into(),
            sayim: Sayim {
                a,
                t,
                g,
                c,
                n,
                diger: 0,
            },
        }
    }

    /// hg18: chr1 (A1 T1 G1 C1), chr2 (A3 C1), chrY yalnız N; hg19: chr1 (A2 G2); hg38: chr1 (G3 C1), chr2 (A1 T1).
    fn model(kapsam: Kapsam) -> Karsilastirma {
        let g = |s, d: &[Dizi]| Genom::olustur(s, "x.fa".into(), "x.fa", d, kapsam).unwrap();
        Karsilastirma {
            genomlar: [
                g(
                    "hg18",
                    &[
                        dizi("chr1", 1, 1, 1, 1, 0),
                        dizi("chr2", 3, 0, 0, 1, 0),
                        dizi("chrY", 0, 0, 0, 0, 4),
                    ],
                ),
                g("hg19", &[dizi("1", 2, 0, 2, 0, 0)]),
                g(
                    "hg38",
                    &[
                        dizi("NC_000001.11", 0, 0, 3, 1, 0),
                        dizi("chr2", 1, 1, 0, 0, 0),
                    ],
                ),
            ],
            kapsam,
        }
    }

    fn noktalar(c: &[Sekil]) -> Vec<(f32, f32, usize)> {
        c.iter()
            .filter_map(|s| match s {
                Sekil::Nokta { x, y, surum } => Some((*x, *y, *surum)),
                _ => None,
            })
            .collect()
    }

    fn satir_noktalari(c: &[Sekil], i: usize) -> Vec<(f32, usize)> {
        let m = satir_merkez(i);
        noktalar(c)
            .into_iter()
            .filter(|(_, y, _)| (y - m).abs() <= 6.5)
            .map(|(x, _, s)| (x, s))
            .collect()
    }

    fn araliklar(c: &[Sekil]) -> Vec<(f32, f32, f32)> {
        c.iter()
            .filter_map(|s| match s {
                Sekil::Cizgi { x1, y1, x2, y2, .. } if y1 == y2 => Some((*x1, *x2, *y1)),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn sayfa_satirlari_sirali() {
        let k = model(Kapsam::Ana);
        let s = sayfa(&k, Oran::A);
        let adlar: Vec<_> = s.satirlar.iter().map(|r| r.ad).collect();
        assert_eq!(adlar, KROMOZOMLAR);
        assert_eq!(s.baslik, "Kromozomlara göre A oranı (%)");
        assert_eq!(
            s.satirlar[0].hucreler,
            ["25,00", "50,00", "0,00", "\u{2212}25,00"]
        );
        assert_eq!(
            s.satirlar[1].hucreler,
            ["75,00", "yok", "50,00", "\u{2212}25,00"]
        );
        let gc = sayfa(&k, Oran::Gc);
        assert_eq!(gc.baslik, "Kromozomlara göre GC oranı (%)");
        assert_eq!(
            gc.satirlar[0].hucreler,
            ["50,00", "50,00", "100,00", "+50,00"]
        );
        let basliklar: Vec<_> = ORANLAR.iter().map(|&o| sayfa(&k, o).baslik).collect();
        assert_eq!(
            basliklar,
            ["A", "T", "G", "C", "GC"].map(|o| format!("Kromozomlara göre {o} oranı (%)"))
        );
    }

    #[test]
    fn fark_metni_isaret_ve_yuvarlama() {
        assert_eq!(fark_metni(Some(0.05)), "+0,05");
        assert_eq!(fark_metni(Some(-0.12)), "\u{2212}0,12");
        assert_eq!(fark_metni(Some(0.0)), "0,00");
        assert_eq!(
            fark_metni(Some(-0.004)),
            "0,00",
            "yuvarlanınca sıfır: işaretsiz"
        );
        assert_eq!(fark_metni(Some(0.004)), "0,00");
        assert_eq!(fark_metni(Some(-100.0)), "\u{2212}100,00");
        assert_eq!(fark_metni(None), "yok");
        // Yuvarlanmamış farktan: 10,016 − 10,004 = 0,012 → "+0,01"; yuvarlanmışların farkı 10,02 − 10,00 = 0,02 olurdu.
        let (hg18, hg38) = (10.004_f64, 10.016_f64);
        assert_eq!(
            (yuzde2(hg18), yuzde2(hg38)),
            ("10,00".into(), "10,02".into())
        );
        assert_eq!(fark_metni(Some(hg38 - hg18)), "+0,01");
    }

    #[test]
    fn yok_hucre_nokta_ve_aralik() {
        let k = model(Kapsam::Ana);
        let s = sayfa(&k, Oran::A);
        let c = cizim(&s);
        // chr2: hg19'da yok → hücre `yok`, hg19 noktası yok, fark var (hg18 ve hg38 var).
        assert_eq!(s.satirlar[1].hucreler[1], "yok");
        let surumler: Vec<_> = satir_noktalari(&c, 1).iter().map(|p| p.1).collect();
        assert_eq!(surumler, [0, 2]);
        // chrY: hg18'de yalnız N (A+T+G+C = 0), diğerlerinde yok → hepsi `yok`, nokta yok, aralık yok.
        assert_eq!(s.satirlar[23].hucreler, ["yok", "yok", "yok", "yok"]);
        assert!(satir_noktalari(&c, 23).is_empty());
        // Tek değerli satır (chrX yok; tek değer için hg19-yalnız bir model): aralık çizgisi çizilmez.
        let mut tek = s.clone();
        tek.satirlar[5].degerler = [None, Some(40.0), None];
        let c = cizim(&tek);
        assert!(
            araliklar(&c)
                .iter()
                .all(|a| (a.2 - satir_merkez(5)).abs() > 0.1)
        );
        assert_eq!(satir_noktalari(&c, 5).len(), 1);
        // İki ve üç değerli satırlarda aralık en küçükten en büyüğe.
        let a0: Vec<_> = araliklar(&cizim(&s))
            .into_iter()
            .filter(|a| (a.2 - satir_merkez(0)).abs() < 0.1)
            .collect();
        assert_eq!(a0.len(), 1);
        assert_eq!((a0[0].0, a0[0].1), (s.eksen.x(0.0), s.eksen.x(50.0)));
    }

    #[test]
    fn eksen_adimlari() {
        let tipik: [&[f64]; 4] = [
            &[38.5, 41.2, 45.9, 40.0],
            &[19.3, 21.0, 20.1],
            &[29.0, 31.5, 28.2, 30.0, 33.3],
            &[40.0, 40.745],
        ];
        for d in tipik {
            let e = eksen(d);
            assert!(ADIMLAR.contains(&e.adim), "{d:?}: {}", e.adim);
            let n = e.ust_k - e.alt_k;
            assert!((3..=8).contains(&n), "{d:?}: {n} aralık");
            for v in d {
                assert!(
                    e.alt() <= *v + 1e-9 && *v <= e.ust() + 1e-9,
                    "{v} dışarıda {e:?}"
                );
            }
        }
        // Eşik: aralık/5 = 0,149 → adım 0,2 (0,1 değil; en küçük ≥ değer, A-1/L-1).
        assert_eq!(eksen(&[40.0, 40.745]).adim, 0.2);
        // Kümedeki her adımda etiketler birbirinden farklı ve tam değerdir (R-5, G-2).
        for adim in ADIMLAR {
            let e = Eksen {
                alt_k: 0,
                ust_k: (100.0 / adim).round() as i64,
                adim,
            };
            let etiketler: Vec<String> = (e.alt_k..=e.ust_k).map(|k| e.etiket(k)).collect();
            let mut tekil = etiketler.clone();
            tekil.dedup();
            assert_eq!(tekil.len(), etiketler.len(), "adım {adim}");
            for (k, t) in (e.alt_k..).zip(&etiketler) {
                let v: f64 = t.replace(',', ".").parse().unwrap();
                assert!((v - k as f64 * adim).abs() < 1e-9, "adım {adim}: {t}");
                assert_eq!(t.contains(','), adim < 1.0, "adım {adim}: {t}");
            }
        }
    }

    #[test]
    fn eksen_sinir_vakalari() {
        let aralik_sayisi = |d: &[f64]| {
            let e = eksen(d);
            for v in d {
                assert!(
                    e.alt() <= *v + 1e-9 && *v <= e.ust() + 1e-9,
                    "{v} dışarıda {e:?}"
                );
            }
            assert!(e.alt() >= 0.0 && e.ust() <= 100.0 + 1e-9, "{e:?}");
            e.ust_k - e.alt_k
        };
        // Hiç değer yok: %0–100, adım 20.
        let bos = eksen(&[]);
        assert_eq!((bos.alt(), bos.ust(), bos.adim), (0.0, 100.0, 20.0));
        // Bütün değerler eşit: tek adım; 100'de [99, 100].
        let e = eksen(&[41.3, 41.3]);
        assert_eq!((e.alt(), e.ust()), (41.0, 42.0));
        let e = eksen(&[100.0]);
        assert_eq!((e.alt(), e.ust()), (99.0, 100.0));
        // Çok küçük aralık ve kayan nokta (A-1): en az 3 aralık.
        assert!(aralik_sayisi(&[41.0, 41.001]) >= 3);
        assert!(aralik_sayisi(&[41.0, 41.1]) >= 3);
        assert!(aralik_sayisi(&[410.0 / 1000.0 * 100.0, 411.0 / 1000.0 * 100.0]) >= 3);
        // %0 ve %100 kenarı (A-2): kırpılan adım karşı tarafa.
        assert_eq!(aralik_sayisi(&[0.0, 0.004]), 3);
        assert_eq!(aralik_sayisi(&[99.996, 100.0]), 3);
        assert!(aralik_sayisi(&[0.0, 100.0]) <= 8);
        assert!(aralik_sayisi(&[0.0, 0.5, 99.5, 100.0]) >= 3);
    }

    #[test]
    fn nokta_konumu_ve_surum_sirasi() {
        let k = model(Kapsam::Ana);
        let s = sayfa(&k, Oran::A);
        let c = cizim(&s);
        let e = s.eksen;
        // chr1: hg18 25, hg19 50, hg38 0 — x değere göre, y sürüm sırasıyla üstten alta.
        let p = satir_noktalari(&c, 0);
        assert_eq!(p.len(), 3);
        let beklenen = [25.0, 50.0, 0.0];
        for (x, surum) in &p {
            assert!((x - e.x(beklenen[*surum])).abs() < 1e-4);
        }
        let ys: Vec<f32> = noktalar(&c)
            .into_iter()
            .filter(|(_, y, _)| (y - satir_merkez(0)).abs() <= 6.5)
            .map(|(_, y, _)| y)
            .collect();
        assert!(
            ys[0] < ys[1] && ys[1] < ys[2],
            "hg18 üstte, hg38 altta: {ys:?}"
        );
        // Eksen eşlemesi: alt sınır çizim alanının solu, üst sınır sağı.
        assert_eq!(e.x(e.alt()), CIZIM_SOL);
        assert!((e.x(e.ust()) - CIZIM_SAG).abs() < 1e-4);
    }

    #[test]
    fn gosterge_renkleri() {
        let c = cizim(&sayfa(&model(Kapsam::Ana), Oran::Gc));
        let kareler: Vec<_> = c
            .iter()
            .filter_map(|s| match s {
                Sekil::Kare { x, surum, .. } => Some((*x, *surum)),
                _ => None,
            })
            .collect();
        assert_eq!(kareler.iter().map(|k| k.1).collect::<Vec<_>>(), [0, 1, 2]);
        for (x, surum) in kareler {
            // Kare kendi sürüm başlığının solunda ve o sütunun içinde.
            let w = genislik(KALIN, SUTUN_BASLIKLARI[surum], TABLO_BOY);
            assert!(
                x + 8.0 < SUTUN_SAG[surum] - w,
                "kare başlığa biniyor: {surum}"
            );
            assert!(
                x > SUTUN_SAG
                    .get(surum.wrapping_sub(1))
                    .copied()
                    .unwrap_or(TABLO_SOL)
            );
        }
        assert_eq!(
            SURUM_RENK,
            [(0x25, 0x7d, 0xe0), (0xf4, 0x72, 0x30), (0x00, 0xb8, 0x94)]
        );
    }

    fn genislik(font: &[u8], m: &str, boy: f32) -> f32 {
        super::super::olcu::genislik(font, m, boy).unwrap()
    }

    #[test]
    fn en_kotu_metinler_sigar() {
        // Her tablo sütununda: kalın başlık ve en geniş değerler, önceki sütundan 4 pt boşlukla sığar (R-8).
        let degerler = [
            "100,00",
            "88,88",
            "yok",
            "\u{2212}100,00",
            "+100,00",
            "\u{2212}88,88",
        ];
        for j in 0..4 {
            let sol = if j == 0 {
                TABLO_SOL
            } else {
                SUTUN_SAG[j - 1] + 4.0
            };
            let en = SUTUN_SAG[j] - sol;
            let w = degerler
                .iter()
                .map(|d| genislik(NORMAL, d, TABLO_BOY))
                .fold(genislik(KALIN, SUTUN_BASLIKLARI[j], TABLO_BOY), f32::max);
            assert!(w <= en, "sütun {j}: {w} > {en}");
        }
        // Satır etiketleri çizim alanından önce biter; başlık ve notlar sayfa kenarına sığar.
        for ad in KROMOZOMLAR {
            assert!(
                SOL + genislik(NORMAL, ad, TABLO_BOY) < CIZIM_SOL - YARICAP - 2.0,
                "{ad}"
            );
        }
        assert!(SOL + genislik(NORMAL, "Kr.", TABLO_BOY) < CIZIM_SOL);
        for o in ORANLAR {
            let b = format!("Kromozomlara göre {} oranı (%)", o.ad());
            assert!(SOL + genislik(KALIN, &b, BASLIK_BOY) <= SUTUN_SAG[3]);
        }
        for n in [NOT_SIRA, NOT_TUM] {
            assert!(SOL + genislik(NORMAL, n, TABLO_BOY) <= SUTUN_SAG[3], "{n}");
        }
        // Eksen etiketleri (y 778, satırların altında): en genişi kenar çizgilerinde de sayfa içinde kalır.
        let w = genislik(NORMAL, "100,00", EKSEN_BOY);
        assert!(CIZIM_SOL - w / 2.0 >= SOL && CIZIM_SAG + w / 2.0 <= SUTUN_SAG[0]);
        // Bağımsız üst sınır (plan R5): en geniş rakam × karakter sayısı.
        let en_genis_rakam = "0123456789"
            .chars()
            .map(|c| genislik(NORMAL, &c.to_string(), TABLO_BOY))
            .fold(0.0, f32::max);
        let isaret = genislik(NORMAL, "\u{2212}", TABLO_BOY).max(genislik(NORMAL, "+", TABLO_BOY));
        let virgul = genislik(NORMAL, ",", TABLO_BOY);
        assert!(isaret + 5.0 * en_genis_rakam + virgul <= SUTUN_SAG[3] - SUTUN_SAG[2] - 4.0);
    }

    #[test]
    fn cizim_alan_icinde() {
        for kapsam in [Kapsam::Ana, Kapsam::Tum] {
            let k = model(kapsam);
            for o in ORANLAR {
                for s in cizim(&sayfa(&k, o)) {
                    match s {
                        Sekil::Nokta { x, y, .. } => {
                            assert!(
                                x - YARICAP >= CIZIM_SOL - YARICAP
                                    && x + YARICAP <= CIZIM_SAG + YARICAP
                            );
                            assert!(x + YARICAP < TABLO_SOL);
                            assert!(y - YARICAP >= IZGARA_UST && y + YARICAP <= IZGARA_ALT);
                        }
                        Sekil::Cizgi { x1, x2, y1, y2, .. } => {
                            for x in [x1, x2] {
                                assert!((CIZIM_SOL..=CIZIM_SAG + 1e-3).contains(&x), "{x}");
                            }
                            for y in [y1, y2] {
                                assert!((IZGARA_UST..=IZGARA_ALT).contains(&y));
                            }
                        }
                        Sekil::Yazi { y, .. } => assert!(y < 790.0, "alt bilginin üstünde"),
                        Sekil::Kare { .. } => {}
                        Sekil::Cubuk { .. } => panic!("kromozom sayfasında çubuk yok"),
                    }
                }
            }
        }
        // 25. satır alt bilginin (805) ve eksen etiketlerinin üstünde biter.
        assert!(satir_y(24) + 3.0 < IZGARA_ALT && IZGARA_ALT < EKSEN_ETIKET_Y - EKSEN_BOY);
    }

    #[test]
    fn tum_dizilerde_not() {
        assert_eq!(sayfa(&model(Kapsam::Ana), Oran::A).notlar, [NOT_SIRA]);
        assert_eq!(
            sayfa(&model(Kapsam::Tum), Oran::A).notlar,
            [NOT_SIRA, NOT_TUM]
        );
    }
}

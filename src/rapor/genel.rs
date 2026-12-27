//! Genel grafikler sayfası (spec 0006): baz oranları ve hg18'e göre değişim, şekil listesi olarak.
//!
//! Hesap yapmaz: oranlar `Genom::oranlar`'dan, değişim `Karsilastirma::degisim`'den hazır gelir (mimari kural 2);
//! burada yalnız biçim, eksen ve yerleşim vardır.

use super::kromozom::{ADIMLAR, Eksen, Hiza, Sekil};
use super::{NORMAL, kapsam_metni, olcu};
use crate::karsilastirma::{Karsilastirma, ORANLAR, SURUMLER};

// Düzen sabitleri, punto (plan R4, A-3). A4 dikey: 595 × 842.
pub const SOL: f32 = 50.0;
pub const SAG: f32 = 545.0;
pub const BASLIK: &str = "Genel grafikler";
pub const BASLIK_Y: f32 = 62.0;
pub const BASLIK_BOY: f32 = 15.0;
pub const KAPSAM_Y: f32 = 80.0;
pub const NOT_Y: f32 = 92.0;
pub const METIN_BOY: f32 = 9.0;
pub const NOT: &str =
    "Değişim = sürümün oranı − hg18'in oranı (yüzde puan). Kesin değerler 1. sayfadadır.";

pub const G1_BASLIK: &str = "Baz oranları (%)";
pub const G2_BASLIK: &str = "hg18'e göre değişim (yüzde puan)";
pub const GRAFIK_BASLIK_BOY: f32 = 11.0;
pub const G1_BASLIK_Y: f32 = 128.0;
pub const G1_UST: f32 = 175.0;
pub const G1_SIFIR: f32 = 400.0;
pub const G1_HARF_Y: f32 = 416.0;
pub const G2_BASLIK_Y: f32 = 452.0;
pub const G2_UST: f32 = 499.0;
pub const G2_ALT: f32 = 732.0;
pub const G2_HARF_Y: f32 = 786.0;
pub const HARF_BOY: f32 = 10.0;

pub const CIZIM_SOL: f32 = 90.0;
pub const CIZIM_SAG: f32 = 545.0;
pub const GRUP_EN: f32 = 91.0;
pub const EKSEN_X: f32 = 84.0;
pub const EKSEN_BOY: f32 = 8.0;
pub const DEGER_BOY: f32 = 7.0;
/// Etiketin bir seviye kaydırılması (plan round 1 M-4, L-1: yer açılana kadar).
pub const SATIR: f32 = 8.0;
/// Etiket ile çubuk ucu arasındaki boşluk.
pub const ETIKET_ARA: f32 = 2.0;
pub const CUBUK_EN: f32 = 18.0;
/// Grafik 1'de sürüm başına çubuk merkezinin grup ortasına uzaklığı (hg18, hg19, hg38).
pub const G1_KAYMA: [f32; 3] = [-24.0, 0.0, 24.0];
/// Grafik 2'de hg19 ve hg38 çubuklarının kayması.
pub const G2_KAYMA: [f32; 2] = [-14.0, 14.0];

/// LiberationSans `hhea` yükselme ve inme oranları: metin kutusunun dikey sınırları.
pub const YUKSELME: f32 = 0.905;
pub const INME: f32 = 0.212;

/// Grafik 1'in adımları (R-3): basamaksız etiketler.
pub const ORAN_ADIMLARI: [f64; 7] = [1.0, 2.0, 5.0, 10.0, 20.0, 25.0, 50.0];

/// Grafik 2'nin adımları (R-4): 0005 kümesinin başına 0,001 · 0,002 · 0,005.
pub fn degisim_adimlari() -> impl Iterator<Item = f64> {
    [0.001, 0.002, 0.005].into_iter().chain(ADIMLAR)
}

/// R-8 küçük değer kuralı, işaretsiz: 2 basamak; 2 basamakta `0,00` olan sıfır olmayan değer, değerin ilk anlamlı
/// basamağına kadar (`|v| · 10^d ≥ 1` olan en küçük `d ≥ 3`) yazılır ve o basamağa yuvarlanır. Üst sınır yoktur.
pub fn kucuk_deger(v: f64) -> String {
    let m = v.abs();
    if m == 0.0 {
        return "0,00".into();
    }
    let iki = format!("{m:.2}");
    let metin = if iki != "0.00" {
        iki
    } else {
        let mut d = 3usize;
        while m * 10f64.powi(d as i32) < 1.0 - 1e-9 {
            d += 1;
        }
        format!("{m:.d$}")
    };
    metin.replace('.', ",")
}

/// İşaretli R-8 biçimi: `+0,05`, `−0,0005` (U+2212); tam sıfır (−0,0 dahil) `0,00`.
pub fn isaretli(v: f64) -> String {
    if v == 0.0 {
        return "0,00".into();
    }
    let isaret = if v > 0.0 { "+" } else { "\u{2212}" };
    format!("{isaret}{}", kucuk_deger(v))
}

/// Grafik 1'in ekseni: 0'dan başlar, üst sınır en büyük değeri içeren en küçük adım katı; 3–8 aralık, ≤ %100 (R-3).
pub fn oran_ekseni(en_buyuk: f64) -> Eksen {
    let adim = ORAN_ADIMLARI
        .iter()
        .copied()
        .find(|&a| a >= en_buyuk / 5.0)
        .unwrap_or(50.0);
    let en_cok = (100.0 / adim).round() as i64;
    let ust_k = ((en_buyuk / adim - 1e-9).ceil() as i64).max(3).min(en_cok);
    Eksen {
        alt_k: 0,
        ust_k,
        adim,
    }
}

/// Grafik 2'nin ekseni: sıfırı ve bütün farkları içerir, sınırlar adım katı, 3–8 aralık, ±100 (R-4).
pub fn degisim_ekseni(farklar: &[f64]) -> Eksen {
    let lo = farklar.iter().copied().fold(0.0, f64::min);
    let hi = farklar.iter().copied().fold(0.0, f64::max);
    if lo == 0.0 && hi == 0.0 {
        return Eksen {
            alt_k: -2,
            ust_k: 2,
            adim: 0.01,
        };
    }
    let hedef = (hi - lo) / 5.0;
    let adim = degisim_adimlari().find(|&a| a >= hedef).unwrap_or(50.0);
    let en_cok = (100.0 / adim).round() as i64;
    let mut alt_k = ((lo / adim + 1e-9).floor() as i64).max(-en_cok);
    let mut ust_k = ((hi / adim - 1e-9).ceil() as i64).min(en_cok);
    // Tolerans işaretli küçük bir farkı sıfır çizgisinde bırakmasın: o tarafta en az bir adım (review L-1).
    if hi > 0.0 {
        ust_k = ust_k.max(1);
    }
    if lo < 0.0 {
        alt_k = alt_k.min(-1);
    }
    // En az 3 aralık: iki yana birer adım; ±100'de kırpılan adım karşı tarafa (0005 A-1, A-2).
    while ust_k - alt_k < 3 {
        let mut eklenen = 0;
        if alt_k > -en_cok {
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

/// Grafik 1 eksen etiketi: basamaksız.
pub fn oran_etiketi(e: &Eksen, k: i64) -> String {
    format!("{:.0}", k as f64 * e.adim)
}

/// Grafik 2 eksen etiketi: işaretli; adım < 0,01 → 3 basamak, < 1 → 2 basamak, değilse basamaksız; sıfır `0`.
pub fn degisim_etiketi(e: &Eksen, k: i64) -> String {
    if k == 0 {
        return "0".into();
    }
    let v = (k as f64 * e.adim).abs();
    let d = if e.adim < 0.01 {
        3
    } else if e.adim < 1.0 {
        2
    } else {
        0
    };
    let m = format!("{v:.d$}").replace('.', ",");
    if k > 0 {
        format!("+{m}")
    } else {
        format!("\u{2212}{m}")
    }
}

/// Sayfa modeli: değerler yuvarlanmamış.
#[derive(Debug, Clone, PartialEq)]
pub struct GenelSayfa {
    pub kapsam: &'static str,
    /// Sürüm başına A, T, G, C, GC (`ORANLAR` sırası).
    pub oranlar: [[f64; 5]; 3],
    /// hg19 − hg18 ve hg38 − hg18.
    pub degisimler: [[f64; 5]; 2],
    pub oran_ekseni: Eksen,
    pub degisim_ekseni: Eksen,
}

impl GenelSayfa {
    pub fn yeni(kapsam: &'static str, oranlar: [[f64; 5]; 3], degisimler: [[f64; 5]; 2]) -> Self {
        let en_buyuk = oranlar.iter().flatten().copied().fold(0.0, f64::max);
        let farklar: Vec<f64> = degisimler.iter().flatten().copied().collect();
        GenelSayfa {
            kapsam,
            oranlar,
            degisimler,
            oran_ekseni: oran_ekseni(en_buyuk),
            degisim_ekseni: degisim_ekseni(&farklar),
        }
    }
}

/// Karşılaştırmadan genel sayfa (R-2): değerler 1. sayfanın genom toplamlarından, aynı kapsamdan.
pub fn sayfa(k: &Karsilastirma) -> GenelSayfa {
    GenelSayfa::yeni(
        kapsam_metni(k.kapsam),
        k.genomlar.each_ref().map(|g| g.oranlar()),
        [1, 2].map(|s| ORANLAR.map(|o| k.degisim(s, o))),
    )
}

/// Metin genişliği; gömülü yazı tipi ölçülemezse (olmaz; test eder) bilerek geniş tahmin.
pub fn en(font: &[u8], m: &str, boy: f32) -> f32 {
    olcu::genislik(font, m, boy).unwrap_or(m.chars().count() as f32 * boy)
}

/// Bir metin kutusu: `[x1, x2] × [y1, y2]`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Kutu {
    pub x1: f32,
    pub x2: f32,
    pub y1: f32,
    pub y2: f32,
}

impl Kutu {
    pub fn metin(x: f32, taban: f32, boy: f32, genislik: f32) -> Kutu {
        Kutu {
            x1: x,
            x2: x + genislik,
            y1: taban - YUKSELME * boy,
            y2: taban + INME * boy,
        }
    }

    pub fn kesisir(&self, o: &Kutu) -> bool {
        self.x1 < o.x2 && o.x1 < self.x2 && self.y1 < o.y2 && o.y1 < self.y2
    }
}

/// Grup `g`'nin orta noktası.
pub fn grup_orta(g: usize) -> f32 {
    CIZIM_SOL + GRUP_EN * (g as f32 + 0.5)
}

/// Değerin dikey konumu: `ust_y` eksen tepesi, `alt_y` eksen dibi.
fn dikey(e: &Eksen, v: f64, ust_y: f32, alt_y: f32) -> f32 {
    let (alt, ust) = (e.alt_k as f64 * e.adim, e.ust_k as f64 * e.adim);
    let oran = ((ust - v) / (ust - alt)) as f32;
    ust_y + oran * (alt_y - ust_y)
}

/// Bir çubuk etiketi: çubuk merkezi, çubuk ucu ve yön.
struct Etiket {
    cx: f32,
    uc: f32,
    yukari: bool,
    metin: String,
}

/// Etiketleri soldan sağa yerleştirir: kutu çizim alanının yatay sınırlarına kırpılır, sonra daha önce konmuş bir
/// kutuya değdiği sürece bir satır dışa kaydırılır (plan, Etiket yerleşimi).
fn yerlestir(etiketler: Vec<Etiket>, v: &mut Vec<Sekil>) {
    let mut konan: Vec<Kutu> = Vec::new();
    for e in etiketler {
        let w = en(NORMAL, &e.metin, DEGER_BOY);
        let x = (e.cx - w / 2.0).max(CIZIM_SOL).min(CIZIM_SAG - w);
        let mut seviye = 0.0;
        let kutu = loop {
            let taban = if e.yukari {
                e.uc - ETIKET_ARA - INME * DEGER_BOY - seviye * SATIR
            } else {
                e.uc + ETIKET_ARA + YUKSELME * DEGER_BOY + seviye * SATIR
            };
            let k = Kutu::metin(x, taban, DEGER_BOY, w);
            if !konan.iter().any(|o| o.kesisir(&k)) {
                break (k, taban);
            }
            seviye += 1.0;
        };
        konan.push(kutu.0);
        v.push(Sekil::Yazi {
            x,
            y: kutu.1,
            boy: DEGER_BOY,
            kalin: false,
            hiza: Hiza::Sol,
            metin: e.metin,
        });
    }
}

/// Başlık satırının sağına sürüm göstergesi (R-5, A-3).
fn gosterge(y: f32, surumler: &[usize], cikti: &mut Vec<Sekil>) {
    // Sağdan sola konumlanır, soldan sağa (sürüm sırasıyla) eklenir.
    let mut v = Vec::new();
    let mut x = SAG;
    for &s in surumler.iter().rev() {
        let ad = SURUMLER[s];
        x -= en(NORMAL, ad, METIN_BOY);
        v.push(Sekil::Yazi {
            x,
            y,
            boy: METIN_BOY,
            kalin: false,
            hiza: Hiza::Sol,
            metin: ad.into(),
        });
        x -= 3.0 + 8.0;
        v.push(Sekil::Kare {
            x,
            y: y - 7.5,
            surum: s,
        });
        x -= 10.0;
    }
    for parca in v.rchunks(2) {
        cikti.extend_from_slice(parca);
    }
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

fn izgara(y: f32, ton: u8, kalinlik: f32) -> Sekil {
    Sekil::Cizgi {
        x1: CIZIM_SOL,
        y1: y,
        x2: CIZIM_SAG,
        y2: y,
        kalinlik,
        ton,
    }
}

/// Dikdörtgen çubuk: `y` üst kenar, `boy ≥ 0` (plan A-1).
fn cubuk(cx: f32, y1: f32, y2: f32, surum: usize) -> Sekil {
    Sekil::Cubuk {
        x: cx - CUBUK_EN / 2.0,
        y: y1.min(y2),
        en: CUBUK_EN,
        boy: (y2 - y1).abs(),
        surum,
    }
}

/// Sayfanın şekil listesi; sıra çizim sırasıdır (başlıklar, ızgara, çubuklar, etiketler).
pub fn cizim(s: &GenelSayfa) -> Vec<Sekil> {
    // Önce başlıklar, not ve göstergeler: PDF metninin okuma sırası sayfanın üstünden başlar.
    let mut v = vec![
        yazi(SOL, BASLIK_Y, BASLIK_BOY, true, Hiza::Sol, BASLIK),
        yazi(SOL, KAPSAM_Y, METIN_BOY, false, Hiza::Sol, s.kapsam),
        yazi(SOL, NOT_Y, METIN_BOY, false, Hiza::Sol, NOT),
        yazi(
            SOL,
            G1_BASLIK_Y,
            GRAFIK_BASLIK_BOY,
            true,
            Hiza::Sol,
            G1_BASLIK,
        ),
    ];
    gosterge(G1_BASLIK_Y, &[0, 1, 2], &mut v);
    v.push(yazi(
        SOL,
        G2_BASLIK_Y,
        GRAFIK_BASLIK_BOY,
        true,
        Hiza::Sol,
        G2_BASLIK,
    ));
    gosterge(G2_BASLIK_Y, &[1, 2], &mut v);
    // Izgaralar ve eksen etiketleri.
    let e1 = s.oran_ekseni;
    for k in e1.alt_k..=e1.ust_k {
        let y = dikey(&e1, k as f64 * e1.adim, G1_UST, G1_SIFIR);
        v.push(if k == 0 {
            izgara(y, 60, 0.8)
        } else {
            izgara(y, 220, 0.5)
        });
        v.push(yazi(
            EKSEN_X,
            y + 3.0,
            EKSEN_BOY,
            false,
            Hiza::Sag,
            oran_etiketi(&e1, k),
        ));
    }
    let e2 = s.degisim_ekseni;
    for k in e2.alt_k..=e2.ust_k {
        let y = dikey(&e2, k as f64 * e2.adim, G2_UST, G2_ALT);
        v.push(if k == 0 {
            izgara(y, 60, 0.8)
        } else {
            izgara(y, 220, 0.5)
        });
        v.push(yazi(
            EKSEN_X,
            y + 3.0,
            EKSEN_BOY,
            false,
            Hiza::Sag,
            degisim_etiketi(&e2, k),
        ));
    }
    // Grafik 1: çubuklar ve etiketler.
    let mut etiketler = Vec::new();
    for (g, _) in ORANLAR.iter().enumerate() {
        for (surum, oranlar) in s.oranlar.iter().enumerate() {
            let cx = grup_orta(g) + G1_KAYMA[surum];
            let uc = dikey(&e1, oranlar[g], G1_UST, G1_SIFIR);
            v.push(cubuk(cx, uc, G1_SIFIR, surum));
            etiketler.push(Etiket {
                cx,
                uc,
                yukari: true,
                metin: kucuk_deger(oranlar[g]),
            });
        }
    }
    yerlestir(etiketler, &mut v);
    // Grafik 2: sıfır çizgisinden iki yöne.
    let sifir = dikey(&e2, 0.0, G2_UST, G2_ALT);
    let mut etiketler = Vec::new();
    for (g, _) in ORANLAR.iter().enumerate() {
        for (i, farklar) in s.degisimler.iter().enumerate() {
            let cx = grup_orta(g) + G2_KAYMA[i];
            let uc = dikey(&e2, farklar[g], G2_UST, G2_ALT);
            v.push(cubuk(cx, uc, sifir, i + 1));
            etiketler.push(Etiket {
                cx,
                uc,
                yukari: farklar[g] >= 0.0,
                metin: isaretli(farklar[g]),
            });
        }
    }
    yerlestir(etiketler, &mut v);
    // Grup harfleri.
    for (g, o) in ORANLAR.iter().enumerate() {
        for y in [G1_HARF_Y, G2_HARF_Y] {
            v.push(yazi(grup_orta(g), y, HARF_BOY, true, Hiza::Orta, o.ad()));
        }
    }
    v
}

/// Şeklin metin kutusu (testler için); metin olmayan şekilde `None`.
#[cfg(test)]
pub fn metin_kutusu(s: &Sekil) -> Option<Kutu> {
    let Sekil::Yazi {
        x,
        y,
        boy,
        kalin,
        hiza,
        metin,
    } = s
    else {
        return None;
    };
    let w = en(if *kalin { super::KALIN } else { NORMAL }, metin, *boy);
    let x1 = match hiza {
        Hiza::Sol => *x,
        Hiza::Orta => *x - w / 2.0,
        Hiza::Sag => *x - w,
    };
    Some(Kutu::metin(x1, *y, *boy, w))
}

#[cfg(test)]
mod testler {
    use super::*;
    use crate::karsilastirma::{Genom, Kapsam};
    use crate::rapor::KALIN;
    use crate::sayim::{Dizi, Sayim};

    fn dizi(a: u64, t: u64, g: u64, c: u64) -> Dizi {
        Dizi {
            ad: "chr1".into(),
            sayim: Sayim {
                a,
                t,
                g,
                c,
                n: 0,
                diger: 0,
            },
        }
    }

    /// `kromozom_*.fa` fixture'ının genom toplamları (varsayılan kapsam).
    fn model() -> Karsilastirma {
        let g = |s, d| Genom::olustur(s, "x.fa".into(), "x.fa", &[d], Kapsam::Ana).unwrap();
        Karsilastirma {
            genomlar: [
                g("hg18", dizi(4, 2, 4, 4)),
                g("hg19", dizi(4, 4, 2, 2)),
                g("hg38", dizi(6, 4, 2, 2)),
            ],
            kapsam: Kapsam::Ana,
        }
    }

    fn cubuklar(c: &[Sekil]) -> Vec<(f32, f32, f32, f32, usize)> {
        c.iter()
            .filter_map(|s| match s {
                Sekil::Cubuk {
                    x,
                    y,
                    en,
                    boy,
                    surum,
                } => Some((*x, *y, *en, *boy, *surum)),
                _ => None,
            })
            .collect()
    }

    fn deger_etiketleri(c: &[Sekil]) -> Vec<(String, Kutu)> {
        c.iter()
            .filter_map(|s| match s {
                Sekil::Yazi { boy, metin, .. } if *boy == DEGER_BOY => {
                    Some((metin.clone(), metin_kutusu(s).unwrap()))
                }
                _ => None,
            })
            .collect()
    }

    fn yazilar(c: &[Sekil]) -> Vec<String> {
        c.iter()
            .filter_map(|s| match s {
                Sekil::Yazi { metin, .. } => Some(metin.clone()),
                _ => None,
            })
            .collect()
    }

    /// Bir 20 basamaklı küçük değer (R-6 en kötü durum; plan R1).
    const MINIK: f64 = 3e-20;

    #[test]
    fn kucuk_deger_kurali() {
        assert_eq!(kucuk_deger(41.234), "41,23");
        assert_eq!(kucuk_deger(100.0), "100,00");
        assert_eq!(isaretli(0.0123), "+0,01");
        assert_eq!(isaretli(0.0043), "+0,004");
        assert_eq!(isaretli(-0.00049), "\u{2212}0,0005");
        assert_eq!(
            isaretli(0.0007),
            "+0,0007",
            "değerin kendi ilk anlamlı basamağı (round 1 M-3)"
        );
        assert_eq!(
            isaretli(0.00096),
            "+0,0010",
            "yukarı taşmada basamak korunur"
        );
        assert_eq!(isaretli(-0.00003), "\u{2212}0,00003");
        assert_eq!(isaretli(0.001), "+0,001");
        assert_eq!(isaretli(1e-17), "+0,00000000000000001");
        assert_eq!(kucuk_deger(MINIK), format!("0,{}3", "0".repeat(19)));
        assert_eq!(isaretli(0.0), "0,00");
        assert_eq!(isaretli(-0.0), "0,00");
        assert_eq!(isaretli(-12.3456), "\u{2212}12,35");
        assert_eq!(isaretli(0.005_000_1), "+0,01");
        // Sıfır olmayan hiçbir değer sıfır görünmez (R-8).
        for d in 1..40 {
            let v = 1.7 * 10f64.powi(-d);
            assert!(
                kucuk_deger(v).chars().any(|c| ('1'..='9').contains(&c)),
                "{v}"
            );
        }
    }

    #[test]
    fn oran_ekseni_sinirlari() {
        let icinde = |e: Eksen, v: f64| {
            assert_eq!(e.alt_k, 0);
            assert!(ORAN_ADIMLARI.contains(&e.adim));
            assert!((3..=8).contains(&(e.ust_k - e.alt_k)), "{e:?}");
            assert!(v <= e.ust_k as f64 * e.adim + 1e-9 * e.adim, "{v} {e:?}");
            assert!(e.ust_k as f64 * e.adim <= 100.0 + 1e-9);
        };
        for v in [
            57.142, 25.0, 33.4, 41.0, 99.9, 100.0, 30.0, 40.0, 60.0, 26.0,
        ] {
            icinde(oran_ekseni(v), v);
        }
        // Tam adım katı: fazladan aralık eklenmez.
        assert_eq!(
            oran_ekseni(40.0).ust_k as f64 * oran_ekseni(40.0).adim,
            40.0
        );
        assert_eq!(
            oran_ekseni(30.0).ust_k as f64 * oran_ekseni(30.0).adim,
            30.0
        );
        // %100'e yakın ve tam %100: 100'ü aşmaz.
        assert_eq!(
            oran_ekseni(100.0).ust_k as f64 * oran_ekseni(100.0).adim,
            100.0
        );
        assert_eq!(
            oran_ekseni(99.99).ust_k as f64 * oran_ekseni(99.99).adim,
            100.0
        );
        // Basamaksız etiketler.
        let e = oran_ekseni(57.142);
        let et: Vec<_> = (0..=e.ust_k).map(|k| oran_etiketi(&e, k)).collect();
        assert_eq!(et, ["0", "20", "40", "60"]);
    }

    #[test]
    fn degisim_ekseni_sinirlari() {
        let denetle = |d: &[f64]| {
            let e = degisim_ekseni(d);
            let n = e.ust_k - e.alt_k;
            assert!((3..=8).contains(&n), "{d:?}: {n}");
            assert!(e.alt_k <= 0 && e.ust_k >= 0, "sıfır içeride: {e:?}");
            for v in d {
                assert!(e.alt_k as f64 * e.adim <= v + 1e-9 * e.adim, "{v} {e:?}");
                assert!(*v <= e.ust_k as f64 * e.adim + 1e-9 * e.adim, "{v} {e:?}");
            }
            assert!(e.alt_k as f64 * e.adim >= -100.0 - 1e-9);
            assert!(e.ust_k as f64 * e.adim <= 100.0 + 1e-9);
            assert!(degisim_adimlari().any(|a| a == e.adim));
            e
        };
        // Bütün farklar sıfır (aynı dosya üç kez).
        let e = degisim_ekseni(&[0.0; 10]);
        assert_eq!((e.alt_k, e.ust_k, e.adim), (-2, 2, 0.01));
        let et: Vec<_> = (e.alt_k..=e.ust_k)
            .map(|k| degisim_etiketi(&e, k))
            .collect();
        assert_eq!(et, ["\u{2212}0,02", "\u{2212}0,01", "0", "+0,01", "+0,02"]);
        // Tipik, yalnız pozitif, yalnız negatif, ±100.
        let e = denetle(&[
            4.76, 19.05, -11.9, -11.9, -23.81, 14.29, 14.29, -14.29, -14.29, -28.57,
        ]);
        assert_eq!((e.alt_k, e.ust_k, e.adim), (-3, 2, 10.0));
        denetle(&[0.3, 0.1, 0.25]);
        denetle(&[-0.3, -0.1, -0.25]);
        denetle(&[100.0, -100.0]);
        denetle(&[100.0, 99.0]);
        denetle(&[-100.0]);
        denetle(&[MINIK, 1e-17]);
        // İşaretli küçük fark, karşı taraf adımı büyütse de eksenin kendi tarafında (review L-1; toleranssız).
        for d in [
            &[-25.0, 1e-8][..],
            &[25.0, -1e-12],
            &[-28.57, 14.29, 1e-12],
            &[100.0, -MINIK],
        ] {
            let e = denetle(d);
            for v in d {
                assert!(*v <= 0.0 || e.ust_k >= 1, "{d:?}: {e:?}");
                assert!(*v >= 0.0 || e.alt_k <= -1, "{d:?}: {e:?}");
            }
        }
        // Bütün farklar 0,01'den küçük: adım 0,001–0,005, etiketler 3 basamak.
        let e = denetle(&[0.004, 0.002, -0.001]);
        assert!([0.001, 0.002, 0.005].contains(&e.adim), "{e:?}");
        assert_eq!(
            degisim_etiketi(&e, 1),
            format!("+{}", format!("{:.3}", e.adim).replace('.', ","))
        );
        let s = GenelSayfa::yeni("x", [[30.0; 5]; 3], [[0.004, 0.002, -0.001, 0.0, 0.003]; 2]);
        let en_uzun = cubuklar(&cizim(&s))
            .iter()
            .filter(|c| c.4 > 0)
            .map(|c| c.3)
            .fold(0.0, f32::max);
        assert!(en_uzun >= 10.0, "çubuk görünür boyda: {en_uzun}");
    }

    #[test]
    fn oran_cubuklari_konum_ve_renk() {
        let s = sayfa(&model());
        let c = cizim(&s);
        let g1: Vec<_> = cubuklar(&c).into_iter().take(15).collect();
        assert_eq!(cubuklar(&c).len(), 25);
        let e = s.oran_ekseni;
        let olcek = (G1_SIFIR - G1_UST) / (e.ust_k as f64 * e.adim) as f32;
        for (i, (x, y, en, boy, surum)) in g1.iter().enumerate() {
            let (g, sr) = (i / 3, i % 3);
            assert_eq!(*surum, sr, "sürüm sırası ve rengi");
            assert!((x + en / 2.0 - (grup_orta(g) + G1_KAYMA[sr])).abs() < 1e-4);
            assert!((y + boy - G1_SIFIR).abs() < 1e-3, "sıfırdan başlar");
            let v = s.oranlar[sr][g];
            assert!(
                (boy - v as f32 * olcek).abs() < 1e-3,
                "yükseklik değere orantılı"
            );
        }
        let et: Vec<String> = deger_etiketleri(&c)
            .into_iter()
            .take(15)
            .map(|e| e.0)
            .collect();
        assert_eq!(
            et,
            [
                "28,57", "33,33", "42,86", "14,29", "33,33", "28,57", "28,57", "16,67", "14,29",
                "28,57", "16,67", "14,29", "57,14", "33,33", "28,57"
            ]
        );
    }

    #[test]
    fn degisim_cubuklari_yon_ve_etiket() {
        let s = sayfa(&model());
        let c = cizim(&s);
        let e = s.degisim_ekseni;
        let sifir = dikey(&e, 0.0, G2_UST, G2_ALT);
        let g2: Vec<_> = cubuklar(&c).into_iter().skip(15).collect();
        assert_eq!(g2.len(), 10);
        let et: Vec<_> = deger_etiketleri(&c).into_iter().skip(15).collect();
        for (i, ((x, y, en, boy, surum), (metin, kutu))) in g2.iter().zip(&et).enumerate() {
            let (g, j) = (i / 2, i % 2);
            assert_eq!(*surum, j + 1);
            assert!(*boy >= 0.0, "plan A-1");
            assert!((x + en / 2.0 - (grup_orta(g) + G2_KAYMA[j])).abs() < 1e-4);
            let v = s.degisimler[j][g];
            if v > 0.0 {
                assert!((y + boy - sifir).abs() < 1e-3, "pozitif sıfırın üstünde");
                assert!(kutu.y2 <= *y, "etiket çubuğun üstünde");
            } else {
                assert!((y - sifir).abs() < 1e-3, "negatif sıfırın altında");
                assert!(kutu.y1 >= y + boy, "etiket çubuğun altında");
            }
            assert_eq!(metin, &isaretli(v));
        }
        let metinler: Vec<_> = et.iter().map(|e| e.0.as_str()).collect();
        let m = "\u{2212}";
        assert_eq!(
            metinler,
            [
                "+4,76".to_string(),
                "+14,29".into(),
                "+19,05".into(),
                "+14,29".into(),
                format!("{m}11,90"),
                format!("{m}14,29"),
                format!("{m}11,90"),
                format!("{m}14,29"),
                format!("{m}23,81"),
                format!("{m}28,57")
            ]
        );
        // Tam sıfır: yukarı (A-3), `0,00`.
        let s = GenelSayfa::yeni("x", [[30.0; 5]; 3], [[0.0; 5]; 2]);
        let c = cizim(&s);
        let sifir = dikey(&s.degisim_ekseni, 0.0, G2_UST, G2_ALT);
        for (m, k) in deger_etiketleri(&c).into_iter().skip(15) {
            assert_eq!(m, "0,00");
            assert!(k.y2 <= sifir);
        }
        assert!(cubuklar(&c).iter().skip(15).all(|c| c.3 == 0.0));
    }

    #[test]
    fn gostergeler_ve_not() {
        let c = cizim(&sayfa(&model()));
        let kareler: Vec<_> = c
            .iter()
            .filter_map(|s| match s {
                Sekil::Kare { y, surum, .. } => Some((*y, *surum)),
                _ => None,
            })
            .collect();
        let g1: Vec<_> = kareler
            .iter()
            .filter(|k| k.0 < G1_UST)
            .map(|k| k.1)
            .collect();
        let g2: Vec<_> = kareler
            .iter()
            .filter(|k| k.0 > G1_SIFIR)
            .map(|k| k.1)
            .collect();
        assert_eq!(g1, [0, 1, 2]);
        assert_eq!(g2, [1, 2]);
        // Her karenin sağında kendi sürümünün adı.
        for s in &c {
            if let Sekil::Kare { x, y, surum } = s {
                let ad = c.iter().find_map(|t| match t {
                    Sekil::Yazi {
                        x: tx,
                        y: ty,
                        metin,
                        ..
                    } if (*ty - (y + 7.5)).abs() < 1e-3 && (*tx - (x + 11.0)).abs() < 1e-3 => {
                        Some(metin.clone())
                    }
                    _ => None,
                });
                assert_eq!(ad.as_deref(), Some(SURUMLER[*surum]));
            }
        }
        let y = yazilar(&c);
        for m in [BASLIK, NOT, G1_BASLIK, G2_BASLIK, kapsam_metni(Kapsam::Ana)] {
            assert!(y.iter().any(|t| t == m), "{m}");
        }
    }

    /// R-6 ve plan R1 en kötü modelleri.
    fn en_kotu_modeller() -> Vec<GenelSayfa> {
        vec![
            GenelSayfa::yeni("x", [[MINIK; 5]; 3], [[-MINIK; 5]; 2]),
            GenelSayfa::yeni("x", [[MINIK; 5]; 3], [[MINIK; 5]; 2]),
            GenelSayfa::yeni("x", [[100.0; 5]; 3], [[100.0; 5], [-100.0; 5]]),
            GenelSayfa::yeni(
                "x",
                [[100.0, 0.0, 99.99, MINIK, 50.0]; 3],
                [[-100.0, 100.0, MINIK, -MINIK, -1e-8]; 2],
            ),
            GenelSayfa::yeni("x", [[25.0; 5]; 3], [[-1e-8; 5], [1e-8; 5]]),
            sayfa(&model()),
        ]
    }

    #[test]
    fn etiketler_cakismaz() {
        for s in en_kotu_modeller() {
            let c = cizim(&s);
            let kutular: Vec<Kutu> = c.iter().filter_map(metin_kutusu).collect();
            for (i, a) in kutular.iter().enumerate() {
                for b in &kutular[i + 1..] {
                    assert!(!a.kesisir(b), "{a:?} ∩ {b:?} — {:?}", s.degisimler);
                }
            }
        }
    }

    #[test]
    fn cizim_alan_icinde() {
        for s in en_kotu_modeller() {
            for sekil in cizim(&s) {
                match &sekil {
                    Sekil::Cubuk { x, y, en, boy, .. } => {
                        assert!(*en > 0.0 && *boy >= 0.0, "plan A-1");
                        assert!(*x >= CIZIM_SOL && x + en <= CIZIM_SAG);
                        let icinde = (*y >= G1_UST - 1e-3 && y + boy <= G1_SIFIR + 1e-3)
                            || (*y >= G2_UST - 1e-3 && y + boy <= G2_ALT + 1e-3);
                        assert!(icinde, "{sekil:?}");
                    }
                    Sekil::Cizgi { x1, x2, .. } => {
                        assert!(*x1 >= CIZIM_SOL && *x2 <= CIZIM_SAG);
                    }
                    Sekil::Yazi { boy, .. } => {
                        let k = metin_kutusu(&sekil).unwrap();
                        assert!(k.x1 >= SOL - 1e-3 && k.x2 <= SAG + 1e-3, "{sekil:?}");
                        assert!(k.y1 >= 40.0 && k.y2 <= 795.0, "{sekil:?}");
                        if *boy == DEGER_BOY {
                            // Değer etiketleri kendi grafiğinin bandında: başlığın altında, harflerin üstünde.
                            let g1 = k.y1 > G1_BASLIK_Y + INME * GRAFIK_BASLIK_BOY
                                && k.y2 < G1_HARF_Y - YUKSELME * HARF_BOY;
                            let g2 = k.y1 > G2_BASLIK_Y + INME * GRAFIK_BASLIK_BOY
                                && k.y2 < G2_HARF_Y - YUKSELME * HARF_BOY;
                            assert!(g1 || g2, "{sekil:?}");
                        }
                    }
                    Sekil::Kare { .. } => {}
                    Sekil::Nokta { .. } => panic!("genel sayfada nokta yok"),
                }
            }
        }
    }

    #[test]
    fn en_kotu_metinler_sigar() {
        // Gömülü yazı tipi ölçülür (tahmine düşmez).
        for m in ["100,00", "\u{2212}100,00", "+0,00000001", NOT, G2_BASLIK] {
            assert!(olcu::genislik(NORMAL, m, DEGER_BOY).is_some(), "{m}");
        }
        assert!(SOL + en(NORMAL, NOT, METIN_BOY) <= SAG);
        assert!(SOL + en(NORMAL, kapsam_metni(Kapsam::Tum), METIN_BOY) <= SAG);
        // Başlık ve göstergesi aynı satırda binmez.
        for (b, n) in [(G1_BASLIK, 3usize), (G2_BASLIK, 2)] {
            let gosterge_en: f32 = SURUMLER[3 - n..]
                .iter()
                .map(|a| en(NORMAL, a, METIN_BOY) + 21.0)
                .sum();
            assert!(
                SOL + en(KALIN, b, GRAFIK_BASLIK_BOY) + 10.0 < SAG - gosterge_en,
                "{b}"
            );
        }
        // En geniş eksen etiketleri çizim alanının solunda, sayfa içinde.
        for m in [
            "\u{2212}0,005",
            "+0,005",
            "\u{2212}0,25",
            "\u{2212}100",
            "100",
        ] {
            assert!(EKSEN_X - en(NORMAL, m, EKSEN_BOY) >= SOL, "{m}");
        }
    }

    #[test]
    fn tum_dizilerde_kapsam_satiri() {
        let mut k = model();
        k.kapsam = Kapsam::Tum;
        assert_eq!(sayfa(&k).kapsam, kapsam_metni(Kapsam::Tum));
    }
}

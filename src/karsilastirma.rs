//! Üç genomun sonucunu birleştirir ve raporun okuyacağı modeli kurar: kapsam (BR-3), kromozom adı
//! tanıma (BR-4), sürüm denetimi (BR-5) ve tekrar denetimi (BR-6) burada yapılır (spec 0003).
//!
//! Oranlar burada, payda denetiminden sonra `Option`'sız hesaplanır; `rapor` yalnız biçimler (plan A-1).

use crate::hata::Hata;
use crate::sayim::{Dizi, Sayim};

/// Girdi sırası sürümü belirler (`docs/conventions.md`, Data rules).
pub const SURUMLER: [&str; 3] = ["hg18", "hg19", "hg38"];

/// Ana kromozomlar, rapor ve uyarı sırasıyla (BR-3).
pub const KROMOZOMLAR: [&str; 25] = [
    "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16", "17",
    "18", "19", "20", "21", "22", "X", "Y", "M",
];

/// Sürüm başına beklenen chr1 uzunluğu, A+T+G+C+N+diğer (BR-5).
pub const CHR1_UZUNLUK: [(&str, u64); 3] = [
    ("hg18", 247_249_719),
    ("hg19", 249_250_621),
    ("hg38", 248_956_422),
];

/// Kromozom sayfalarının oranları, sayfa sırasıyla (spec 0005, R-2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Oran {
    A,
    T,
    G,
    C,
    Gc,
}

/// Sayfa sırası: A, T, G, C, GC; `kromozom_oranlari` dizisinin indisleri de bu sıradadır.
pub const ORANLAR: [Oran; 5] = [Oran::A, Oran::T, Oran::G, Oran::C, Oran::Gc];

impl Oran {
    /// `ORANLAR` içindeki sırası.
    pub fn sira(self) -> usize {
        self as usize
    }

    /// Sayfa başlığındaki adı.
    pub fn ad(self) -> &'static str {
        ["A", "T", "G", "C", "GC"][self.sira()]
    }
}

/// Bir kromozomun A, T, G, C ve GC yüzdeleri (BR-1); A+T+G+C = 0 ise `None` (spec 0005, R-3).
fn kromozom_orani(s: &Sayim) -> Option<[f64; 5]> {
    let [a, t, g, c] = s.yuzdeler()?;
    Some([a, t, g, c, s.gc()?])
}

/// Hangi diziler sayılır (BR-3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kapsam {
    /// Yalnız ana kromozomlar (varsayılan).
    Ana,
    /// Dosyadaki bütün diziler (`--tum-diziler`).
    Tum,
}

/// Çalışmayı durdurmayan ama kullanıcının görmesi gereken durumlar (spec 0003, R-5/R-6). Metne
/// `rapor` çevirir; uyarı dosya adı taşımaz, dosyayı sürüm etiketi tanımlar (plan A-1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Uyari {
    /// chr1 uzunluğu hiçbir sürümün beklenen uzunluğuna uymuyor.
    Chr1Uyumsuz { uzunluk: u64, beklenen: u64 },
    /// Dosyada chr1 yok: sürüm denetlenemedi.
    Chr1Yok,
    /// Dosyada bulunmayan ana kromozomlar, `KROMOZOMLAR` sırasıyla.
    EksikKromozom(Vec<&'static str>),
}

/// Dizi adından ana kromozomun `KROMOZOMLAR` sırasını bulur: UCSC (`chr1`), Ensembl (`1`, `MT`) ve
/// RefSeq (`NC_000001.11`, `NC_012920.1`); harf büyüklüğü duyarlı (BR-4, spec 0003 R-2). Legacy ile
/// aynı; tek fark `NC_`'den sonraki kısmın yalnız ASCII rakam olması (plan A-6: `NC_+1` sayılmaz).
pub fn kromozom_no(ad: &str) -> Option<usize> {
    if let Some(kalan) = ad.strip_prefix("NC_") {
        let sayi = kalan.split('.').next().unwrap_or("");
        if sayi.is_empty() || !sayi.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        return match sayi.parse::<u64>().ok()? {
            n @ 1..=24 => Some(n as usize - 1),
            12920 | 1807 => Some(24),
            _ => None,
        };
    }
    let ad = ad.strip_prefix("chr").unwrap_or(ad);
    let ad = if ad == "MT" { "M" } else { ad };
    KROMOZOMLAR.iter().position(|k| *k == ad)
}

/// Bir referans genomun özeti.
#[derive(Debug, Clone, PartialEq)]
pub struct Genom {
    /// Sürüm etiketi: girdi sırasından gelir, dosya adından değil.
    pub surum: &'static str,
    /// Raporda gösterilen dosya adı.
    pub dosya: String,
    /// Kapsamdaki dizilerin toplamı.
    pub sayim: Sayim,
    /// Kapsamdaki dizi adedi.
    pub dizi_sayisi: usize,
    /// Kapsam dışında kalan dizilerin adedi ve toplam uzunluğu (A+T+G+C+N+diğer).
    pub haric_dizi: usize,
    pub haric_uzunluk: u64,
    /// A, T, G, C yüzdeleri; paydası A+T+G+C (BR-1).
    pub yuzdeler: [f64; 4],
    /// GC yüzdesi.
    pub gc: f64,
    /// Belirlenimci sırada: önce chr1, sonra eksik kromozomlar (spec 0003, R-7).
    pub uyarilar: Vec<Uyari>,
    /// Ana kromozomların sayımı, `KROMOZOMLAR` sırasıyla; dosyada yoksa `None` (spec 0005, R-1).
    pub kromozomlar: [Option<Sayim>; 25],
    /// Ana kromozomların A, T, G, C, GC yüzdeleri (`ORANLAR` sırası); yoksa veya A+T+G+C = 0 ise `None`.
    pub kromozom_oranlari: [Option<[f64; 5]>; 25],
}

impl Genom {
    /// Dizileri kapsama göre toplar ve denetler. `dosya` raporda görünen ad, `kaynak` hata
    /// mesajlarında görünen yoldur.
    pub fn olustur(
        surum: &'static str,
        dosya: String,
        kaynak: &str,
        diziler: &[Dizi],
        kapsam: Kapsam,
    ) -> Result<Genom, Hata> {
        let mut kromozomlar: [Option<(&str, Sayim)>; 25] = [None; 25];
        let mut sayim = Sayim::default();
        let (mut dizi_sayisi, mut haric_dizi, mut haric_uzunluk) = (0, 0, 0);
        for d in diziler {
            let no = kromozom_no(&d.ad);
            if let Some(i) = no {
                if let Some((ilk, _)) = kromozomlar[i] {
                    return Err(Hata::TekrarKromozom {
                        dosya: kaynak.into(),
                        kromozom: KROMOZOMLAR[i],
                        ilk: crate::hata::dizi_adi(ilk),
                        ikinci: crate::hata::dizi_adi(&d.ad),
                    });
                }
                kromozomlar[i] = Some((&d.ad, d.sayim));
            }
            if no.is_some() || kapsam == Kapsam::Tum {
                sayim += d.sayim;
                dizi_sayisi += 1;
            } else {
                haric_dizi += 1;
                haric_uzunluk += d.sayim.uzunluk();
            }
        }
        if kapsam == Kapsam::Ana && dizi_sayisi == 0 {
            return Err(Hata::AnaKromozomYok {
                dosya: kaynak.into(),
            });
        }
        let (Some(yuzdeler), Some(gc)) = (sayim.yuzdeler(), sayim.gc()) else {
            return Err(Hata::KesinBazYok {
                dosya: kaynak.into(),
            });
        };

        let mut uyarilar = Vec::new();
        let beklenen = CHR1_UZUNLUK
            .iter()
            .find(|(s, _)| *s == surum)
            .map(|&(_, u)| u);
        match (kromozomlar[0].map(|(_, s)| s.uzunluk()), beklenen) {
            (Some(uzunluk), Some(beklenen)) if uzunluk != beklenen => {
                if let Some(&(gorunen, _)) = CHR1_UZUNLUK.iter().find(|(_, u)| *u == uzunluk) {
                    return Err(Hata::SurumKarisik {
                        dosya: kaynak.into(),
                        beklenen: surum,
                        gorunen,
                    });
                }
                uyarilar.push(Uyari::Chr1Uyumsuz { uzunluk, beklenen });
            }
            (None, _) => uyarilar.push(Uyari::Chr1Yok),
            _ => {}
        }
        let eksik: Vec<_> = (0..25)
            .filter(|&i| kromozomlar[i].is_none())
            .map(|i| KROMOZOMLAR[i])
            .collect();
        if !eksik.is_empty() {
            uyarilar.push(Uyari::EksikKromozom(eksik));
        }

        Ok(Genom {
            surum,
            dosya,
            sayim,
            dizi_sayisi,
            haric_dizi,
            haric_uzunluk,
            yuzdeler,
            gc,
            uyarilar,
            kromozomlar: kromozomlar.map(|k| k.map(|(_, s)| s)),
            kromozom_oranlari: kromozomlar.map(|k| k.and_then(|(_, s)| kromozom_orani(&s))),
        })
    }
}

/// Raporun modeli: üç genom, `SURUMLER` sırasında.
#[derive(Debug, Clone, PartialEq)]
pub struct Karsilastirma {
    pub genomlar: [Genom; 3],
    pub kapsam: Kapsam,
}

impl Karsilastirma {
    /// Bir kromozomda hg38 − hg18 farkı (yüzde puan), yuvarlanmamış; biri yoksa `None` (spec 0005, R-4).
    pub fn kromozom_farki(&self, kromozom: usize, oran: Oran) -> Option<f64> {
        let deger = |g: &Genom| g.kromozom_oranlari[kromozom].map(|o| o[oran.sira()]);
        Some(deger(&self.genomlar[2])? - deger(&self.genomlar[0])?)
    }

    /// Genom genelinde sürümün oranı − hg18'in oranı (yüzde puan), yuvarlanmamış; `surum` 1 (hg19) veya 2 (hg38)
    /// (spec 0006, R-4).
    pub fn degisim(&self, surum: usize, oran: Oran) -> f64 {
        self.genomlar[surum].oranlar()[oran.sira()] - self.genomlar[0].oranlar()[oran.sira()]
    }
}

impl Genom {
    /// Genom genelinde A, T, G, C ve GC yüzdeleri, `ORANLAR` sırasıyla (1. sayfadaki değerler; spec 0006, R-2).
    pub fn oranlar(&self) -> [f64; 5] {
        let [a, t, g, c] = self.yuzdeler;
        [a, t, g, c, self.gc]
    }
}

#[cfg(test)]
mod testler {
    use super::*;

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

    #[test]
    fn kromozom_sayimlari() {
        // Spec 0005, AC-1: UCSC, Ensembl ve RefSeq adları aynı kromozoma düşer; olmayan `None`.
        let d = [
            dizi("chr1", 4, 0, 0, 0, 1),
            dizi("2", 0, 3, 0, 0, 0),
            dizi("NC_000023.11", 0, 0, 2, 0, 0),
            dizi("MT", 0, 0, 0, 5, 0),
        ];
        let g = olustur("hg19", &d, Kapsam::Ana).unwrap();
        let k = |ad: &str| g.kromozomlar[KROMOZOMLAR.iter().position(|x| *x == ad).unwrap()];
        assert_eq!(k("1"), Some(d[0].sayim));
        assert_eq!(k("2"), Some(d[1].sayim));
        assert_eq!(k("X"), Some(d[2].sayim));
        assert_eq!(k("M"), Some(d[3].sayim));
        assert_eq!(g.kromozomlar.iter().filter(|x| x.is_some()).count(), 4);
        assert_eq!(k("Y"), None);
    }

    #[test]
    fn kromozom_toplami_genom_toplami() {
        // Varsayılan kapsamda 25 kromozomun toplamı genom toplamıdır (R-1).
        let d = [
            dizi("chr1", 4, 1, 2, 3, 1),
            dizi("chr1_random", 9, 9, 9, 9, 9),
            dizi("chrY", 0, 2, 0, 1, 7),
        ];
        let g = olustur("hg19", &d, Kapsam::Ana).unwrap();
        let mut toplam = Sayim::default();
        for s in g.kromozomlar.iter().flatten() {
            toplam += *s;
        }
        assert_eq!(toplam, g.sayim);
    }

    #[test]
    fn tum_dizilerde_yan_dizi_kromozoma_girmez() {
        let d = [
            dizi("chr1", 4, 0, 0, 0, 0),
            dizi("chr1_random", 0, 7, 0, 0, 0),
        ];
        let g = olustur("hg19", &d, Kapsam::Tum).unwrap();
        assert_eq!(g.kromozomlar[0], Some(d[0].sayim));
        assert_eq!(g.kromozomlar.iter().flatten().count(), 1);
        assert_eq!(g.sayim.t, 7, "yan dizi genom toplamında var");
    }

    #[test]
    fn kromozom_oranlari_ve_fark() {
        // Oranlar `Sayim` yöntemleriyle (BR-1); A+T+G+C = 0 → `None`; fark hg38 − hg18, yuvarlanmamış.
        let hg18 = [dizi("chr1", 1, 1, 1, 1, 0), dizi("chrY", 0, 0, 0, 0, 5)];
        let hg38 = [dizi("chr1", 1, 1, 2, 0, 9), dizi("chrY", 0, 1, 0, 0, 0)];
        let g18 = olustur("hg18", &hg18, Kapsam::Ana).unwrap();
        let g19 = olustur("hg19", &hg18, Kapsam::Ana).unwrap();
        let g38 = olustur("hg38", &hg38, Kapsam::Ana).unwrap();
        let s = hg18[0].sayim;
        let [a, t, gg, c] = s.yuzdeler().unwrap();
        assert_eq!(
            g18.kromozom_oranlari[0],
            Some([a, t, gg, c, s.gc().unwrap()])
        );
        assert_eq!(
            g18.kromozom_oranlari[0],
            Some([25.0, 25.0, 25.0, 25.0, 50.0])
        );
        assert_eq!(g18.kromozom_oranlari[23], None, "yalnız N");
        assert_eq!(g18.kromozom_oranlari[24], None, "dosyada yok");
        let k = Karsilastirma {
            genomlar: [g18, g19, g38],
            kapsam: Kapsam::Ana,
        };
        assert_eq!(k.kromozom_farki(0, Oran::G), Some(25.0));
        assert_eq!(k.kromozom_farki(0, Oran::C), Some(-25.0));
        assert_eq!(k.kromozom_farki(0, Oran::Gc), Some(0.0));
        assert_eq!(k.kromozom_farki(23, Oran::T), None, "hg18'de değer yok");
        assert_eq!(k.kromozom_farki(24, Oran::A), None);
        assert_eq!(ORANLAR.map(Oran::ad), ["A", "T", "G", "C", "GC"]);
    }

    #[test]
    fn genel_oranlar_ve_degisim() {
        // Spec 0006, R-2/R-4: oranlar 1. sayfanın değerleri; değişim sürüm − hg18, yuvarlanmamış.
        let g18 = olustur("hg18", &[dizi("chr1", 4, 2, 4, 4, 0)], Kapsam::Ana).unwrap();
        let g19 = olustur("hg19", &[dizi("chr1", 2, 2, 1, 1, 0)], Kapsam::Ana).unwrap();
        let g38 = olustur("hg38", &[dizi("chr1", 4, 2, 4, 4, 7)], Kapsam::Ana).unwrap();
        let [a, t, g, c] = g18.yuzdeler;
        assert_eq!(g18.oranlar(), [a, t, g, c, g18.gc]);
        assert_eq!(g18.oranlar()[Oran::Gc.sira()], 800.0 / 14.0);
        let k = Karsilastirma {
            genomlar: [g18, g19, g38],
            kapsam: Kapsam::Ana,
        };
        // hg19 T: 100/3 − 100/7 (yuvarlanmamış; yuvarlanmışların farkı 33,33 − 14,29 = 19,04 olurdu).
        assert_eq!(k.degisim(1, Oran::T), 200.0 / 6.0 - 200.0 / 14.0);
        assert_eq!(k.degisim(2, Oran::A), 0.0, "aynı sayım, N farklı");
        for o in ORANLAR {
            assert_eq!(
                k.degisim(1, o),
                k.genomlar[1].oranlar()[o.sira()] - k.genomlar[0].oranlar()[o.sira()]
            );
        }
    }

    #[test]
    fn tekrar_uzun_ad_kisaltilir() {
        // Spec 0004, AC-4: RefSeq sürüm eki serbest; uzun ad mesajda 100 karaktere iner.
        let uzun = format!("NC_000001.{}", "9".repeat(200));
        let d = [dizi("chr1", 1, 0, 0, 0, 0), dizi(&uzun, 1, 0, 0, 0, 0)];
        match olustur("hg19", &d, Kapsam::Tum) {
            Err(Hata::TekrarKromozom { ilk, ikinci, .. }) => {
                assert_eq!(ilk, "chr1");
                assert_eq!(ikinci.chars().count(), 100);
                assert!(ikinci.starts_with("NC_000001.999") && ikinci.ends_with('…'));
            }
            sonuc => panic!("beklenmeyen sonuç {sonuc:?}"),
        }
    }

    fn olustur(surum: &'static str, diziler: &[Dizi], kapsam: Kapsam) -> Result<Genom, Hata> {
        Genom::olustur(surum, "x.fa".into(), "klasor/x.fa", diziler, kapsam)
    }

    /// 25 ana kromozomun hepsi; chr1 `chr1_uzunlugu` baz (hepsi A).
    fn tam_genom(chr1_uzunlugu: u64) -> Vec<Dizi> {
        KROMOZOMLAR
            .iter()
            .enumerate()
            .map(|(i, k)| {
                let a = if i == 0 { chr1_uzunlugu } else { 10 };
                dizi(&format!("chr{k}"), a, 0, 0, 0, 0)
            })
            .collect()
    }

    #[test]
    fn diziler_toplanir_oranlar_hazir_gelir() {
        let g = olustur(
            "hg19",
            &[dizi("chr1", 1, 1, 0, 0, 5), dizi("chr2", 0, 0, 1, 1, 0)],
            Kapsam::Ana,
        )
        .unwrap();
        assert_eq!(g.sayim.kesin(), 4);
        assert_eq!(g.sayim.n, 5);
        assert_eq!(g.dizi_sayisi, 2);
        assert_eq!(g.yuzdeler, [25.0; 4]);
        assert_eq!(g.gc, 50.0);
    }

    #[test]
    fn kesin_baz_yoksa_hata_dosya_adiyla() {
        let d = [dizi("chr1", 0, 0, 0, 0, 9)];
        match Genom::olustur("hg38", "yalniz_n.fa".into(), "yalniz_n.fa", &d, Kapsam::Ana) {
            Err(Hata::KesinBazYok { dosya }) => assert_eq!(dosya, "yalniz_n.fa"),
            sonuc => panic!("beklenmeyen sonuç: {sonuc:?}"),
        }
    }

    #[test]
    fn surum_sirasi_sabit() {
        assert_eq!(SURUMLER, ["hg18", "hg19", "hg38"]);
    }

    #[test]
    fn adlar_eslenir() {
        for (ad, no) in [
            ("chr1", 0),
            ("1", 0),
            ("NC_000001.11", 0),
            ("NC_000001", 0),
            ("NC_1", 0),
            ("chr22", 21),
            ("22", 21),
            ("NC_000022.11", 21),
            ("chrX", 22),
            ("X", 22),
            ("NC_000023.11", 22),
            ("chrY", 23),
            ("NC_000024", 23),
            ("chrM", 24),
            ("M", 24),
            ("MT", 24),
            ("chrMT", 24),
            ("NC_012920.1", 24),
            ("NC_001807.4", 24),
        ] {
            assert_eq!(kromozom_no(ad), Some(no), "{ad}");
        }
        for ad in [
            "CHR1",
            "chrx",
            "Chr1",
            "chr1_random",
            "chrUn_KI270302v1",
            "chr6_apd_hap1",
            "NT_187361.1",
            "NC_000025.1",
            "NC_000000",
            "NC_+1",
            "NC_",
            "NC_.1",
            "NC_1a",
            "NC_99999999999999999999999",
            "chr23",
            "0",
            "",
        ] {
            assert_eq!(kromozom_no(ad), None, "{ad}");
        }
    }

    #[test]
    fn yan_diziler_haric() {
        let d = [
            dizi("chr1", 4, 0, 0, 0, 1),
            dizi("chr1_random", 0, 7, 0, 0, 2),
            dizi("chrUn_x", 0, 0, 3, 0, 0),
            dizi("chr2", 0, 0, 0, 2, 0),
        ];
        let g = olustur("hg19", &d, Kapsam::Ana).unwrap();
        assert_eq!(g.dizi_sayisi, 2);
        assert_eq!((g.sayim.a, g.sayim.t, g.sayim.g, g.sayim.c), (4, 0, 0, 2));
        assert_eq!((g.haric_dizi, g.haric_uzunluk), (2, 12));
        // R-9: kapsam + hariç = dosyadaki bütün diziler (plan A-5).
        let toplam: u64 = d.iter().map(|x| x.sayim.uzunluk()).sum();
        assert_eq!(g.sayim.uzunluk() + g.haric_uzunluk, toplam);
    }

    #[test]
    fn tum_dizilerde_haric_yok() {
        let d = [
            dizi("chr1", 4, 0, 0, 0, 1),
            dizi("chr1_random", 0, 7, 0, 0, 2),
            dizi("scaffold_9", 0, 0, 3, 0, 0),
        ];
        let g = olustur("hg19", &d, Kapsam::Tum).unwrap();
        assert_eq!(g.dizi_sayisi, 3);
        assert_eq!((g.haric_dizi, g.haric_uzunluk), (0, 0));
        assert_eq!(g.sayim.uzunluk(), 17);
    }

    #[test]
    fn tekrar_hata() {
        for (ilk, ikinci, kromozom) in [
            ("chr1", "chr1", "1"),
            ("chr1", "1", "1"),
            ("NC_000001.11", "chr1", "1"),
            ("chrM", "MT", "M"),
            ("NC_012920.1", "chrM", "M"),
        ] {
            let d = [dizi(ilk, 1, 0, 0, 0, 0), dizi(ikinci, 1, 0, 0, 0, 0)];
            for kapsam in [Kapsam::Ana, Kapsam::Tum] {
                match olustur("hg19", &d, kapsam) {
                    Err(Hata::TekrarKromozom {
                        dosya,
                        kromozom: k,
                        ilk: i,
                        ikinci: s,
                    }) => {
                        assert_eq!(
                            (dosya.as_str(), k, i.as_str(), s.as_str()),
                            ("klasor/x.fa", kromozom, ilk, ikinci)
                        );
                    }
                    sonuc => panic!("{ilk}+{ikinci} {kapsam:?}: beklenmeyen {sonuc:?}"),
                }
            }
        }
        let yan = [
            dizi("chr1", 1, 0, 0, 0, 0),
            dizi("chrUn_x", 1, 0, 0, 0, 0),
            dizi("chrUn_x", 1, 0, 0, 0, 0),
        ];
        assert!(olustur("hg19", &yan, Kapsam::Ana).is_ok());
        assert!(olustur("hg19", &yan, Kapsam::Tum).is_ok());
    }

    #[test]
    fn ana_kromozom_yok() {
        let d = [
            dizi("scaffold_1", 3, 1, 0, 0, 0),
            dizi("CHR1", 1, 0, 0, 0, 0),
        ];
        match olustur("hg38", &d, Kapsam::Ana) {
            Err(Hata::AnaKromozomYok { dosya }) => assert_eq!(dosya, "klasor/x.fa"),
            sonuc => panic!("beklenmeyen sonuç: {sonuc:?}"),
        }
        let g = olustur("hg38", &d, Kapsam::Tum).unwrap();
        assert_eq!(g.sayim.kesin(), 5);
        assert_eq!(
            g.uyarilar,
            [Uyari::Chr1Yok, Uyari::EksikKromozom(KROMOZOMLAR.to_vec())]
        );
        // Ana kromozom var ama A/T/G/C yok: 0001'in hatası; hariç bazlar paydaya girmez.
        let n = [dizi("chr1", 0, 0, 0, 0, 5), dizi("chrUn_x", 9, 9, 9, 9, 0)];
        assert!(matches!(
            olustur("hg38", &n, Kapsam::Ana),
            Err(Hata::KesinBazYok { .. })
        ));
    }

    #[test]
    fn surum_karisik_hata() {
        for (i, &surum) in SURUMLER.iter().enumerate() {
            for (j, &(gorunen, uzunluk)) in CHR1_UZUNLUK.iter().enumerate() {
                let sonuc = olustur(surum, &tam_genom(uzunluk), Kapsam::Ana);
                if i == j {
                    assert!(sonuc.unwrap().uyarilar.is_empty(), "{surum} doğru");
                    continue;
                }
                match sonuc {
                    Err(Hata::SurumKarisik {
                        dosya,
                        beklenen,
                        gorunen: g,
                    }) => assert_eq!(
                        (dosya.as_str(), beklenen, g),
                        ("klasor/x.fa", surum, gorunen)
                    ),
                    sonuc => panic!("{surum} ← {gorunen}: beklenmeyen {sonuc:?}"),
                }
                assert!(matches!(
                    olustur(surum, &tam_genom(uzunluk), Kapsam::Tum),
                    Err(Hata::SurumKarisik { .. })
                ));
            }
        }
    }

    #[test]
    fn chr1_uyarilari() {
        let g = olustur("hg19", &tam_genom(249_250_620), Kapsam::Ana).unwrap();
        assert_eq!(
            g.uyarilar,
            [Uyari::Chr1Uyumsuz {
                uzunluk: 249_250_620,
                beklenen: 249_250_621
            }]
        );
        let chr1siz: Vec<_> = tam_genom(1).into_iter().skip(1).collect();
        let g = olustur("hg19", &chr1siz, Kapsam::Ana).unwrap();
        assert_eq!(
            g.uyarilar,
            [Uyari::Chr1Yok, Uyari::EksikKromozom(vec!["1"])]
        );
    }

    #[test]
    fn eksik_kromozom_uyarisi() {
        let mut d = tam_genom(248_956_422);
        d.retain(|x| !["chr3", "chrY", "chrM", "chr10"].contains(&x.ad.as_str()));
        let g = olustur("hg38", &d, Kapsam::Ana).unwrap();
        assert_eq!(
            g.uyarilar,
            [Uyari::EksikKromozom(vec!["3", "10", "Y", "M"])]
        );
        let g = olustur("hg38", &tam_genom(248_956_422), Kapsam::Ana).unwrap();
        assert!(g.uyarilar.is_empty());
    }
}

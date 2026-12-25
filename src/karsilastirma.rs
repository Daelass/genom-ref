//! Üç genomun sonucunu birleştirir ve raporun okuyacağı modeli kurar.
//!
//! Oranlar burada, payda denetiminden sonra `Option`'sız hesaplanır; `rapor` yalnız biçimler (plan A-1).

use crate::hata::Hata;
use crate::sayim::{Dizi, Sayim};

/// Girdi sırası sürümü belirler (`docs/conventions.md`, Data rules).
pub const SURUMLER: [&str; 3] = ["hg18", "hg19", "hg38"];

/// Bir referans genomun özeti.
#[derive(Debug, Clone, PartialEq)]
pub struct Genom {
    /// Sürüm etiketi: girdi sırasından gelir, dosya adından değil.
    pub surum: &'static str,
    /// Raporda gösterilen dosya adı.
    pub dosya: String,
    /// Dosyadaki bütün dizilerin toplamı (bu dilimde kapsam filtresi yok).
    pub sayim: Sayim,
    pub dizi_sayisi: usize,
    /// A, T, G, C yüzdeleri; paydası A+T+G+C (BR-1).
    pub yuzdeler: [f64; 4],
    /// GC yüzdesi.
    pub gc: f64,
}

impl Genom {
    /// Dizileri toplar. Hiç A/T/G/C yoksa oran hesaplanamaz: hata.
    pub fn olustur(surum: &'static str, dosya: String, diziler: &[Dizi]) -> Result<Genom, Hata> {
        let mut sayim = Sayim::default();
        for d in diziler {
            sayim += d.sayim;
        }
        let (Some(yuzdeler), Some(gc)) = (sayim.yuzdeler(), sayim.gc()) else {
            return Err(Hata::KesinBazYok { dosya });
        };
        Ok(Genom {
            surum,
            dosya,
            sayim,
            dizi_sayisi: diziler.len(),
            yuzdeler,
            gc,
        })
    }
}

/// Raporun modeli: üç genom, `SURUMLER` sırasında.
#[derive(Debug, Clone, PartialEq)]
pub struct Karsilastirma {
    pub genomlar: [Genom; 3],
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
    fn diziler_toplanir_oranlar_hazir_gelir() {
        let g = Genom::olustur(
            "hg19",
            "x.fa".into(),
            &[dizi("chr1", 1, 1, 0, 0, 5), dizi("chr2", 0, 0, 1, 1, 0)],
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
        match Genom::olustur("hg38", "yalniz_n.fa".into(), &[dizi("chr1", 0, 0, 0, 0, 9)]) {
            Err(Hata::KesinBazYok { dosya }) => assert_eq!(dosya, "yalniz_n.fa"),
            sonuc => panic!("beklenmeyen sonuç: {sonuc:?}"),
        }
    }

    #[test]
    fn surum_sirasi_sabit() {
        assert_eq!(SURUMLER, ["hg18", "hg19", "hg38"]);
    }
}

//! Saf alan modeli: baz sayımı ve oranlar (`docs/domain.md`, BR-1, BR-2).
//!
//! Bu modül dosya, PDF veya komut satırı bilmez (`docs/architecture.md`, kural 1).

use std::ops::AddAssign;

/// Bir dizideki (veya genomdaki) baz sayıları. Büyük/küçük harf ayrımı yapılmaz (BR-2).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Sayim {
    pub a: u64,
    pub t: u64,
    pub g: u64,
    pub c: u64,
    /// Bilinmeyen baz.
    pub n: u64,
    /// N dışındaki IUPAC belirsizlik kodları: R Y S W K M B D H V.
    pub diger: u64,
}

/// Bir FASTA dizi baytının sınıfı.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sinif {
    A,
    T,
    G,
    C,
    N,
    Diger,
    /// Satır sonu, boşluk, sekme: sayılmaz.
    Bosluk,
    /// Dizide bulunmaması gereken karakter (ör. `U`, `-`, `*`, rakam).
    Izinsiz,
}

/// Bir baytı sınıflandırır; küçük harf büyük harfle aynıdır (BR-2).
pub fn sinifla(bayt: u8) -> Sinif {
    match bayt.to_ascii_uppercase() {
        b'A' => Sinif::A,
        b'T' => Sinif::T,
        b'G' => Sinif::G,
        b'C' => Sinif::C,
        b'N' => Sinif::N,
        b'R' | b'Y' | b'S' | b'W' | b'K' | b'M' | b'B' | b'D' | b'H' | b'V' => Sinif::Diger,
        b'\n' | b'\r' | b' ' | b'\t' | 0x0b | 0x0c => Sinif::Bosluk,
        _ => Sinif::Izinsiz,
    }
}

impl Sayim {
    /// Bayt histogramından sayım üretir. İzinsiz bir bayt varsa en küçük değerlisini döndürür.
    pub fn histogramdan(histogram: &[u64; 256]) -> Result<Sayim, u8> {
        let mut s = Sayim::default();
        for (bayt, &adet) in (0u8..=255).zip(histogram.iter()) {
            if adet == 0 {
                continue;
            }
            match sinifla(bayt) {
                Sinif::A => s.a += adet,
                Sinif::T => s.t += adet,
                Sinif::G => s.g += adet,
                Sinif::C => s.c += adet,
                Sinif::N => s.n += adet,
                Sinif::Diger => s.diger += adet,
                Sinif::Bosluk => {}
                Sinif::Izinsiz => return Err(bayt),
            }
        }
        Ok(s)
    }

    /// Kesin bazlar: A+T+G+C — bütün oranların paydası (BR-1).
    pub fn kesin(&self) -> u64 {
        self.a + self.t + self.g + self.c
    }

    /// Sayılan bütün bazlar: kesin + N + diğer.
    pub fn uzunluk(&self) -> u64 {
        self.kesin() + self.n + self.diger
    }

    /// A, T, G, C yüzdeleri (paydası A+T+G+C). Payda sıfırsa `None`.
    pub fn yuzdeler(&self) -> Option<[f64; 4]> {
        let payda = self.kesin();
        (payda > 0).then(|| [self.a, self.t, self.g, self.c].map(|x| yuzde(x, payda)))
    }

    /// GC yüzdesi: (G+C) ÷ (A+T+G+C). Payda sıfırsa `None`.
    pub fn gc(&self) -> Option<f64> {
        let payda = self.kesin();
        (payda > 0).then(|| yuzde(self.g + self.c, payda))
    }
}

/// Tek bölme, en sonda, tam sayılardan (`docs/conventions.md`, Data rules).
fn yuzde(pay: u64, payda: u64) -> f64 {
    100.0 * pay as f64 / payda as f64
}

impl AddAssign for Sayim {
    fn add_assign(&mut self, o: Self) {
        self.a += o.a;
        self.t += o.t;
        self.g += o.g;
        self.c += o.c;
        self.n += o.n;
        self.diger += o.diger;
    }
}

/// FASTA'daki bir dizi: başlıktaki ilk kelime ve sayımı.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dizi {
    pub ad: String,
    pub sayim: Sayim,
}

#[cfg(test)]
mod testler {
    use super::*;

    fn histogram(metin: &[u8]) -> [u64; 256] {
        let mut h = [0u64; 256];
        for &b in metin {
            h[b as usize] += 1;
        }
        h
    }

    fn say(metin: &[u8]) -> Sayim {
        Sayim::histogramdan(&histogram(metin)).expect("geçerli dizi")
    }

    #[test]
    fn br1_payda_yalnizca_kesin_bazlar() {
        // A=2 T=1 G=3 C=4 → payda 10; N ve R paydaya girmez.
        let s = say(b"AATGGGCCCCNNNNR");
        assert_eq!(s.kesin(), 10);
        assert_eq!((s.n, s.diger), (4, 1));
        assert_eq!(s.yuzdeler(), Some([20.0, 10.0, 30.0, 40.0]));
        assert_eq!(s.gc(), Some(70.0));
    }

    #[test]
    fn br2_kucuk_harf_ayni() {
        assert_eq!(say(b"acgtnry"), say(b"ACGTNRY"));
    }

    #[test]
    fn diger_yalniz_iupac_kodlari() {
        let s = say(b"RYSWKMBDHVryswkmbdhv");
        assert_eq!(s.diger, 20);
        assert_eq!(s.uzunluk(), 20);
    }

    #[test]
    fn bosluklar_sayilmaz() {
        assert_eq!(say(b"AC\r\nG T\tA\n"), say(b"ACGTA"));
    }

    #[test]
    fn say_bayt_izinsiz_karakterler() {
        for b in [b'U', b'u', b'-', b'*', b'0', b'9', b'.', b'>'] {
            assert_eq!(sinifla(b), Sinif::Izinsiz, "{}", b as char);
            assert_eq!(Sayim::histogramdan(&histogram(&[b'A', b])), Err(b));
        }
    }

    #[test]
    fn payda_sifirsa_oran_yok() {
        let s = say(b"NNNRY");
        assert_eq!(s.yuzdeler(), None);
        assert_eq!(s.gc(), None);
    }

    #[test]
    fn toplama_tam_sayilarla() {
        let mut s = say(b"AC");
        s += say(b"GTN");
        assert_eq!(
            s,
            Sayim {
                a: 1,
                t: 1,
                g: 1,
                c: 1,
                n: 1,
                diger: 0
            }
        );
    }
}

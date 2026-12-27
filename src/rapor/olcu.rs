//! Gömülü TrueType yazı tipinden metin genişliği (punto): `cmap` (biçim 4) ve `hmtx` (spec 0005, R-8).
//!
//! Sağa hizalama ve genişliğe göre kısaltma için gerekir; PDF kütüphanesi glif genişliği vermez.
//! Okuma sınır denetimlidir: bozuk tabloda `None` döner, hiçbir zaman `panic` etmez (plan R5).
//! Yazı tipinde olmayan karakter `.notdef` (glif 0) ile çizilir; genişliği de onunkidir (plan A-6).

/// Metnin `boy` puntoda genişliği; yazı tipi tabloları okunamazsa `None`.
pub fn genislik(font: &[u8], metin: &str, boy: f32) -> Option<f32> {
    let y = Yazitipi::oku(font)?;
    let mut toplam = 0.0;
    for c in metin.chars() {
        toplam += f32::from(y.ilerleme(y.glif(c)?)?);
    }
    Some(toplam / y.em * boy)
}

struct Yazitipi<'a> {
    veri: &'a [u8],
    em: f32,
    hmtx: usize,
    metrik_sayisi: usize,
    /// cmap biçim 4 alt tablosunun başı.
    alt: usize,
    parca: usize,
}

impl<'a> Yazitipi<'a> {
    fn oku(veri: &'a [u8]) -> Option<Self> {
        let u16_ = |o: usize| oku16(veri, o);
        let tablo = |etiket: &[u8; 4]| -> Option<usize> {
            let sayi = u16_(4)?;
            (0..sayi)
                .map(|i| 12 + 16 * i)
                .find(|&o| veri.get(o..o + 4) == Some(etiket.as_slice()))
                .and_then(|o| oku32(veri, o + 8))
        };
        let (head, hhea, hmtx, cmap) = (
            tablo(b"head")?,
            tablo(b"hhea")?,
            tablo(b"hmtx")?,
            tablo(b"cmap")?,
        );
        let em = f32::from(u16::try_from(u16_(head + 18)?).ok()?);
        let metrik_sayisi = u16_(hhea + 34)?;
        let alt = (0..u16_(cmap + 2)?)
            .map(|i| cmap + 4 + 8 * i)
            .find(|&o| u16_(o) == Some(3) && u16_(o + 2) == Some(1))
            .and_then(|o| oku32(veri, o + 4))
            .map(|ofs| cmap + ofs)?;
        if u16_(alt)? != 4 || em == 0.0 || metrik_sayisi == 0 {
            return None;
        }
        let parca = u16_(alt + 6)? / 2;
        Some(Yazitipi {
            veri,
            em,
            hmtx,
            metrik_sayisi,
            alt,
            parca,
        })
    }

    /// Karakterin glif numarası; yazı tipinde yoksa 0 (`.notdef`).
    fn glif(&self, c: char) -> Option<usize> {
        let u16_ = |o: usize| oku16(self.veri, o);
        let k = c as usize;
        if k > 0xffff {
            return Some(0);
        }
        let son = self.alt + 14;
        let bas = son + 2 + 2 * self.parca;
        let delta = bas + 2 * self.parca;
        let aralik = delta + 2 * self.parca;
        for i in 0..self.parca {
            if u16_(son + 2 * i)? < k {
                continue;
            }
            let ilk = u16_(bas + 2 * i)?;
            if ilk > k {
                return Some(0);
            }
            let ro = u16_(aralik + 2 * i)?;
            let g = if ro == 0 {
                k
            } else {
                let g = u16_(aralik + 2 * i + ro + 2 * (k - ilk))?;
                if g == 0 {
                    return Some(0);
                }
                g
            };
            return Some((g + u16_(delta + 2 * i)?) & 0xffff);
        }
        Some(0)
    }

    fn ilerleme(&self, glif: usize) -> Option<u16> {
        let o = self.hmtx + 4 * glif.min(self.metrik_sayisi - 1);
        u16::try_from(oku16(self.veri, o)?).ok()
    }
}

fn oku16(v: &[u8], o: usize) -> Option<usize> {
    let b = v.get(o..o.checked_add(2)?)?;
    Some(usize::from(u16::from_be_bytes([b[0], b[1]])))
}

fn oku32(v: &[u8], o: usize) -> Option<usize> {
    let b = v.get(o..o.checked_add(4)?)?;
    usize::try_from(u32::from_be_bytes([b[0], b[1], b[2], b[3]])).ok()
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn bozuk_yazitipi_none() {
        assert_eq!(genislik(&[], "a", 10.0), None);
        assert_eq!(genislik(&[0; 64], "a", 10.0), None);
        let mut kesik = super::super::NORMAL.to_vec();
        kesik.truncate(200);
        assert_eq!(genislik(&kesik, "a", 10.0), None);
    }
}

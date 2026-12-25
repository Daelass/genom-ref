//! Düz FASTA dosyalarını belleğe almadan, sabit tamponla akış halinde okur ve dizi başına sayar.
//!
//! Gzip desteği spec 0002'ye kalır. `rapor` ve `karsilastirma`'yı bilmez (`docs/architecture.md`, kural 3).

use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::path::Path;

use crate::hata::Hata;
use crate::sayim::{Dizi, Sayim};

/// Okuma tamponu: 1 MiB.
const TAMPON: usize = 1 << 20;

/// Başlık satırı içeriğinin (`>` ve satır sonu hariç) en fazla uzunluğu (`docs/security.md`).
pub const BASLIK_SINIRI: usize = 64 * 1024;

/// Dosyayı açar ve okur. Hata mesajlarında `yol`'un dosya adı kullanılır.
pub fn dosya_oku(yol: &Path) -> Result<Vec<Dizi>, Hata> {
    let dosya = yol.display().to_string();
    let ham = File::open(yol).map_err(|kaynak| Hata::Okuma {
        dosya: dosya.clone(),
        kaynak,
    })?;
    oku(BufReader::with_capacity(TAMPON, ham), &dosya)
}

/// Bir FASTA akışını okur; `dosya` yalnızca hata mesajları içindir.
pub fn oku<R: BufRead>(mut girdi: R, dosya: &str) -> Result<Vec<Dizi>, Hata> {
    let mut d = Durum::new(dosya);
    loop {
        let blok = match girdi.fill_buf() {
            Ok(b) => b,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(kaynak) => {
                return Err(Hata::Okuma {
                    dosya: dosya.into(),
                    kaynak,
                });
            }
        };
        if blok.is_empty() {
            break;
        }
        let uzunluk = blok.len();
        d.isle(blok)?;
        girdi.consume(uzunluk);
    }
    d.bitir()
}

struct Durum<'a> {
    dosya: &'a str,
    diziler: Vec<Dizi>,
    /// Şu an bir başlık satırının içinde miyiz?
    baslikta: bool,
    baslik: Vec<u8>,
    /// Geçerli dizinin (veya ilk `>`'dan önceki metnin) bayt histogramı.
    histogram: [u64; 256],
    /// En az bir `>` görüldü mü?
    dizi_var: bool,
    /// Son işlenen bayt satır sonu muydu (ya da hiç bayt yok mu)? `>` yalnız satır başında başlıktır.
    satir_basi: bool,
}

impl<'a> Durum<'a> {
    fn new(dosya: &'a str) -> Self {
        Durum {
            dosya,
            diziler: Vec::new(),
            baslikta: false,
            baslik: Vec::new(),
            histogram: [0; 256],
            dizi_var: false,
            satir_basi: true,
        }
    }

    fn isle(&mut self, mut kalan: &[u8]) -> Result<(), Hata> {
        while !kalan.is_empty() {
            let aranan = if self.baslikta { b'\n' } else { b'>' };
            let sinir = memchr::memchr(aranan, kalan);
            let parca = &kalan[..sinir.unwrap_or(kalan.len())];
            if self.baslikta {
                if self.baslik.len() + parca.len() > BASLIK_SINIRI + 1 {
                    // +1: CRLF dosyalarda satır sonundaki '\r' de burada birikir.
                    return Err(self.uzun_baslik());
                }
                self.baslik.extend_from_slice(parca);
            } else {
                for &b in parca {
                    self.histogram[b as usize] += 1;
                }
                self.satir_basi = parca.last().map_or(self.satir_basi, |&b| b == b'\n');
            }
            let Some(i) = sinir else { break };
            if !self.baslikta && !self.satir_basi {
                // Satır ortasındaki '>' başlık değildir: izinsiz karakter olarak sayılır (review M-1).
                self.histogram[b'>' as usize] += 1;
                kalan = &kalan[i + 1..];
                continue;
            }
            if self.baslikta {
                self.baslik_bitti()?;
            } else {
                self.dizi_bitti()?;
                self.dizi_var = true;
            }
            self.baslikta = !self.baslikta;
            // Başlık satır sonuyla bitti: sıradaki bayt satır başında.
            self.satir_basi = !self.baslikta;
            kalan = &kalan[i + 1..];
        }
        Ok(())
    }

    /// Başlık satırı bitti: uzunluğu denetle, sondaki '\r'ı at.
    fn baslik_bitti(&mut self) -> Result<(), Hata> {
        if self.baslik.last() == Some(&b'\r') {
            self.baslik.pop();
        }
        if self.baslik.len() > BASLIK_SINIRI {
            return Err(self.uzun_baslik());
        }
        Ok(())
    }

    /// Yeni bir `>` görüldü ya da akış bitti: biriken diziyi kapat.
    fn dizi_bitti(&mut self) -> Result<(), Hata> {
        let histogram = std::mem::replace(&mut self.histogram, [0; 256]);
        let ad = String::from_utf8_lossy(&self.baslik)
            .split_whitespace()
            .next()
            .unwrap_or("")
            .to_string();
        self.baslik.clear();
        match Sayim::histogramdan(&histogram) {
            Ok(sayim) if self.dizi_var => self.diziler.push(Dizi { ad, sayim }),
            Ok(sayim) if sayim.uzunluk() == 0 => {}
            Ok(_) => {
                return Err(Hata::BaslikOncesiMetin {
                    dosya: self.dosya.into(),
                });
            }
            Err(_) if !self.dizi_var => {
                return Err(Hata::BaslikOncesiMetin {
                    dosya: self.dosya.into(),
                });
            }
            Err(bayt) => {
                return Err(Hata::IzinsizKarakter {
                    dosya: self.dosya.into(),
                    dizi: ad,
                    karakter: bayt.escape_ascii().to_string(),
                });
            }
        }
        Ok(())
    }

    fn bitir(mut self) -> Result<Vec<Dizi>, Hata> {
        if self.baslikta {
            // Dosya, satır sonu olmayan bir başlıkla bitiyor.
            self.baslik_bitti()?;
            self.histogram = [0; 256];
        }
        self.dizi_bitti()?;
        if self.diziler.is_empty() {
            return Err(Hata::DiziYok {
                dosya: self.dosya.into(),
            });
        }
        Ok(self.diziler)
    }

    fn uzun_baslik(&self) -> Hata {
        Hata::UzunBaslik {
            dosya: self.dosya.into(),
            sinir: BASLIK_SINIRI,
        }
    }
}

#[cfg(test)]
mod testler {
    use super::*;

    fn oku_metin(metin: &[u8]) -> Result<Vec<Dizi>, Hata> {
        oku(metin, "deneme.fa")
    }

    /// Küçük tamponla okur: başlık ve dizi tampon sınırlarında bölünür.
    fn oku_parcali(metin: &[u8], boyut: usize) -> Result<Vec<Dizi>, Hata> {
        oku(BufReader::with_capacity(boyut, metin), "deneme.fa")
    }

    fn sayim(a: u64, t: u64, g: u64, c: u64, n: u64, diger: u64) -> Sayim {
        Sayim {
            a,
            t,
            g,
            c,
            n,
            diger,
        }
    }

    #[test]
    fn diziler_ayri_sayilir() {
        let d = oku_metin(b">chr1 aciklama\nACGTacgtNN\nRGG\n>chr2\nTTT\n\n>bos\n").unwrap();
        let adlar: Vec<_> = d.iter().map(|x| x.ad.as_str()).collect();
        assert_eq!(adlar, ["chr1", "chr2", "bos"]);
        assert_eq!(d[0].sayim, sayim(2, 2, 4, 2, 2, 1));
        assert_eq!(d[1].sayim, sayim(0, 3, 0, 0, 0, 0));
        assert_eq!(d[2].sayim, Sayim::default());
    }

    #[test]
    fn tampon_sinirinda_bolunme_sonucu_degistirmez() {
        let metin = b">chr1 uzun bir aciklama satiri\r\nACGTNNRY\r\nacgt\r\n>chr2\r\nGGCC\r\n";
        let beklenen = oku_metin(metin).unwrap();
        for boyut in 1..=metin.len() {
            assert_eq!(
                oku_parcali(metin, boyut).unwrap(),
                beklenen,
                "tampon {boyut}"
            );
        }
    }

    #[test]
    fn crlf_baslik_adini_bozmaz() {
        let d = oku_metin(b">chr1\r\nAC\r\n").unwrap();
        assert_eq!(d[0].ad, "chr1");
        assert_eq!(d[0].sayim, sayim(1, 0, 0, 1, 0, 0));
    }

    #[test]
    fn baslik_64kb_siniri() {
        let tam = [vec![b'>'], vec![b'x'; BASLIK_SINIRI], b"\nACGT\n".to_vec()].concat();
        assert!(oku_metin(&tam).is_ok(), "65536 baytlık başlık geçer");
        let crlf = [
            vec![b'>'],
            vec![b'x'; BASLIK_SINIRI],
            b"\r\nACGT\r\n".to_vec(),
        ]
        .concat();
        assert!(oku_metin(&crlf).is_ok(), "CRLF satır sonu sayılmaz");
        let fazla = [
            vec![b'>'],
            vec![b'x'; BASLIK_SINIRI + 1],
            b"\nACGT\n".to_vec(),
        ]
        .concat();
        assert!(
            matches!(oku_metin(&fazla), Err(Hata::UzunBaslik { .. })),
            "65537 hata"
        );
        let sonsuz = [vec![b'>'], vec![b'x'; 4 * BASLIK_SINIRI]].concat();
        assert!(matches!(
            oku_parcali(&sonsuz, 4096),
            Err(Hata::UzunBaslik { .. })
        ));
    }

    #[test]
    fn br8_dizisiz_dosya_hata() {
        assert!(matches!(oku_metin(b""), Err(Hata::DiziYok { .. })));
        assert!(matches!(oku_metin(b"\n\n  \n"), Err(Hata::DiziYok { .. })));
    }

    #[test]
    fn ilk_baslik_oncesi_metin_hata() {
        assert!(matches!(
            oku_metin(b"ACGT\n>chr1\nACGT\n"),
            Err(Hata::BaslikOncesiMetin { .. })
        ));
        assert!(matches!(
            oku_metin(b"#yorum\n>chr1\nA\n"),
            Err(Hata::BaslikOncesiMetin { .. })
        ));
        assert!(
            oku_metin(b"\n\n>chr1\nA\n").is_ok(),
            "yalnız boş satır sorun değil"
        );
    }

    #[test]
    fn izinsiz_karakter_dizi_adiyla_hata() {
        for b in [b'U', b'-', b'*', b'7'] {
            let metin = [b">chr9\nACG".as_slice(), &[b], b"T\n"].concat();
            match oku_metin(&metin) {
                Err(Hata::IzinsizKarakter { dizi, karakter, .. }) => {
                    assert_eq!(dizi, "chr9");
                    assert_eq!(karakter, (b as char).to_string());
                }
                sonuc => panic!("{}: beklenmeyen sonuç {sonuc:?}", b as char),
            }
        }
    }

    #[test]
    fn satir_ortasindaki_buyuktur_izinsiz() {
        let metin = b">chr1\nACG>TTTT\nGG\n";
        for boyut in 1..=metin.len() {
            match oku_parcali(metin, boyut) {
                Err(Hata::IzinsizKarakter { dizi, karakter, .. }) => {
                    assert_eq!(
                        (dizi.as_str(), karakter.as_str()),
                        ("chr1", ">"),
                        "tampon {boyut}"
                    );
                }
                sonuc => panic!("tampon {boyut}: beklenmeyen sonuç {sonuc:?}"),
            }
        }
        assert!(matches!(
            oku_metin(b"AC>G\n>chr1\nA\n"),
            Err(Hata::BaslikOncesiMetin { .. })
        ));
        assert!(
            oku_metin(b">a\nAC\n>b\nGT\n").is_ok(),
            "satır başındaki > başlıktır"
        );
    }

    #[test]
    fn satir_sonu_olmayan_son_baslik() {
        let d = oku_metin(b">chr1\nAC\n>son").unwrap();
        assert_eq!(d.len(), 2);
        assert_eq!(d[1].ad, "son");
        assert_eq!(d[1].sayim, Sayim::default());
    }
}

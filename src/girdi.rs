//! FASTA dosyalarını belleğe almadan, sabit tamponla akış halinde okur ve dizi başına sayar.
//!
//! Dosya düz veya gzip (tek parçalı, çok parçalı, BGZF) olabilir; gzip uzantıdan değil içerikten
//! (`1f 8b`) tanınır (BR-7, spec 0002). `rapor` ve `karsilastirma`'yı bilmez
//! (`docs/architecture.md`, kural 3).

use std::fs::File;
use std::io::{self, BufRead, BufReader, Read};
use std::path::Path;

use flate2::bufread::MultiGzDecoder;

use crate::hata::Hata;
use crate::sayim::{Dizi, Sayim};

/// Okuma tamponu: 1 MiB.
const TAMPON: usize = 1 << 20;

/// Gzip sihirli baytları (BR-7).
const GZIP_SIHIRLI: [u8; 2] = [0x1f, 0x8b];

/// Başlık satırı içeriğinin (`>` ve satır sonu hariç) en fazla uzunluğu (`docs/security.md`).
pub const BASLIK_SINIRI: usize = 64 * 1024;

/// Dosyayı açar ve okur. Hata mesajlarında `yol`'un dosya adı kullanılır.
pub fn dosya_oku(yol: &Path) -> Result<Vec<Dizi>, Hata> {
    let dosya = yol.display().to_string();
    let ham = File::open(yol).map_err(|kaynak| Hata::Okuma {
        dosya: dosya.clone(),
        kaynak,
    })?;
    ham_oku(ham, &dosya)
}

/// Ham bayt akışını okur: ilk iki bayt `1f 8b` ise gzip olarak açar, değilse düz FASTA okur.
fn ham_oku<R: Read>(mut ham: R, dosya: &str) -> Result<Vec<Dizi>, Hata> {
    // Kısa okumaya dayanıklı: iki bayt ya da akış sonu gelene kadar oku.
    let mut onek = [0u8; 2];
    let mut n = 0;
    while n < onek.len() {
        match ham.read(&mut onek[n..]) {
            Ok(0) => break,
            Ok(k) => n += k,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(kaynak) => {
                return Err(Hata::Okuma {
                    dosya: dosya.into(),
                    kaynak,
                });
            }
        }
    }
    let gzip = onek[..n] == GZIP_SIHIRLI;
    let akis = io::Cursor::new(onek).take(n as u64).chain(ham);
    if gzip {
        gzip_oku(akis, dosya)
    } else {
        oku(BufReader::with_capacity(TAMPON, akis), dosya)
    }
}

/// Alttaki okuyucunun kendi G/Ç hatasını (`Interrupted` hariç) kaydeder: gzip çözücüsünden gelen bir
/// hatanın dosyadan mı yoksa bozuk gzip'ten mi geldiğini ayırmak için (hata türüne güvenilmez).
struct Izleyen<R> {
    ic: R,
    hata: Option<io::Error>,
}

impl<R: Read> Read for Izleyen<R> {
    fn read(&mut self, tampon: &mut [u8]) -> io::Result<usize> {
        match self.ic.read(tampon) {
            Err(e) if e.kind() != io::ErrorKind::Interrupted => {
                let kopya = io::Error::new(e.kind(), e.to_string());
                self.hata = Some(e);
                Err(kopya)
            }
            sonuc => sonuc,
        }
    }
}

/// Gzip akışını bütün parçalarıyla açıp okur. Açılamazsa `Hata::Gzip`, dosya okunamazsa `Hata::Okuma`.
fn gzip_oku<R: Read>(ham: R, dosya: &str) -> Result<Vec<Dizi>, Hata> {
    let izleyen = Izleyen {
        ic: ham,
        hata: None,
    };
    let mut acik = BufReader::with_capacity(
        TAMPON,
        MultiGzDecoder::new(BufReader::with_capacity(TAMPON, izleyen)),
    );
    match oku(&mut acik, dosya) {
        Ok(diziler) => return Ok(diziler),
        Err(Hata::Okuma { .. }) => {}
        Err(icerik) => {
            // Bozuk deflate çoğu kez hatasız ama yanlış baytlara açılır; yalnız parça sonundaki CRC
            // yakalar. İçerik hatası bildirmeden önce akışı sonuna kadar tüket: gzip hatası öncelik
            // alır (plan 0002, M-1). Bellek sabit: tüketilen bayt hiçbir yerde birikmez.
            if io::copy(&mut acik, &mut io::sink()).is_ok() {
                return Err(icerik);
            }
        }
    }
    match acik.into_inner().into_inner().into_inner().hata {
        Some(kaynak) => Err(Hata::Okuma {
            dosya: dosya.into(),
            kaynak,
        }),
        None => Err(Hata::Gzip {
            dosya: dosya.into(),
        }),
    }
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
                    dizi: crate::hata::dizi_adi(&ad),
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
        // Sınır sayıyla sabitlenir: sabit değişirse test düşer (VERIFY round 1, M-1).
        assert_eq!(BASLIK_SINIRI, 65_536);
        let tam = [vec![b'>'], vec![b'x'; 65_536], b"\nACGT\n".to_vec()].concat();
        assert!(oku_metin(&tam).is_ok(), "65536 baytlık başlık geçer");
        let crlf = [vec![b'>'], vec![b'x'; 65_536], b"\r\nACGT\r\n".to_vec()].concat();
        assert!(oku_metin(&crlf).is_ok(), "CRLF satır sonu sayılmaz");
        let fazla = [vec![b'>'], vec![b'x'; 65_537], b"\nACGT\n".to_vec()].concat();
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
    fn uzun_dizi_adi_kisaltilir() {
        // Spec 0004, AC-4: gerçek ayrıştırmada hata mesajındaki ad 100 karakterle sınırlı.
        let ad = "c".repeat(150);
        let metin = format!(">{ad} aciklama\nACGU\n");
        match oku_metin(metin.as_bytes()) {
            Err(Hata::IzinsizKarakter { dizi, .. }) => {
                assert_eq!(dizi, format!("{}…", "c".repeat(99)));
            }
            sonuc => panic!("beklenmeyen sonuç {sonuc:?}"),
        }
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

    // --- gzip (spec 0002) -------------------------------------------------------------------

    use std::io::Write;

    use flate2::{Compression, GzBuilder};

    const ORNEK: &[u8] = b">chr1 aciklama\nAATTGGGCCCNN\nacgtRY\n>chr2\nGGCCAATT\n>bos\n";

    fn gz(metin: &[u8]) -> Vec<u8> {
        let mut k = flate2::write::GzEncoder::new(Vec::new(), Compression::default());
        k.write_all(metin).unwrap();
        k.finish().unwrap()
    }

    fn gz_adli(metin: &[u8]) -> Vec<u8> {
        let mut k = GzBuilder::new()
            .filename("parca.fa")
            .write(Vec::new(), Compression::default());
        k.write_all(metin).unwrap();
        k.finish().unwrap()
    }

    fn gz_ekli(metin: &[u8]) -> Vec<u8> {
        // BGZF'deki gibi FEXTRA alanı: "BC" alt alanı, 2 bayt.
        let mut k = GzBuilder::new()
            .extra(vec![b'B', b'C', 2, 0, 0, 0])
            .write(Vec::new(), Compression::best());
        k.write_all(metin).unwrap();
        k.finish().unwrap()
    }

    fn ham(bayt: &[u8]) -> Result<Vec<Dizi>, Hata> {
        ham_oku(bayt, "deneme.fa.gz")
    }

    #[test]
    fn tek_parcali_gzip_duz_ile_ayni() {
        let duz = ham(ORNEK).unwrap();
        assert_eq!(duz, oku_metin(ORNEK).unwrap(), "düz yol değişmedi");
        assert_eq!(ham(&gz(ORNEK)).unwrap(), duz);
    }

    #[test]
    fn cok_parcali_gzip_duz_ile_ayni() {
        let duz = oku_metin(ORNEK).unwrap();
        // Her (i, j) bölme noktası: parça sınırı dizi ortasına ve başlık ortasına da düşer.
        for i in 1..ORNEK.len() {
            for j in i + 1..ORNEK.len() {
                let bayt = [
                    gz(&ORNEK[..i]),
                    gz_adli(&ORNEK[i..j]),
                    gz_ekli(&ORNEK[j..]),
                    gz(b""), // BGZF'nin dosya sonu bloğu gibi boş parça
                ]
                .concat();
                assert_eq!(ham(&bayt).unwrap(), duz, "bölme {i},{j}");
            }
        }
    }

    fn gzip_hatasi(bayt: &[u8], ne: &str) {
        match ham(bayt) {
            Err(Hata::Gzip { dosya }) => assert_eq!(dosya, "deneme.fa.gz"),
            sonuc => panic!("{ne}: beklenmeyen sonuç {sonuc:?}"),
        }
    }

    #[test]
    fn bozuk_gzip_hatasi() {
        let ilk = gz(&ORNEK[..20]);
        let iyi = [ilk.clone(), gz(&ORNEK[20..])].concat();
        assert!(ham(&iyi).is_ok());
        for uzunluk in 2..iyi.len() {
            if uzunluk == ilk.len() {
                // Tam parça sınırında kesilen dosya, geçerli tek parçalı bir gzip'tir: gzip biçimi
                // bunu ayırt edemez (plan 0002, A-1).
                continue;
            }
            gzip_hatasi(&iyi[..uzunluk], &format!("kesik {uzunluk}"));
        }
        let son = iyi.len();
        // "veri": ilk parçanın sıkıştırılmış verisinin ortası (10 baytlık başlık ile 8 baytlık son ek
        // arası); başlığın MTIME/OS gibi alanları doğrulanmaz, onları bozmak içeriği değiştirmez.
        let veri = 10 + (ilk.len() - 18) / 2;
        for (ne, konum) in [("CRC", son - 8), ("uzunluk", son - 1), ("veri", veri)] {
            let mut bozuk = iyi.clone();
            bozuk[konum] ^= 0xff;
            gzip_hatasi(&bozuk, ne);
        }
        for cop in [&b"x"[..], &[0u8], &[0u8; 512], &[0x1f, 0x8b], b"\n"] {
            gzip_hatasi(&[iyi.as_slice(), cop].concat(), &format!("sondaki {cop:?}"));
        }
    }

    #[test]
    fn crc_hatasi_icerik_hatasindan_once() {
        let metin = b">a\nACUT\n>b\nGG\n";
        let iyi = gz(metin);
        assert!(
            matches!(ham(&iyi), Err(Hata::IzinsizKarakter { .. })),
            "geçerli gzip'te içerik hatası korunur (AC-6)"
        );
        let mut bozuk = iyi.clone();
        let crc = bozuk.len() - 8;
        bozuk[crc] ^= 0xff;
        gzip_hatasi(&bozuk, "CRC'si bozuk, içeriği izinsiz");
        // İkinci parçanın CRC'si bozuk: hata ilk parçanın içeriğinden sonra gelir.
        let ikili = [iyi.clone(), bozuk.clone()].concat();
        gzip_hatasi(&ikili, "ikinci parça bozuk");
    }

    /// Önce verilen baytları, sonra bir G/Ç hatası döndürür.
    struct Bozulan<'a> {
        bayt: &'a [u8],
    }

    impl Read for Bozulan<'_> {
        fn read(&mut self, tampon: &mut [u8]) -> io::Result<usize> {
            if self.bayt.is_empty() {
                return Err(io::Error::other("disk hatası"));
            }
            let n = tampon.len().min(self.bayt.len());
            tampon[..n].copy_from_slice(&self.bayt[..n]);
            self.bayt = &self.bayt[n..];
            Ok(n)
        }
    }

    #[test]
    fn dosya_hatasi_okuma_kalir() {
        let iyi = gz(ORNEK);
        for kesim in [0, 1, 2, 12, iyi.len() / 2] {
            match ham_oku(
                Bozulan {
                    bayt: &iyi[..kesim],
                },
                "x.gz",
            ) {
                Err(Hata::Okuma { kaynak, .. }) => {
                    assert_eq!(kaynak.to_string(), "disk hatası", "kesim {kesim}")
                }
                sonuc => panic!("kesim {kesim}: beklenmeyen sonuç {sonuc:?}"),
            }
        }
    }

    /// Her çağrıda en çok bir bayt verir ve her baytın önünde bir kez `Interrupted` döndürür.
    struct Kesintili<'a> {
        bayt: &'a [u8],
        kesildi: bool,
    }

    impl Read for Kesintili<'_> {
        fn read(&mut self, tampon: &mut [u8]) -> io::Result<usize> {
            if !self.kesildi {
                self.kesildi = true;
                return Err(io::ErrorKind::Interrupted.into());
            }
            self.kesildi = false;
            let Some((&b, kalan)) = self.bayt.split_first() else {
                return Ok(0);
            };
            if tampon.is_empty() {
                return Ok(0);
            }
            tampon[0] = b;
            self.bayt = kalan;
            Ok(1)
        }
    }

    #[test]
    fn kisa_ve_kesintili_okuma_sonucu_degistirmez() {
        let duz = oku_metin(ORNEK).unwrap();
        for bayt in [ORNEK.to_vec(), gz(ORNEK)] {
            let okuyucu = Kesintili {
                bayt: &bayt,
                kesildi: false,
            };
            assert_eq!(ham_oku(okuyucu, "x").unwrap(), duz);
        }
        let mut bozuk = gz(ORNEK);
        let crc = bozuk.len() - 8;
        bozuk[crc] ^= 0xff;
        let okuyucu = Kesintili {
            bayt: &bozuk,
            kesildi: false,
        };
        assert!(
            matches!(ham_oku(okuyucu, "x"), Err(Hata::Gzip { .. })),
            "Interrupted dosya hatası sayılmaz"
        );
    }

    #[test]
    fn bir_ve_iki_bayt() {
        assert!(matches!(ham(&[0x1f]), Err(Hata::BaslikOncesiMetin { .. })));
        gzip_hatasi(&GZIP_SIHIRLI, "yalnız sihirli baytlar");
        assert!(matches!(ham(b""), Err(Hata::DiziYok { .. })));
    }
}

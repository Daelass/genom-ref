//! Kütüphanenin tek hata tipi (`docs/conventions.md`, Error handling). Mesajlar Türkçe ve dosya adını içerir.

use std::io;

/// Hata mesajındaki dizi adının en fazla karakter sayısı (spec 0004, R-2).
pub const DIZI_ADI_SINIR: usize = 100;

/// Dizi adını hata mesajı için kısaltır: sınırı aşarsa ilk `DIZI_ADI_SINIR - 1` karakter ve `…`.
/// Terminal temizliği (`rapor::temiz`) her karakteri tek karakterle değiştirdiğinden, önce kısaltmak
/// "önce temizle, sonra say" ile aynı sonucu verir (spec 0004, G-1; plan R1).
pub fn dizi_adi(ad: &str) -> String {
    if ad.chars().count() <= DIZI_ADI_SINIR {
        ad.into()
    } else {
        ad.chars().take(DIZI_ADI_SINIR - 1).chain(['…']).collect()
    }
}

#[derive(Debug, thiserror::Error)]
pub enum Hata {
    #[error("{dosya}: dosya okunamadı: {kaynak}")]
    Okuma {
        dosya: String,
        #[source]
        kaynak: io::Error,
    },

    #[error("{dosya}: dosyada '>' ile başlayan bir FASTA dizisi yok")]
    DiziYok { dosya: String },

    #[error("{dosya}: dosya '>' başlığıyla başlamıyor; FASTA biçiminde değil")]
    BaslikOncesiMetin { dosya: String },

    #[error("{dosya}: '{dizi}' dizisinde beklenmeyen karakter: '{karakter}'")]
    IzinsizKarakter {
        dosya: String,
        dizi: String,
        karakter: String,
    },

    /// Gzip açılamadı; kütüphanenin İngilizce iletisi bilerek taşınmaz (spec 0002, R-4).
    #[error("{dosya}: gzip açılamadı (bozuk veya kesik dosya)")]
    Gzip { dosya: String },

    #[error("{dosya}: başlık satırı {sinir} baytı aşıyor; dosya bozuk")]
    UzunBaslik { dosya: String, sinir: usize },

    #[error("{dosya}: kromozom {kromozom} dosyada iki kez: {ilk}, {ikinci}")]
    TekrarKromozom {
        dosya: String,
        kromozom: &'static str,
        ilk: String,
        ikinci: String,
    },

    #[error(
        "{dosya}: dosyada ana kromozom (1-22, X, Y, M) yok; dizi adları farklıysa bütün dizileri saymak için --tum-diziler seçeneğini kullanın"
    )]
    AnaKromozomYok { dosya: String },

    #[error(
        "{dosya}: {beklenen} yerine {gorunen} dosyası verilmiş (kromozom 1 uzunluğu {gorunen} ile aynı); sıra hg18 hg19 hg38 olmalı"
    )]
    SurumKarisik {
        dosya: String,
        beklenen: &'static str,
        gorunen: &'static str,
    },

    #[error("{dosya}: dosyada hiç A/T/G/C bazı yok; oran hesaplanamaz")]
    KesinBazYok { dosya: String },

    #[error("{yol}: rapor yazılamadı: {kaynak}")]
    Yazma {
        yol: String,
        #[source]
        kaynak: io::Error,
    },

    #[error("PDF oluşturulamadı: {0}")]
    Pdf(String),

    #[error("{surum}: okuma iş parçacığı beklenmedik biçimde sonlandı")]
    IsParcacigi { surum: String },
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn dizi_adi_sinirlari() {
        let yuz = "a".repeat(100);
        assert_eq!(dizi_adi(&yuz), yuz);
        let yuzbir = "a".repeat(101);
        assert_eq!(dizi_adi(&yuzbir), format!("{}…", "a".repeat(99)));
        assert_eq!(dizi_adi(&yuzbir).chars().count(), 100);
        // Çok baytlı harfler: sınır bayt değil karakter.
        let turkce = "ş".repeat(101);
        assert_eq!(dizi_adi(&turkce), format!("{}…", "ş".repeat(99)));
        assert_eq!(dizi_adi(&"ğ".repeat(100)), "ğ".repeat(100));
        // Denetim karakterli ad: kısaltma sonrası temizlik karakter sayısını değiştirmez (G-1).
        let esc = format!("\u{1b}{}", "b".repeat(100));
        let kisa = dizi_adi(&esc);
        assert_eq!(kisa.chars().count(), 100);
        assert_eq!(crate::rapor::temiz(&kisa), format!("?{}…", "b".repeat(98)));
        assert_eq!(dizi_adi(""), "");
    }
}

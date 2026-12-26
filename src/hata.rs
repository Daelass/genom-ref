//! Kütüphanenin tek hata tipi (`docs/conventions.md`, Error handling). Mesajlar Türkçe ve dosya adını içerir.

use std::io;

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

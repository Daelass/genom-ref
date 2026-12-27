# Architecture

## System overview
genom-ref tek bir Rust crate'idir (`lib` + `bin`): katmanlı, tek yönlü bağımlılıklı bir komut satırı aracı.
Üç referans genom FASTA dosyasını (düz veya gzip) akış halinde okur, baz sayımlarını çıkarır, üç sürümü
karşılaştırır ve bir PDF rapor yazar. Hesap mantığı I/O ve PDF'ten ayrı, saf bir modüldedir; böylece küçük
test verisiyle saniyeler içinde test edilir ve PDF kütüphanesi değişirse yalnız `rapor` etkilenir.
Legacy projede (`ref_gens_ratio/genom-atgc`) hesap ve rapor iç içeydi; bu ayrım yeniden yazmanın ana nedenidir.

```
cli (main.rs) ──► karsilastirma ──► sayim
     │                 ▲              ▲
     ├──► rapor ───────┘              │
     └──► girdi (FASTA/gzip) ─────────┘
```

## Modules / components and ownership

| Module | Single responsibility | Owns |
|---|---|---|
| `sayim` | Saf alan modeli: baz sayımı, oran/GC hesabı, BR-1, BR-2 | `Sayim`, `Dizi` |
| `girdi` | Dosyayı açar, gzip'i içerikten tanır (BR-7), FASTA'yı sabit tamponla akış halinde ayrıştırır | Okuma tamponu, ayrıştırıcı durumu |
| `karsilastirma` | Üç genomun sonucunu birleştirir; kapsam, kromozom adı tanıma, sürüm (chr1) ve tekrar denetimi (BR-3…BR-6); kromozom başına sayım, oran ve hg38 − hg18 farkı; genom oranları ve hg18'e göre değişim (hg19 − hg18, hg38 − hg18); raporun okuyacağı modeli ve uyarıları kurar | `Genom`, `Karsilastirma`, `Kapsam`, `Uyari`, `Oran`, kromozom listesi, sürüm chr1 uzunlukları |
| `rapor` | Karşılaştırma modelinden PDF üretir (özet + genel grafikler + beş kromozom sayfası); yalnızca biçimlendirir ve yerleştirir (Türkçe sayı biçimi, eksen, metin ölçümü dahil); `rapor/kromozom` sayfa modeli ve şekil listesi, `rapor/genel` genel grafikler sayfası (çubuklar, etiket yerleşimi), `rapor/olcu` gömülü yazı tipinden metin genişliği | Sayfa düzeni, gömülü yazı tipi |
| `cli` | Argümanları ayrıştırır, genom başına iş parçacığı açar, modülleri bağlar, çıkış kodu | `clap` tanımları |
| `Hata` (lib kökü) | Tipli hata enum'u (`thiserror`) | Hata türleri |

## Communication rules
- Doğrudan fonksiyon çağrısı; olay/mesaj yok. Bağımlılık yalnızca diyagramdaki ok yönünde.
- Modüller arası veri, `sayim`/`karsilastirma` tipleriyle taşınır; ham bayt `girdi`'nin dışına çıkmaz.
- Paralellik yalnız `cli`'de: her genom kendi iş parçacığında (`std::thread::scope`) okunur.

## Forbidden dependencies (make them testable)
1. `sayim` hiçbir iç modülü ve hiçbir I/O'yu kullanmaz: `std::fs`, `std::io::Read` uygulamaları, `flate2`,
   `krilla`, `clap` yasak.
2. `rapor`, `girdi`'yi çağırmaz ve hesap yapmaz (oranlar `karsilastirma` modelinden hazır gelir).
3. `girdi`, `rapor` veya `karsilastirma`'yı bilmez.
4. `clap` yalnız `cli`'de (`src/main.rs`) kullanılır.
`tests/mimari.rs`, yorum dışındaki kaynak satırlarında yasak adları arayarak bu kuralları denetler; `rapor`'un hesap
yapmaması gözden geçirmede denetlenir.

## Deliberately out of scope
- `.2bit` ve BAM/VCF girdileri; dört veya daha fazla genom; ağdan indirme.
- Kromozom dışı istatistikler (k-mer, CpG, pencere bazlı GC) — ileride ayrı spec.
- Grafik arayüz.

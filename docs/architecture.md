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
| `sayim` | Saf alan modeli: baz sayımı, oran/GC hesabı, kromozom adı tanıma, BR-1…BR-6 | `Sayim`, `Dizi`, kromozom listesi, sürüm chr1 uzunlukları |
| `girdi` | Dosyayı açar, gzip'i içerikten tanır (BR-7), FASTA'yı sabit tamponla akış halinde ayrıştırır | Okuma tamponu, ayrıştırıcı durumu |
| `karsilastirma` | Üç genomun sonucunu birleştirir, farkları hesaplar, raporun okuyacağı modeli kurar | `Genom`, karşılaştırma modeli |
| `rapor` | Karşılaştırma modelinden PDF üretir; yalnızca biçimlendirir (Türkçe sayı biçimi dahil) | Sayfa düzeni, gömülü yazı tipi |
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
Bir mimari testi (`tests/` altında, kaynak dosyalarındaki `use` satırlarını tarayan) bu kuralları doğrular —
walking skeleton ile eklenir.

## Deliberately out of scope
- `.2bit` ve BAM/VCF girdileri; dört veya daha fazla genom; ağdan indirme.
- Kromozom dışı istatistikler (k-mer, CpG, pencere bazlı GC) — ileride ayrı spec.
- Grafik arayüz.

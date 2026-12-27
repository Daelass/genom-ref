# genom-ref

İnsan referans genomunun üç sürümünü (hg18, hg19, hg38) A, T, G, C ve GC oranları bakımından karşılaştırıp
PDF rapor üreten bir Rust komut satırı aracı.

- Girdi: her sürüm için bir FASTA dosyası, düz (`.fa`) veya gzip (`.fa.gz`, çok parçalı dahil).
- Çıktı: 7 sayfalık PDF — özet tablo, genel grafikler ve A, T, G, C, GC için birer kromozom sayfası.
- Dosyalar akış halinde okunur, genom belleğe alınmaz. Program çalışırken ağa çıkmaz.

## Kurulum

Rust 1.93 ve bir C bağlayıcı (ör. `gcc`) gerekir. Repo kökünde:

```sh
cargo build --release --locked
```

Program `target/release/genom-ref` olarak oluşur. Gerçek genomlarda `--release` kullanın; debug derleme çok yavaştır.

## Girdi dosyaları

Genom dosyaları repoda yoktur. UCSC'den indirilebilir (her biri yaklaşık 1 GB):

- [hg18.fa.gz](https://hgdownload.soe.ucsc.edu/goldenPath/hg18/bigZips/hg18.fa.gz)
- [hg19.fa.gz](https://hgdownload.soe.ucsc.edu/goldenPath/hg19/bigZips/hg19.fa.gz)
- [hg38.fa.gz](https://hgdownload.soe.ucsc.edu/goldenPath/hg38/bigZips/hg38.fa.gz)

"Analysis set" dosyaları aynı değildir: bazı bölgeleri N ile kapatılmıştır ve farklı sonuç verir.

## Kullanım

Dosyalar hg18, hg19, hg38 sırasıyla verilir:

```sh
target/release/genom-ref hg18.fa.gz hg19.fa.gz hg38.fa.gz -o rapor.pdf
```

| Seçenek | Anlamı |
|---|---|
| `-o`, `--cikti <dosya>` | PDF dosyası (varsayılan `atgc_raporu.pdf`); varsa üzerine yazılır |
| `--tum-diziler` | Yalnız ana kromozomları (1–22, X, Y, M) değil, dosyadaki bütün dizileri sayar |
| `-h`, `--help` | Yardım |

Kısa özet standart çıktıya, uyarılar standart hataya yazılır. Çıkış kodu: 0 başarı, 1 çalışma hatası, 2 yanlış argüman.

## Nasıl hesaplanır?

- Oranların paydası A+T+G+C toplamıdır; N ve diğer belirsizlik kodları ayrı raporlanır.
- Küçük harfli (tekrar maskeli) bazlar büyük harfle aynı sayılır.
- Kromozom 1 uzunluğu başka bir sürüme aitse program hata verir: dosyalar karışmış demektir.

Kuralların tamamı: [docs/domain.md](docs/domain.md).

## Geliştirme

`./scripts/check` biçim, lint, gizlilik taraması ve testleri çalıştırır. Built with ANEW v2.6.0 — the rules are in
[AGENTS.md](AGENTS.md).

## Lisans

genom-ref'in kendi kodu ve belgeleri, tercihinize göre [MIT](LICENSE-MIT) veya [Apache-2.0](LICENSE-APACHE) lisansıyla
kullanılabilir. Repodaki üçüncü taraf içerik kendi lisansındadır:

- [ANEW](https://github.com/engindemirog/ai-native-engineering-workspace) v2.6.0 şablonundan gelen süreç dosyaları
  (`scripts/`, `workflows/`, `prompts/`, `adapters/`, `.claude/` ile `docs/` ve `specs/` altındaki şablon dosyaları):
  MIT, © 2026 Engin Demiroğ ([LICENSE-ANEW](LICENSE-ANEW)).
- Gömülü Liberation Sans yazı tipi: SIL OFL 1.1 ([fonts/LICENSE.txt](fonts/LICENSE.txt)).

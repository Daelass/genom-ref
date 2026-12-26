# Spec 0002 — gzip ve çok parçalı gzip girdi (BR-7)

- Status: Shipped
- Mode: lite
- Plan: `specs/plans/0002-plan.md`
- Self-critique: done

## Intent
Araştırmacı, UCSC'den indirdiği referans genomları (`hg18.fa.gz`, `hg19.fa.gz`, `hg38.fa.gz`; ~1 GB
sıkıştırılmış, ~3 GB açık) önce açmak zorunda kalmadan araca vermek istiyor. UCSC dosyaları çok parçalı
gzip'tir ve yalnız ilk parçayı okuyup sessizce duran bir okuyucu yanlış oranlar üretir; bu dilimin ana
amacı bu hatayı imkânsız kılmaktır. Düz FASTA okuma (0001) aynen sürer: her dosya kendi başına düz veya
gzip olabilir. Başarı: aynı içeriğin düz, tek parçalı gzip ve çok parçalı gzip halleri bire bir aynı
sayımları verir; bozuk veya kesik gzip açık bir hatayla durur. Bilerek yapılmayanlar: başka sıkıştırma
biçimleri, kromozom kapsamı ve sürüm denetimi (0003), gerçek genomlarla legacy karşılaştırması (0005).

## Requirements
- R-1: Her girdi dosyası için gzip olup olmadığı uzantıdan değil içerikten anlaşılır: ilk iki bayt `1f 8b`
  ise gzip, değilse düz FASTA (BR-7). Üç dosya birbirinden bağımsız tanınır (karışık girdi geçerlidir).
- R-2: Gzip dosyası tek parçalı, çok parçalı (art arda eklenmiş gzip parçaları) veya BGZF olabilir; bütün
  parçalar sırayla açılır ve tek bir FASTA akışı olarak okunur.
- R-3: Açılan içerik düz FASTA ile aynı kurallarla okunur ve sayılır (0001 R-2, R-3; BR-1, BR-2, BR-8;
  64 KB başlık sınırı; izinsiz karakter). Düz FASTA davranışı değişmez.
- R-4: Bozuk gzip — kesik dosya, bütünlük (CRC/uzunluk) hatası, bozuk sıkıştırılmış veri ya da son parçadan
  sonra gzip olmayan bayt (sıfır dolgu dahil) — 0001 R-7'deki gibi sonlanır: `Hata: <dosya>: gzip açılamadı
  (bozuk veya kesik dosya)` biçiminde Türkçe mesaj standart hataya (kütüphanenin İngilizce iletisi gösterilmez),
  çıkış kodu 1, hiçbir PDF (yarım da) oluşmaz. Hiçbir bozuk girdi `panic` üretmez.
- R-5: Rapor ve konsol çıktısı değişmez: dosya adı verildiği gibi yazılır; sıkıştırma bilgisi gösterilmez.
- R-6: Okuma akış halinde kalır: ne sıkıştırılmış ne açılmış içerik bütünüyle belleğe alınır.

## User experience
none — no user interface (komut satırı aracı; akış 0001 ile aynı:
`genom-ref <hg18> <hg19> <hg38> [-o rapor.pdf]`, her argüman düz veya gzip FASTA).

## Constraints & out of scope
- Teknoloji ve modül sınırları: `docs/architecture.md` (gzip tanıma ve açma `girdi`'nin işi),
  `docs/conventions.md` Known traps (tek parçalı okuyucu tuzağı).
- Kapsam dışı: bzip2, xz, zstd, `.2bit` için özel tanıma yok — bu dosyalar mevcut hatalarla (ör. izinsiz
  karakter, ilk `>`'dan önce metin) durur · açılan boyuta sınır yok · hız hedefi yok · B-2 (terminale giden
  metnin temizlenmesi) 0003'e kalır · gerçek genom dosyalarıyla deneme 0005'e kalır.
- Test verisi birkaç KB'lık elle hazırlanmış örneklerdir; genom dosyası repoya girmez (`docs/security.md`).

## Acceptance criteria
- [x] AC-1 — Düz FASTA okuma sürer: 0001'in kabul testleri değişmeden yeşil kalır.
- [x] AC-2 — Aynı FASTA içeriğinin tek parçalı gzip hali, düz haliyle aynı sayımları ve aynı yüzdeleri verir
  (rapor tablosu ve konsol özeti; dosya adı dışında).
- [x] AC-3 — Aynı içeriğin en az üç parçaya bölünüp ayrı ayrı sıkıştırılarak art arda eklenmiş (çok parçalı)
  hali, düz haliyle aynı sayımları verir; parça sınırı bir dizinin ortasına ve bir başlık satırının ortasına
  da düşer. Parçalardan biri başlığında dosya adı alanı (FNAME), biri ek alan (FEXTRA, BGZF'deki gibi) taşır;
  en sonda içeriği boş bir parça (BGZF'nin dosya sonu bloğu gibi) bulunur ve sonucu değiştirmez.
- [x] AC-4 — Gzip tanıma içerikten yapılır: gzip içerikli ama `.fa` uzantılı dosya gzip olarak, düz metin
  içerikli ama `.fa.gz` uzantılı dosya düz olarak okunur ve ikisi de doğru sayımları verir.
- [x] AC-5 — Karışık girdi: biri düz, ikisi gzip (biri çok parçalı) üç dosyayla çalışma çıkış kodu 0 ile
  biter ve rapor, üç düz eşiyle çalışmanın raporuyla aynı sayıları gösterir.
- [x] AC-6 — Açılan içeriğe düz FASTA kuralları uygulanır: hiç `>` içermeyen gzip (BR-8), boş içerikli gzip,
  izinsiz karakter içeren gzip ve 64 KB'ı aşan başlık içeren gzip, düz eşleriyle aynı türden `Hata:` ile ve
  çıkış kodu 1 ile sonlanır.
- [x] AC-7 — Bozuk gzip: kesik dosya (sondan bayt kırpılmış), CRC'si bozulmuş dosya, sıkıştırılmış verisi
  bozulmuş dosya ve son parçadan sonra gzip olmayan bayt içeren dosya — her birinde dosya adını içeren
  Türkçe `Hata:` mesajı, çıkış kodu 1 ve hiçbir PDF (yarım da) oluşmaz.
- [x] AC-8 — Yalnız `1f 8b` baytlarından ibaret (2 bayt) dosya gzip sayılır ve AC-7'deki gzip hatasını verir;
  yalnız `1f` (1 bayt) olan dosya düz sayılır ve "ilk `>`'dan önce metin" hatasını verir. İkisi de `panic`
  üretmeden çıkış kodu 1 ile sonlanır ve PDF oluşmaz.

## Definition of Done
- [x] Every acceptance criterion mapped to proof (test or reproducible observation)
- [x] `scripts/check` green
- [x] Independent review done; real findings fixed, noise rejected with written rationale, deferred ones in `specs/backlog.md`
- [x] Docs / ADRs updated if behavior or architecture changed
- [x] Spec moved to `specs/done/` (it becomes immutable there)

## Scorecard (fill at ship — honest numbers make the process improvable)
| Metric | Value |
|---|---|
| Spec revisions | 0 (self-critique G-1…G-4 onaydan önce işlendi) |
| Fix rounds | 1 (review round 1 → fix-1) |
| Review findings: real / noise / deferred | 1 / 2 / 0 (review + VERIFY; ayrıca plan check: 5 real, 3 noise) |
| Regressions introduced | 0 |
| Bugs escaped to production | 0 (henüz sürüm yok) |

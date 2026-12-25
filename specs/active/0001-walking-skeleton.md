# Spec 0001 — walking skeleton: üç FASTA'dan tek sayfalık PDF

- Status: In progress
- Mode: lite
- Plan: `specs/plans/0001-plan.md`
- Self-critique: done

## Intent
Araştırmacı, üç referans genom dosyasını (hg18, hg19, hg38) tek komutla verip A/T/G/C ve GC oranlarını
yan yana gösteren bir PDF almak istiyor. Bu ilk dilim, aracın uçtan uca çalıştığını kanıtlar: komut satırı,
FASTA okuma, sayım, oran hesabı, PDF yazma ve doğrulama komutunun (`scripts/check`) gerçek adımları.
Başarı: elle hesaplanmış küçük örnek dosyalarda raporun ve konsol özetinin doğru oranları göstermesi ve
`scripts/check`'in iki profilde de yeşil olması. Bilerek yapılmayanlar: gzip girdi, kromozom kapsamı ve ad
tanıma, sürüm denetimi, grafikli çok sayfalı rapor, gerçek genomlarla legacy karşılaştırması — sonraki
spec'lere kalır.

## Requirements
- R-1: Araç, sırasıyla hg18, hg19 ve hg38'e ait üç düz (sıkıştırılmamış) FASTA dosyasını konum argümanı olarak
  alır; sürüm etiketi dosya adından değil sıradan gelir.
- R-2: Her dosyadaki **tüm** diziler sayılır (kapsam filtresi bu dilimde yok): A, T, G, C, N ve "diğer"
  (yalnızca `R Y S W K M B D H V`, büyük veya küçük harf). Satır sonları ve boşluklar (`\n`, `\r`, boşluk, sekme)
  baz sayılmaz. Başlığı olup bazı olmayan dizi geçerlidir ve sıfır baz olarak sayılır.
- R-3: Oranlar BR-1'e göre hesaplanır (payda A+T+G+C); küçük harf büyük harfle aynı sayılır (BR-2).
- R-4: Araç tek sayfalık bir PDF yazar. Sayfada başlık ve her genom için bir satır bulunur: sürüm etiketi,
  dosya adı, A %, T %, G %, C %, GC %, kesin baz sayısı (A+T+G+C), N sayısı, diğer sayısı. Yüzdeler 4 ondalık
  basamakla, sayılar Türkçe biçimde (binlik nokta, ondalık virgül).
- R-5: Çıktı yolu `-o <yol>` ile verilir; verilmezse çalışma klasöründe `atgc_raporu.pdf`.
- R-6: Başarılı çalışmada konsola her genom için bir özet satırı ve son olarak raporun yolu yazılır.
- R-7: Hatalı durumda araç Türkçe, dosya adını içeren bir `Hata: …` mesajını standart hataya yazar ve PDF
  yazmaz (yarım dosya da bırakmaz). Çıkış kodu: çalışma hatasında 1, argüman hatasında 2.
- R-8: Aynı girdiler her çalıştırmada bayt bayt aynı PDF'i üretir (rapor değişken zaman damgası taşımaz).

## User experience
none — no user interface (komut satırı aracı; akış: `genom-ref <hg18.fa> <hg19.fa> <hg38.fa> [-o rapor.pdf]`
→ PDF + konsol özeti, ya da `Hata: …`). PDF'in görsel düzeni SHIP'te insan tarafından incelenir.

## Constraints & out of scope
- Teknoloji, modül sınırları ve kurallar: `docs/architecture.md`, `docs/conventions.md` (Rust 1.93, edition
  2024, sabitlenmiş araç zinciri).
- Bu dilimle `scripts/check.conf`'taki planlı adımlar etkinleşir ve residue testi iki profilde çalışır.
- Kapsam dışı (sonraki spec önerileri): 0002 gzip ve çok parçalı gzip (BR-7) · 0003 ana kromozom kapsamı,
  ad tanıma, sürüm ve tekrar denetimi (BR-3…BR-6) · 0004 legacy düzeyinde grafikli rapor · 0005 gerçek
  genomlarla legacy karşılaştırma testi.
- Performans hedefi yok; ancak okuma akış halinde olmalı (dosya belleğe alınmaz, `docs/conventions.md`).

## Acceptance criteria
- [ ] AC-1 — Üç geçerli küçük FASTA ve `-o` ile çalıştırıldığında çıkış kodu 0'dır; belirtilen yolda tek sayfalık,
  açılabilen bir PDF oluşur ve sayfada hg18, hg19, hg38 satırları bu sırayla yer alır.
- [ ] AC-2 — Elle hesaplanmış bir örnekte (N içeren) raporda ve konsol özetinde A, T, G, C ve GC yüzdeleri
  paydası A+T+G+C olan değerlerdir, 4 ondalık basamakla ve virgülle yazılır (BR-1).
- [ ] AC-3 — Yalnızca harf büyüklüğü farklı iki dosya aynı sayımları ve aynı yüzdeleri verir (BR-2).
- [ ] AC-4 — N ve diğer kodlar (ör. R, Y) ayrı sayılarak raporlanır; `\r\n` satır sonlu dosya `\n` satır
  sonlu eşiyle aynı sayımları verir.
- [ ] AC-5 — Kesin baz sayısı 1.000'i aşan bir örnekte rapor sayıyı binlik noktayla yazar (ör. `1.234`).
- [ ] AC-6 — `-o` verilmediğinde rapor çalışma klasörüne `atgc_raporu.pdf` adıyla yazılır.
- [ ] AC-7 — Şu durumların her birinde standart hataya ilgili dosya adını içeren Türkçe `Hata:` mesajı
  yazılır, çıkış kodu 1'dir ve hiçbir PDF (yarım da) oluşmaz: dosya yok · dosyada hiç `>` dizisi yok (BR-8) ·
  ilk `>`'dan önce boşluk dışı metin var · dizide izinsiz karakter var (ör. `U`, `-`, `*`, rakam) · dosyada hiç
  A/T/G/C yok (payda sıfır) · başlık satırı 64 KB'ı aşıyor · çıktı klasörü yok veya yazılamıyor. Argüman sayısı
  üçten farklıysa çıkış kodu 2'dir ve PDF oluşmaz.
- [ ] AC-8 — Aynı girdilerle iki kez üretilen PDF'ler bayt bayt aynıdır.
- [ ] AC-9 — `./scripts/check` (full) ve `./scripts/check --fast` biçim, lint, birim ve entegrasyon adımlarını
  gerçekten çalıştırır ve yeşildir; residue testi iki profilde temizdir.

## Definition of Done
- [ ] Every acceptance criterion mapped to proof (test or reproducible observation)
- [ ] `scripts/check` green
- [ ] Independent review done; real findings fixed, noise rejected with written rationale, deferred ones in `specs/backlog.md`
- [ ] Docs / ADRs updated if behavior or architecture changed
- [ ] Spec moved to `specs/done/` (it becomes immutable there)

## Scorecard (fill at ship — honest numbers make the process improvable)
| Metric | Value |
|---|---|
| Spec revisions | 0 (self-critique onaydan önce işlendi) |
| Fix rounds | 2 (review round 1 → fix-1; VERIFY round 1 → fix-2) |
| Review findings: real / noise / deferred | 7 / 5 / 1 (review + VERIFY; ayrıca plan check: 6 real, 2 noise, 1 investigate, 1 deferred) |
| Regressions introduced | 0 |
| Bugs escaped to production | 0 (henüz sürüm yok) |

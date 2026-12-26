# Spec 0003 — ana kromozom kapsamı, ad tanıma, sürüm ve tekrar denetimi (BR-3…BR-6)

- Status: Shipped
- Mode: lite
- Plan: `specs/plans/0003-plan.md`
- Self-critique: done

## Intent
Araştırmacı, gerçek UCSC dosyalarındaki yüzlerce yan diziyi (`_random`, `chrUn_…`, `_alt`, `_hap`) dışarıda
bırakıp yalnız ana kromozomları (1–22, X, Y, M) karşılaştırmak istiyor; bu diziler sürümden sürüme değiştiği
için oranları çarpıtır. Araç kromozom adlarını UCSC (`chr1`), Ensembl (`1`) ve RefSeq (`NC_000001.11`)
biçimlerinde tanır ve iki yaygın hatayı yakalar: dosyaların yanlış sırayla verilmesi (chr1 uzunluğu başka bir
sürümünkiyle aynı) ve aynı kromozomun bir dosyada iki kez geçmesi. Kesin olmayan durumlar (chr1 uzunluğu hiçbir
sürüme uymuyor, chr1 yok, eksik kromozom) çalışmayı durdurmaz ama görünür bir uyarı üretir. Başarı: varsayılan
çalıştırmada yalnız ana kromozomlar sayılır ve hariç kalanlar raporda görünür; `--tum-diziler` ile bütün diziler
sayılır. Bilerek yapılmayanlar: kromozom başına tablo/grafik (0004), gerçek genomlarla legacy karşılaştırması
(0005), terminale giden metnin temizlenmesi (B-2, ayrı küçük spec).

## Requirements
- R-1 (BR-3): Varsayılan kapsam ana kromozomlardır: 1–22, X, Y, M (25 adet). Kapsam dışındaki diziler sayıma
  girmez; adetleri ve toplam uzunlukları (A+T+G+C+N+diğer) "hariç" olarak raporlanır. `--tum-diziler` seçeneğiyle dosyadaki
  bütün diziler sayılır ve hariç dizi kalmaz.
- R-2 (BR-4): Bir dizinin kromozomu, başlığın ilk sözcüğünden (0001 R-2'deki ad) şu kurallarla tanınır; harf
  büyüklüğü duyarlıdır:
  - `chrN` ve `N`, N ∈ {1…22, X, Y, M}; `MT` ve `chrMT` = M.
  - RefSeq `NC_<sayı>[.<sürüm>]` (legacy ile aynı: `NC_`'den sonra ilk `.`'ya kadar olan kısım sayı olarak
    okunur, baştaki sıfırlar önemsizdir): 1…22 → 1…22, 23 → X, 24 → Y, 12920 ve 1807 → M; başka her sayı
    veya sayı olmayan kısım ana kromozom değildir. Sürüm eki zorunlu değildir (`NC_000001` de tanınır).
  - Bunların dışındaki her ad (ör. `CHR1`, `chrx`, `chr1_random`, `chrUn_KI270302v1`, `NT_187361.1`) ana
    kromozom değildir.
- R-3 (BR-6): Aynı ana kromozom bir dosyada iki kez geçerse — adları farklı olsa da (`chr1` ve `1`) — çalışma
  hatayla durur. Ana kromozom olmayan dizilerin tekrarı denetlenmez. Denetim `--tum-diziler` ile de geçerlidir. Mesaj dosyayı,
  kromozomu ve iki dizinin adını içerir (ör. `kromozom 1 dosyada iki kez: chr1, 1`).
- R-4: Bir dosyada hiç ana kromozom yoksa (varsayılan kapsamda) çalışma hatayla durur ve mesaj `--tum-diziler`
  seçeneğini önerir. Ana kromozomlar var ama hiçbirinde A/T/G/C yoksa 0001'deki "hiç A/T/G/C yok" hatası
  geçerlidir (hariç dizilerdeki bazlar paydaya girmez).
- R-5 (BR-5, iki kademe): Sürüm başına beklenen chr1 uzunluğu (A+T+G+C+N+diğer): hg18 = 247.249.719,
  hg19 = 249.250.621, hg38 = 248.956.422.
  - Dosyanın chr1 uzunluğu **başka bir sürümün** beklenen uzunluğuna eşitse çalışma hatayla durur; mesaj dosyayı,
    beklenen sürümü ve dosyanın göründüğü sürümü söyler ve doğru sırayı (`hg18 hg19 hg38`) hatırlatır.
  - chr1 uzunluğu hiçbir sürüme uymuyorsa veya dosyada chr1 yoksa çalışma sürer, uyarı verilir.
  - Denetim `--tum-diziler` ile de geçerlidir.
- R-6: Eksik ana kromozomlar (dosyada bulunmayanlar) uyarıyla listelenir; çalışma sürer.
- R-7: Uyarılar başarılı çalışmada standart hataya `Uyarı: <sürüm>: …` satırları olarak yazılır ve PDF'te bir
  "Uyarılar" bölümünde gösterilir; çıkış kodu 0 kalır. Hata ile biten çalışmada yalnız `Hata: …` mesajı yazılır
  (uyarı yazılmaz), 0001 R-7'deki gibi çıkış kodu 1 ve PDF yok. Uyarı olmayan çalışmada standart hata boştur ve
  PDF'te "Uyarılar" bölümü yoktur. Uyarıların sırası belirlenimcidir: sürüm sırası (hg18, hg19, hg38), her
  sürümde önce chr1 uyarısı, sonra eksik kromozomlar. Uyarılarla da rapor tek sayfa kalır; uzun satırlar
  sayfa içinde kaydırılır.
- R-8: Rapor: sayı tablosuna "Hariç dizi" (adet) ve "Hariç uzunluk" (baz, binlik noktalı) sütunları eklenir;
  alt başlık kapsamı söyler — varsayılan: "ana kromozomlar (1–22, X, Y, M) sayıldı", `--tum-diziler`: "dosyadaki
  bütün diziler sayıldı". Konsol özet satırları (0001 R-6) biçim olarak değişmez; değerleri kapsamdaki dizilerden
  gelir.
- R-9: Değişmez: kapsamdaki dizilerin uzunlukları toplamı = A+T+G+C+N+diğer; kapsam + hariç uzunluk = dosyadaki
  bütün dizilerin uzunluğu. Gzip ve düz FASTA okuma (0001, 0002) aynen sürer.

## User experience
none — no user interface (komut satırı aracı; akış: `genom-ref <hg18> <hg19> <hg38> [-o rapor.pdf]
[--tum-diziler]` → PDF + konsol özeti (+ varsa `Uyarı:` satırları), ya da `Hata: …`). PDF'in görsel düzeni
(yeni sütunlar, Uyarılar bölümü) SHIP'te insan tarafından incelenir.

## Constraints & out of scope
- Teknoloji ve modül sınırları: `docs/architecture.md` (kapsam ve sürüm denetimi `karsilastirma`'nın işi;
  `rapor` hesap yapmaz).
- `docs/domain.md` BR-5 metni iki kademeli kurala göre güncellenir (bu spec'in onayıyla).
- Varsayılan kapsamın değişmesi 0001/0002 testlerinden bazılarının beklentisini bilinçli olarak değiştirir;
  plan her birini ad ad listeler, hiçbir test gevşetilmez veya silinmez.
- Kapsam dışı: kromozom başına tablo/grafik (0004) · gerçek genomlarla deneme (0005) · B-2 terminal çıktısı
  temizliği (ayrı spec) · büyük-küçük harf duyarsız ad tanıma · Ensembl/RefSeq dışındaki adlandırmalar.

## Acceptance criteria
- [x] AC-1 — Varsayılan kapsam: ana kromozomlar ve yan diziler (`chr1_random`, `chrUn_…`, `chr6_apd_hap1`)
  içeren bir dosyada yalnız ana kromozomlar sayılır; raporda "Dizi" yalnız ana kromozom adedini, "Hariç dizi" ve
  "Hariç uzunluk" yan dizilerin adedini ve toplam uzunluğunu gösterir; alt başlık "ana kromozomlar (1–22, X, Y,
  M) sayıldı" der.
- [x] AC-2 — `--tum-diziler` ile aynı dosyada bütün diziler sayılır, "Hariç dizi" 0 ve "Hariç uzunluk" 0'dır,
  alt başlık "dosyadaki bütün diziler sayıldı" der; konsol özetindeki yüzdeler bütün dizilerden hesaplanır.
- [x] AC-3 — Ad tanıma: aynı içeriğin UCSC (`chr1`…), Ensembl (`1`…, `MT`) ve RefSeq (`NC_000001.11`…,
  `NC_000023`, `NC_000024`, `NC_012920.1`) adlı halleri aynı sayımları ve aynı hariç değerlerini verir;
  `NC_001807.4` M sayılır; `CHR1`, `chrx`, `chr1_random`, `NT_187361.1`, `NC_000025.1` ana kromozom sayılmaz.
- [x] AC-4 — Tekrar: aynı dosyada `chr1` iki kez, `chr1` ve `1`, ya da `chrM` ve `MT` geçerse — varsayılan
  kapsamda ve `--tum-diziler` ile — dosya adını ve kromozomu içeren Türkçe `Hata:`, çıkış kodu 1, PDF yok.
  `chrUn_x` iki kez geçmesi hata değildir.
- [x] AC-5 — Hiç ana kromozom içermeyen dosya varsayılan kapsamda dosya adını içeren ve `--tum-diziler`'i
  öneren `Hata:` ile, çıkış kodu 1 ile biter; aynı dosya `--tum-diziler` ile başarıyla sayılır.
- [x] AC-6 — Sıra karışıklığı: hg19 konumundaki dosyanın chr1 uzunluğu hg38'in beklenen uzunluğuna (248.956.422)
  eşitse dosya adını, "hg19" ve "hg38"i içeren `Hata:`, çıkış kodu 1, PDF yok; üç sürüm için de her yanlış
  eşleşme aynı biçimde hata verir.
- [x] AC-7 — chr1 uzunluğu doğru sürümle tutan dosyada chr1 uyarısı yoktur; hiçbir sürüme uymayan uzunlukta ve
  chr1'siz dosyada `Uyarı: <sürüm>: …` standart hataya ve PDF'in "Uyarılar" bölümüne yazılır, çıkış kodu 0'dır,
  PDF oluşur.
- [x] AC-8 — Eksik ana kromozomlar `Uyarı: <sürüm>: …` satırında, kromozom sırasıyla (1…22, X, Y, M) listelenir;
  25 ana kromozomun hepsi ve chr1 doğru uzunlukta olan dosyada hiç uyarı yoktur: standart hata boştur ve PDF'te
  "Uyarılar" bölümü bulunmaz.
- [x] AC-9 — Hata ile biten bir çalışmada (ör. AC-4) diğer genomların uyarıları yazılmaz: standart hata yalnız
  `Hata:` satırından oluşur.
- [x] AC-10 — Önceki davranış korunur: 0001 ve 0002 testleri yeşildir; beklentisi bu spec yüzünden değişen her
  test planda ad ad listelenir ve değişikliği R-1/R-8'e dayanır.

## Definition of Done
- [x] Every acceptance criterion mapped to proof (test or reproducible observation)
- [x] `scripts/check` green
- [x] Independent review done; real findings fixed, noise rejected with written rationale, deferred ones in `specs/backlog.md`
- [x] Docs / ADRs updated if behavior or architecture changed
- [x] Spec moved to `specs/done/` (it becomes immutable there)

## Scorecard (fill at ship — honest numbers make the process improvable)
| Metric | Value |
|---|---|
| Spec revisions | 0 (self-critique G-1…G-6 onaydan önce işlendi) |
| Fix rounds | 1 (review round 1 → fix-1, yalnızca belge: A-8) |
| Review findings: real / noise / deferred | 1 / 3 / 0 (review + VERIFY; ayrıca plan check: 7 real, 1 noise, 1 deferred → B-2) |
| Regressions introduced | 0 |
| Bugs escaped to production | 0 (henüz sürüm yok) |

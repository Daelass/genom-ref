# Domain

> Projenin ortak dili: insanlar, ajanlar ve kod aynı kelimeyi aynı anlamda kullanır.
> Burada olmayan bir terimi ajan kendi anlamıyla uydurur — önce buraya ekleyin.

## Ubiquitous language

| Term | Meaning | Notes / not to be confused with |
|---|---|---|
| Referans genom | Bir genom sürümünün FASTA dosyası: hg18, hg19 veya hg38 | UCSC "analysis set" dosyaları aynı değildir (chrY PAR ve bazı tekrarlar N ile kapatılmış) |
| Sürüm | hg18 / hg19 / hg38 etiketi; girdinin sırasıyla belirlenir | Dosya adı değil |
| Dizi | FASTA'da bir `>` başlığı ve ardından gelen baz satırları | Kromozom değil; alt, random, chrUn dizileri de dizidir |
| Ana kromozom | 1–22, X, Y, M (25 adet) | Kapsam dışındaki diziler "hariç" olarak raporlanır |
| Kapsam | Sayıma giren diziler: varsayılan ana kromozomlar, seçenekle tüm diziler | |
| Kesin baz | A, T, G, C (büyük veya küçük harf) | N değildir |
| N | Bilinmeyen baz | Diğer belirsizlik kodlarıyla (R, Y, K, M, S, W, B, D, H, V) karıştırılmaz — onlar "diğer" |
| Sayım | Bir dizi veya genom için A, T, G, C, N, diğer adetleri (`u64`) | Oran değil |
| Oran | Bir bazın adedi ÷ (A+T+G+C) | Dizi uzunluğuna bölünmez |
| GC oranı | (G+C) ÷ (A+T+G+C) | |
| Rapor | Üç genomun karşılaştırıldığı PDF çıktı | Konsola yazılan özet değil |
| Genel grafikler sayfası | Raporun 2. sayfası: genom genelindeki A, T, G, C, GC oranlarının çubuk grafiği ve hg18'e göre değişimin (yüzde puan) iki yönlü çubuk grafiği (spec 0006) | Kesin değerler 1. sayfadadır |
| Kromozom sayfası | Raporda bir oranın (A, T, G, C veya GC) 25 ana kromozomdaki değerlerini üç sürüm için nokta grafiği ve tabloyla gösteren sayfa (spec 0005) | Kromozom olmayan diziler bu sayfalarda yoktur |

## Business rules

- **BR-1:** Oranların paydası A+T+G+C toplamıdır. N ve diğer kodlar paydaya girmez, ayrı raporlanır.
- **BR-2:** Küçük harfli (tekrar maskeli) bazlar büyük harfle aynı sayılır.
- **BR-3:** Varsayılan kapsam ana kromozomlardır (1–22, X, Y, M); bir seçenekle dosyadaki tüm diziler sayılır.
- **BR-4:** `chr1`, `1` ve `NC_000001.11` aynı kromozomdur; `MT` = `M` (RefSeq `NC_012920`/`NC_001807` → M).
- **BR-5:** Sürüm başına beklenen chr1 uzunluğu (A+T+G+C+N+diğer): hg18 = 247.249.719 · hg19 = 249.250.621 ·
  hg38 = 248.956.422. Dosyanın chr1 uzunluğu **başka bir sürümün** beklenen uzunluğuna eşitse hata verilir
  (dosyalar karışmış demektir); hiçbir sürüme uymuyorsa veya chr1 yoksa uyarı verilir, çalışma sürer (spec 0003).
- **BR-6:** Aynı kromozom bir dosyada iki kez geçerse hata verilir.
- **BR-7:** Gzip olup olmadığı uzantıdan değil içerikten (sihirli bayt `1f 8b`) anlaşılır.
- **BR-8:** Hiç FASTA dizisi (`>`) içermeyen dosya hatadır.

## Key domain invariants

- Sayımlar tam sayıdır (`u64`); okunan hiçbir baz kaybolmaz: kapsamdaki dizilerin uzunlukları toplamı =
  A+T+G+C+N+diğer.
- Oran hesabında bölme yalnızca son aşamada, tam sayı toplamlardan yapılır.
- Yeni sürüm, aynı girdi dosyalarında legacy projeyle birebir aynı sayımları verir (yeniden yazmanın başarı ölçütü).

## Sensitive areas

None — girdiler herkese açık referans genomlardır; kişisel veri, ödeme, kimlik veya ağ erişimi yoktur.
Bilimsel doğruluk riski testlerle ve legacy karşılaştırmasıyla korunur.
Not: ileride bir kişinin genomu (VCF, BAM vb.) girdi olursa "Kişisel genetik veri" hassas alan olarak eklenir.

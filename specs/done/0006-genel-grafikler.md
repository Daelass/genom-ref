# Spec 0006 — genel grafikler sayfası

- Status: Shipped
- Mode: lite
- Plan: `specs/plans/0006-plan.md`
- Self-critique: done

## Intent
Araştırmacı üç sürümün genom genelindeki A, T, G, C ve GC oranlarını ve hg18'e göre ne kadar değiştiklerini tek
bakışta görmek istiyor. 1. sayfa bu değerleri yalnız tablo olarak verir. Rapor, 1. sayfanın ardından bir
"Genel grafikler" sayfası kazanır. Bu sayfada iki grafik bulunur:
- mutlak oranlar: sürüm başına gruplanmış, sıfırdan başlayan çubuklar;
- hg18'e göre değişim: hg19 − hg18 ve hg38 − hg18, sıfır çizgisinden yukarı ya da aşağı uzanan çubuklar, yüzde puan.
Başarı: oranların büyüklüğü ve sürümler arası farkın yönü ve boyutu görülür, kesin değer çubuğun etiketinden okunur.
Bilerek yapılmayanlar: kromozom başına grafikler (spec 0005'te yapıldı), yeni bir seçenek, gerçek genomla legacy
karşılaştırması.
Grafik türleri araştırmayla seçildi; kullanıcı kararı ajana bıraktı (0005 S2a):
- Mutlak oran bir büyüklüktür. Uzunlukla gösterilir ve çubuk sıfırdan başlar; bu, legacy'deki "Baz oranları" grafiğiyle aynıdır.
- Değişim işaretli bir farktır. Sıfır çizgisinden iki yöne uzanan çubuk yönü ve büyüklüğü birlikte gösterir; legacy'deki
  "hg18'e göre değişim (yüzde puan)" grafiği de böyledir.

## Requirements
- R-1: PDF'te 1. sayfanın (değişmeden) hemen ardından "Genel grafikler" sayfası gelir. A, T, G, C, GC kromozom
  sayfaları 3.–7. sayfalara kayar; toplam 7 sayfa olur. Alt bilgi `genom-ref <sürüm> · Sayfa <n>/7` biçimindedir. (S1)
- R-2: Sayfanın değerleri 1. sayfadaki genom toplamlarıdır ve aynı kapsamdandır: varsayılan kapsamda ana kromozomlar,
  `--tum-diziler` ile bütün diziler. Sayfanın başlığı "Genel grafikler"dir. Başlığın altında 1. sayfadaki kapsam
  satırı aynen yazılır. (S2)
- R-3: Grafik 1, "Baz oranları (%)":
  - Beş grup vardır; soldan sağa A, T, G, C, GC. Her grupta sürüm sırasıyla (hg18, hg19, hg38) üç dikey çubuk bulunur
    ve her çubuk kendi sürüm renginde çizilir (0005 R-6 renkleri).
  - Çubuklar sıfırdan başlar. Eksenin alt sınırı 0'dır. Üst sınır en büyük değeri içeren, {1, 2, 5, 10, 20, 25, 50}
    kümesinden bir adımın en küçük katıdır. Eksen 3–8 aralıktır ve %100'ü aşmaz. Eksen etiketleri basamaksızdır. (S3)
  - Her çubuğun üstünde değeri yazar: Türkçe ondalık, R-8'deki küçük değer kuralıyla (genelde 2 basamak, `41,23`).
- R-4: Grafik 2, "hg18'e göre değişim (yüzde puan)":
  - Beş grup vardır; soldan sağa A, T, G, C, GC. Her grupta iki çubuk bulunur: hg19 − hg18 (hg19 rengi) ve
    hg38 − hg18 (hg38 rengi).
  - Çubuk sıfır çizgisinden başlar. Pozitif fark yukarı, negatif fark aşağı uzanır. Fark yuvarlanmamış değerlerden
    hesaplanır.
  - Etiketler:
    - Her çubuğun ucunda farkı yazar: işaretli (`+0,05`, `−0,12`, U+2212), R-8'deki küçük değer kuralıyla; yalnız
      tam sıfır olan fark işaretsiz `0,00` yazar.
    - Etiket pozitif farkta çubuğun üstünde, negatif farkta altında durur.
  - Eksen:
    - Sıfırı ve bütün farkları içerir. Sınırlar bir adımın katlarıdır, 3–8 aralık. Adım kümesi 0005 R-5'tekinin
      başına 0,001 · 0,002 · 0,005 eklenmiş halidir; böylece çok küçük farklar da görünür boyda çizilir.
    - Sıfır çizgisi koyu çizilir.
    - Eksen etiketleri işaretlidir (`+0,10`, `−0,05`, sıfır `0`). Adım 0,01'den küçükse 3 ondalık, 0,01–1 arasında
      2 ondalık, 1 ve üstüyse basamaksızdır; her etiket kendi çizgisinin tam değeridir.
    - Bütün farklar sıfırsa eksen −0,02…+0,02 olur (adım 0,01). Çubuklar yükseklik almaz; etiketleri `0,00`dır. (S4)
- R-5: Her grafiğin yanında sürüm renkleriyle bir gösterge bulunur: grafik 1'de üç sürüm, grafik 2'de hg19 ve hg38.
  Sayfada şu not yazar: "Değişim = sürümün oranı − hg18'in oranı (yüzde puan). Kesin değerler 1. sayfadadır." (S5)
- R-6: Hiçbir metin veya çizim çizim alanından ya da sayfa kenarından taşmaz.
  - Değer etiketleri birbirinin, grup harflerinin ve eksen etiketlerinin üstüne binmez.
  - En kötü durumlar: `100,00`, `−100,00`, `+100,00`, R-8'in en uzun küçük değer etiketi (`−0,00000001`), eksenin
    tavanına dayanan çubuk ve en uzun negatif çubuk.
- R-7: Konsol özeti, uyarılar, hata mesajları, 1. sayfa ve kromozom sayfalarının içeriği değişmez. Yalnız alt
  bilgideki sayfa numarası ve toplamı değişir (R-1).
- R-8: Küçük değer kuralı (bu sayfadaki bütün değer etiketleri): değer 2 basamağa yuvarlanır. Yuvarlanınca `0,00`
  olan ama sıfır olmayan bir değer, ilk sıfır olmayan basamağı görünecek kadar basamakla yazılır, son basamak
  yuvarlanır: `0,004`, `0,0005`, `−0,00003`. Böylece rapor çok küçük değeri sıfır göstermez. Tam sıfır `0,00` yazar.
  (G-3 değişikliği — Daelass, 2026-12-27)

## User experience
none — no user interface (PDF çıktısı R-1…R-6'da tanımlı; ekran yok).

## Constraints & out of scope
- Yeni crate yok. Çizim mevcut PDF kütüphanesinin şekil ve metin çizimiyle yapılır; metin ölçüsü 0005'teki ölçüdür.
- Out of scope:
  - hg38 − hg19 farkı;
  - N ve diğer belirsiz bazların grafiği;
  - A+T grafiği;
  - PDF meta verisi;
  - grafiğin ayrı bir görüntü dosyası olarak yazılması.
- Split: 0005 S8 ile önerildi ve kabul edildi — önce 0005, sonra 0006 (bu spec) — Daelass, 2026-12-26.
- Sensitive area: none (`docs/domain.md`).

## Acceptance criteria
- [x] AC-1 — PDF 7 sayfadır. 2. sayfanın başlığı "Genel grafikler"dir. 3.–7. sayfalar sırasıyla A, T, G, C, GC
  kromozom sayfalarıdır. Her sayfanın alt bilgisi `genom-ref <sürüm> · Sayfa n/7`dir. (R-1)
- [x] AC-2 — 1. sayfanın ve kromozom sayfalarının metni, alt bilgideki sayfa numarası dışında 0005'tekiyle aynıdır;
  konsol çıktısı değişmez. (R-7)
- [x] AC-3 — Bilinen bir fixture'da grafik 1'de 15 çubuk vardır. Her çubuğun yüksekliği eksende değerine karşılık
  gelir, rengi sürümünün rengidir ve etiketi 1. sayfadaki toplamdan elle hesaplanan 2 basamaklı değerdir. Kapsam
  satırı varsayılan kapsamda ve `--tum-diziler` ile 1. sayfadakiyle aynıdır. (R-2, R-3, R-8)
- [x] AC-4 — Grafik 1'in ekseni:
  - alt sınır 0'dır; üst sınır R-3'teki kümeden bir adımın katıdır, 3–8 aralıktır ve en büyük değeri içerir;
  - sınır vakaları: bütün oranlar %100'e yakın ya da tam %100 (eksen 100'ü aşmaz); en büyük değer tam bir adım katı. (R-3)
- [x] AC-5 — Grafik 2'de 10 çubuk vardır.
  - Pozitif fark sıfır çizgisinin üstünde, negatif fark altındadır; etiket işaretli ve 2 basamaklıdır.
  - Küçük değer kuralı (R-8): `0,0123` → `+0,01`; `0,0043` → `+0,004`; `−0,00049` → `−0,0005`; tam sıfır `0,00`.
  - Etiket yuvarlanmamış farktan yazılır. Sınır vakası: iki yuvarlanmış değerin farkının, yuvarlanmış farktan ayrıştığı
    bir örnek. (R-4, R-8)
- [x] AC-6 — Grafik 2'nin ekseni sıfırı ve bütün farkları içerir; sınırlar bir adımın katıdır ve eksen 3–8 aralıktır.
  Sınır vakaları:
  - bütün farklar sıfır (aynı dosya üç kez): eksen −0,02…+0,02, etiketler `0,00`;
  - yalnız pozitif farklar ve yalnız negatif farklar (sıfır yine eksen içinde);
  - %100'lük farklar;
  - bütün farklar 0,01'den küçük (ör. 0,004): adım 0,001–0,005 arasından, etiketler 3 ondalık, çubuk görünür boyda. (R-4)
- [x] AC-7 — Gösterge grafik 1'de üç, grafik 2'de iki sürümü doğru renkle gösterir; R-5'teki not sayfadadır. (R-5)
- [x] AC-8 — En kötü durum etiketleri (R-6) taşmaz: etiketler birbirine, grup harflerine veya eksen etiketlerine binmez;
  her şey sayfa kenarlarının içindedir. (R-6)
- [x] AC-9 — 0001–0005 testleri değiştirilmeden yeşildir. Yalnız sayfa sayısını veya alt bilgideki sayfa numarasını
  doğrulayan testler R-1'e göre güncellenir. Bu değişiklikler diff'te gerekçesiyle görünür; assert gevşetilmez. (R-7)

## Self-critique (G-1, G-2, G-4, G-5 onaylandı — Daelass, 2026-12-27; G-3 kullanıcı kararıyla değişti)
- G-1: Genel grafikler neden 1. sayfanın altında değil (legacy orada)? — Karar önerisi: ayrı sayfa. 1. sayfadaki
  uyarılar bölümünün uzunluğu girdiye göre değişir ve 1. sayfa 0005'te değişmez kabul edildi. Ayrı sayfada iki grafik
  rahat sığar.
- G-2: Değişim neden mutlak oranın yüzde puan farkı da göreli değişim (%) değil? — Karar önerisi: yüzde puan. Bu
  legacy'yle ve 0005'teki "hg38 − hg18" sütunuyla aynıdır; göreli yüzde düşük oranlı bazlarda farkı büyütür.
- G-3: Genom genelindeki farklar çok küçükse (ör. 0,004 puan) ne yazılır? — Karar (Daelass, 2026-12-27): yuvarlama
  gerekirse 2 basamak kuralı geçerlidir, ama çok küçük değer gerçek değeriyle gösterilir (R-8); eksen de küçük
  adımlara iner (R-4). 0005'in kromozom sayfaları bu kuralın dışında kalır (shipped, değişmez).
- G-4: Grafik 1'in ekseni neden sıfırdan başlıyor (0005'te başlamıyordu)? — Karar önerisi: çubuk uzunluğu değeri
  gösterdiği için sıfırdan başlamak zorundadır (0005'teki araştırma). Küçük farklar zaten grafik 2'de görünür.
- G-5: Mevcut testler 7 sayfa yüzünden kırılırsa? — Karar önerisi: AC-9. 0005'in G-6'sıyla aynı yol: yalnız sayfa
  sayısı ve sayfa numarası assert'leri yeni değere güncellenir, gerekçe plan ve commit'te yazılır.

## Definition of Done
- [x] Every acceptance criterion mapped to proof (test or reproducible observation)
- [x] `scripts/check` green
- [x] Independent review done; real findings fixed, noise rejected with written rationale, deferred ones in `specs/backlog.md`
- [x] Docs / ADRs updated if behavior or architecture changed
- [x] Spec moved to `specs/done/` (it becomes immutable there)

## Scorecard (fill at ship — honest numbers make the process improvable)
| Metric | Value |
|---|---|
| Spec revisions | 1 (G-3 → R-8 küçük değer kuralı, onaydan önce — Daelass) |
| Fix rounds | 2 (review L-1 → fix-1; VERIFY L-1 → fix-2) |
| Review findings: real / noise / deferred | 2 / 3 / 0 (review + VERIFY; plan check 2 tur: 13 real, 2 noise) |
| Regressions introduced | 0 |
| Bugs escaped to production | 0 (henüz sürüm yok) |

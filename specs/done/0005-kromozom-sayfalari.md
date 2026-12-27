# Spec 0005 — kromozom başına oran sayfaları

- Status: Shipped
- Mode: lite
- Plan: `specs/plans/0005-plan.md`
- Self-critique: done

## Intent
Araştırmacı üç sürüm arasındaki farkın hangi kromozomlardan geldiğini görmek istiyor; genom toplamı bunu
göstermez (ör. bir kromozomdaki N ile kapatılmış bölgeler toplamı yalnız biraz oynatır). Rapor, 1. sayfadaki özetin
ardından beş kromozom sayfası kazanır: A, T, G, C ve GC oranı için birer sayfa. Her sayfada 25 ana kromozomun her
biri için üç sürümün değeri bir nokta grafiğinde ve yanındaki tabloda yan yana durur, "hg38 − hg18" farkı ayrıca
yazılır. Başarı: hangi kromozomun sürümler arasında ne kadar değiştiği tek bakışta görülür, kesin değer tabloda
okunur. Bilerek yapılmayanlar: 1. sayfanın grafikleri (genel grafikler sayfası, spec 0006), kromozom olmayan
dizilerin kromozom sayfalarında gösterilmesi, gerçek genomlarla legacy karşılaştırması, yeni bir seçenek.
Grafik türü araştırmayla seçildi (S1a, kullanıcı kararı ajana bıraktı): değerler birbirine çok yakın olduğundan
uzunluk (çubuk) yerine konum (Cleveland nokta grafiği) kullanılır; çubuk sıfırdan başlamak zorundadır ve küçük farkları
gizler, nokta grafiği sıfırdan başlamak zorunda değildir; satır başına üç nokta önerilen sınırın (beşten az) içindedir.

## Requirements
- R-1: Her genom için 25 ana kromozomun (1–22, X, Y, M; sıra bu) her birinin sayımı (A, T, G, C, N, diğer) tutulur;
  dosyada olmayan kromozomun sayımı "yok"tur. Adlar 0003'ün kurallarıyla tanınır (BR-4). Bu, iki kapsamda da
  (varsayılan ve `--tum-diziler`) aynıdır. Varsayılan kapsamda 25 kromozomun sayımları toplamı genomun toplamına
  eşittir; `--tum-diziler`'de kromozom olmayan diziler hiçbir kromozoma eklenmez. Dosya bir kez okunur. (S1)
- R-2: PDF, 1. sayfanın (bugünkü özet ve uyarılar, değişmeden) ardından sırasıyla A, T, G, C ve GC için birer
  kromozom sayfası içerir; toplam 6 sayfa. Sayfa başlıkları: "Kromozomlara göre A oranı (%)", "… T oranı (%)",
  "… G oranı (%)", "… C oranı (%)", "Kromozomlara göre GC oranı (%)". (S1a)
- R-3: Bir kromozomun oranı o kromozomun sayımından hesaplanır: baz ÷ (A+T+G+C), GC = (G+C) ÷ (A+T+G+C) (BR-1),
  yüzde olarak. A+T+G+C'si 0 olan kromozomun değeri "yok"tur.
- R-4: Kromozom sayfasında 25 satır vardır, sıra R-1'deki gibi; satır etiketi kromozom adıdır (`1`…`22`, `X`, `Y`,
  `M`). Her satırda:
  - Grafik: her sürüm için bir nokta, yatay konumu değerdir. Noktalar sürüm sırasıyla (hg18, hg19, hg38) üstten alta
    sabit dikey kaymayla çizilir; böylece aynı değerler üst üste binmez. Değeri olan en küçük ve en büyük nokta arasında
    ince gri bir çizgi bulunur (en az iki değer varsa). Değeri "yok" olan sürümün noktası çizilmez. (S5)
  - Tablo: hg18, hg19, hg38 değerleri (yüzde, Türkçe ondalık, 2 basamak: `41,23`) ve "hg38 − hg18" farkı (yüzde puan,
    işaretli, 2 basamak: `+0,05`, `−0,12` (U+2212); yuvarlanmış değeri sıfır olan fark `0,00`, işaretsiz). Fark
    yuvarlanmamış değerlerden hesaplanır, sonra yuvarlanır. Değeri olmayan hücrede ve iki taraftan biri "yok" olan
    farkta `yok` yazar. (S3)
- R-5: Her kromozom sayfasının yatay ekseni o sayfanın değerlerinden kurulur: sıfırdan başlamaz; alt ve üst sınır
  "yuvarlak" bir adımın katlarıdır, 3–8 aralık; bütün değerler eksen içindedir; sınırlar %0'ın altına ve %100'ün
  üstüne çıkmaz. Adım kümesi: 1'den küçük adımlar 0,01 · 0,02 · 0,05 · 0,1 · 0,2 · 0,25 · 0,5; 1 ve üstü 1 · 2 · 5 · 10 · 20 · 25 · 50
  (ondalık gerektirmeyenler; 2,5 bu yüzden yok). Bütün değerler eşitse eksen o değeri içeren tek bir adım genişliğinde olur;
  sayfada hiç değer yoksa eksen %0–100'dür ve hiç nokta çizilmez. Eksen etiketleri Türkçe ondalıktır: adım 1'den
  küçükse 2 ondalık basamak (`41,25`, `41,50`), 1 ve üstüyse basamaksız (`40`, `45`); böylece her etiket kendi
  çizgisinin tam değeridir. (S4; G-2 değişikliği — plan check round 1 L-2, Daelass, 2026-12-26)
- R-6: Her kromozom sayfasında: sürüm renkleriyle bir gösterge (hg18 mavi, hg19 turuncu, hg38 yeşil; renk körlüğü
  açısından sınanmış legacy üçlüsü), "Her satırda üstten alta hg18, hg19, hg38. Eksen sıfırdan başlamaz." notu ve
  `--tum-diziler` ile çalışıldıysa "Kromozom olmayan diziler bu sayfada gösterilmez; toplamları 1. sayfadadır." notu
  bulunur. (S5, S6)
- R-7: Her sayfanın alt bilgisi `genom-ref <sürüm> · Sayfa <n>/<toplam>`dır; "walking skeleton" yazısı kalkar. (S7)
- R-8: Hiçbir metin veya çizim sütunundan, çizim alanından ya da sayfa kenarından taşmaz. 1. sayfadaki Dosya sütunu
  dosya adını karakter sayısıyla değil gerçek yazı genişliğiyle kısaltır (`…` ile); en geniş harflerden oluşan ad da
  sütuna sığar (0003 review I-4). (S7)
- R-9: Konsol özeti, uyarılar, hata mesajları ve 1. sayfanın içeriği değişmez (R-7 ve R-8'deki Dosya sütunu
  kısaltması dışında).

## User experience
none — no user interface (PDF çıktısı R-2…R-8'de tanımlı; ekran yok).

## Constraints & out of scope
- Yeni crate yok; çizim mevcut PDF kütüphanesinin şekil ve metin çizimiyle yapılır.
- Bellek: kromozom başına sayım sabit boyutludur (25 × 3); dosya yine akış halinde, bir kez okunur.
- Out of scope: genel grafikler sayfası (spec 0006; 1. sayfadan sonra araya girer, sayfa toplamı 7 olur); kromozom
  başına N/diğer sütunları; kromozom olmayan dizilerin satırları; gerçek genomla deneme (legacy karşılaştırması).
- Split: S8 ile önerildi ve kabul edildi — 0005 (bu spec) sonra 0006 (genel grafikler) — Daelass, 2026-12-26.
- Sensitive area: none (`docs/domain.md`).

## Acceptance criteria
- [x] AC-1 — UCSC, Ensembl ve RefSeq adlı fixture'larda kromozom başına sayımlar elle hesaplanan değerlere eşittir;
  olmayan kromozom "yok"tur; varsayılan kapsamda kromozom sayımları toplamı genom toplamına eşittir;
  `--tum-diziler`'de yan diziler hiçbir kromozoma eklenmez. (R-1)
- [x] AC-2 — PDF 6 sayfadır; 2.–6. sayfaların başlıkları R-2'deki sırayla A, T, G, C, GC'dir; her sayfanın alt
  bilgisi `genom-ref <sürüm> · Sayfa n/6`'dır ve hiçbir sayfada "walking skeleton" yoktur; 1. sayfanın metni (alt
  bilgi ve Dosya kısaltması dışında) 0004'tekiyle aynıdır. (R-2, R-7, R-9)
- [x] AC-3 — Bilinen bir fixture'da her kromozom sayfasının 25 satırı R-1 sırasındadır ve hücreler elle hesaplanan
  değerlerdir (2 basamak, virgül). (R-3, R-4)
- [x] AC-4 — Fark sütunu: pozitif `+`, negatif `−` (U+2212), yuvarlanınca sıfır olan fark `0,00`; yuvarlama yuvarlanmamış
  farktan yapılır (sınır vakası: iki yuvarlanmış değerin farkıyla yuvarlanmış farkın ayrıştığı bir örnek). (R-4)
- [x] AC-5 — Dosyada olmayan kromozom ve A+T+G+C'si 0 olan kromozom: hücre `yok`, o sürümün noktası çizilmez, fark
  `yok`; tek değerli satırda aralık çizgisi yoktur. (R-3, R-4)
- [x] AC-6 — Eksen: tipik değerlerde adım R-5'teki kümeden, aralık sayısı 3–8, bütün değerler içeride; sınır vakaları:
  bütün değerler eşit, hiç değer yok (%0–100, nokta yok), %0'a ve %100'e yakın değerler (sınır taşmaz). (R-5)
- [x] AC-7 — Her noktanın yatay konumu değerine göre eksende doğrudur ve sürüm sırası üstten alta hg18, hg19,
  hg38'dir; gösterge üç sürümü doğru renkle gösterir. (R-4, R-6)
- [x] AC-8 — `--tum-diziler` notu yalnız o seçenekle kromozom sayfalarında görünür; "Eksen sıfırdan başlamaz" notu her
  kromozom sayfasındadır. (R-6)
- [x] AC-9 — En kötü durum metinleri (en geniş rakamlar, `yok`, `−100,00` biçimli fark, kalın başlıklar) kendi
  sütununa sığar; noktalar ve aralık çizgileri çizim alanının içindedir; 25. satır alt bilginin üstünde biter; en geniş
  harflerden (ör. `W`) oluşan uzun dosya adı 1. sayfadaki Dosya sütununa sığar. (R-8)
- [x] AC-10 — 0001–0004 testleri değiştirilmeden yeşildir; yalnız alt bilgi metnini veya sayfa sayısını doğrulayan
  testler varsa, bunlar R-7/R-2'ye göre güncellenir ve diff'te gerekçesiyle görünür (assert gevşetilmez). (R-9)

## Self-critique (G-n, onaylandı — Daelass, 2026-12-26)
- G-1: Kromozom sayfalarında kapsamdan bağımsız olarak hep 25 satır mı? — Karar: evet; dosyada olmayan kromozom
  satırı `yok` ile durur (eksiklik görünür kalır).
- G-2: Değerler hangi hassasiyetle çizilir? — Karar: noktalar yuvarlanmamış değerle, tablo 2 basamakla; eksen
  etiketleri R-5'teki gibi (adım < 1 ise 2 basamak, bilimsel kullanıma uygun sabit hassasiyet; adım ≥ 1 ise
  basamaksız). Değiştirildi: Daelass, 2026-12-26 (plan check round 1 L-2).
- G-3: Fark neden yalnız hg38 − hg18? — Karar: legacy ile aynı ve en eski ile en yeni sürümü karşılaştırır; hg19 noktası
  grafikte görünür. Ek fark sütunları 0006'nın genel grafiklerinde (hg18'e göre değişim) yer alır.
- G-4: Sayfa boyutu ve yazı tipi? — Karar: A4 dikey ve gömülü Liberation Sans, 1. sayfayla aynı; tablo 9 pt.
- G-5: PDF meta verisi (başlık) eklenmeli mi? — Karar: hayır, kapsam dışı; sayfa içeriği yeterli.
- G-6: Mevcut bir test yeni sayfa sayısı yüzünden kırılırsa? — Karar: AC-10: yalnız sayfa sayısı/alt bilgi doğrulayan
  assert yeni değere güncellenir (gevşetilmez), gerekçe commit'te ve plan Amendments'ta yazılır.

## Definition of Done
- [x] Every acceptance criterion mapped to proof (test or reproducible observation)
- [x] `scripts/check` green
- [x] Independent review done; real findings fixed, noise rejected with written rationale, deferred ones in `specs/backlog.md`
- [x] Docs / ADRs updated if behavior or architecture changed
- [x] Spec moved to `specs/done/` (it becomes immutable there)

## Scorecard (fill at ship — honest numbers make the process improvable)
| Metric | Value |
|---|---|
| Spec revisions | 1 (plan check round 1 L-2: R-5/G-2 eksen etiketi 1'in altında 2 ondalık — Daelass onayı) |
| Fix rounds | 0 |
| Review findings: real / noise / deferred | 0 / 3 / 0 (review 2 Info + VERIFY 1 Info; plan check 2 tur: 12 real, 4 noise, 1 defer B-5 — BUILD'de kapandı) |
| Regressions introduced | 0 |
| Bugs escaped to production | 0 (henüz sürüm yok) |

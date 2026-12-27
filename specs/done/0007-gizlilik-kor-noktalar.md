# Spec 0007 — gizlilik taramasının kör noktaları (mini)

- Status: Shipped
- Mode: lite
- Plan: `specs/plans/0007-plan.md`
- Self-critique: done
- Sensitive area: none
- Lane: change
- Source: B-4 (`specs/backlog.md`; spec 0004, review round 1, `araclar/gizlilik-tara:25`)
- Supersedes: 0004/AC-6 (yol kalıbı listesi genişler; geri kalanı aynen geçerli)

## Intent
Kullanıcı, git'e giden dosyalarda bilgisayarına ait hiçbir yol görünmesin istiyor (spec 0004). Bugünkü tarama, yolu
yalnız sonunda bir ayraç varsa yakalıyor. Bu yüzden `/home/<ad>` gibi satır sonunda biten bir yolu, küçük harfle ya da
JSON'daki gibi çift ters bölüyle yazılmış bir Windows yolunu ve hedefi böyle bir yol olan sembolik bağı kaçırıyor. Bu
değişiklik bu üç kör noktayı kapatır. B-3'teki geçmiş temizliğinin "public'e geçmeden önce doğrula" adımı da bu
taramaya dayanır.

## Changed behavior
- [x] CB-1 — İzlenen bir dosyada `/home/<ad>` veya `/Users/<ad>` yolu, adın ardından ayraç olmasa da ihlaldir: ad
  satır sonunda biter ya da ardından ad karakteri olmayan herhangi bir karakter gelir (boşluk, tırnak, `)`, `,`, `:`).
  Ad karakterleri bugünkü kalıpla aynıdır: `[A-Za-z0-9._-]`. `<ad>` yer tutucusu eşleşmez. Örnekler: `/home/<ad>`,
  `"/home/<ad>"`, `(/Users/<ad>)`.
- [x] CB-2 — Windows kullanıcı yolu büyük-küçük harften bağımsız olarak ihlaldir: `C:\Users\<ad>`, `c:\users\<ad>`,
  JSON kaçışlı `C:\\Users\\<ad>`, ileri bölülü `C:/Users/<ad>`. Sondaki ayraç gerekmez (CB-1'deki kural). Sürücü harfi
  herhangi bir harf olabilir.
- [x] CB-3 — Git'in sembolik bağ olarak izlediği bir dosyanın hedefi CB-1 veya CB-2 kalıbına (ya da bugünkü kalıplara)
  uyuyorsa ihlaldir ve `dosya:1` olarak bildirilir. Hedefi göreli ya da kişisel olmayan bir yol (ör. `../veri`,
  `/usr/share/x`) olan bağ ihlal değildir.
- [x] CB-4 — `docs/security.md`'deki repo gizliliği kuralı yeni kalıpları sayar: ayraçsız yol, harf duyarsız ve çift ters
  bölülü Windows yolu, sembolik bağ hedefi.

## Preserved behavior
- [x] PB-1 — 0004'ün bugün kırmızı yaptığı her şey yine kırmızı yapar: sonunda ayraçlı `/home/<ad>/`, `/Users/<ad>/`,
  `C:\Users\<ad>\` ve kişisel e-posta, aynı satırda bir `noreply` adresi olsa da. `tests/gizlilik.rs`'teki mevcut
  testler değiştirilmeden yeşildir.
- [x] PB-2 — Kırmızı yapmayanlar aynen kalır: `noreply` adresleri, RFC 2606/6761 ayrılmış test alan adlarındaki
  adresler, `fonts/LICENSE.txt` ve belgelerdeki `<ad>` yer tutucusu. Bugünkü repoda tarama yeşildir.
- [x] PB-3 — Çıktı sözleşmesi aynıdır: ihlalde yalnız `dosya:satır` basılır, eşleşen metin hiçbir akışa basılmaz; çıkış
  kodları 0 temiz, 1 ihlal, 2 tarama yapılamadı (git hatası, okunamayan dosya, kök git kökü değil).

## Out of scope
- `~/…`, `/root/…`, `$HOME` gibi yollar; küçük harfli `/users/…` (macOS'ta bile yazılış hep `/Users`).
- Bilgisayar veya kullanıcı adının yol dışında geçmesi (ör. düz metinde ad): genel bir kalıpla aranamaz.
- Git geçmişinin taranması ve temizlenmesi (B-3, kullanıcı yapar).
- URL içindeki `/home/…` yolu için istisna: sol sınır bugünkü gibi yok. Böyle bir URL kırmızı yapabilir; bu bilerek
  kabul edilir, çünkü yanlış kırmızı güvenli taraftır, kaçan yol değildir (G-1).

## Self-critique (G-n, onaylandı — Daelass, 2026-12-27)
- G-1: `https://site.org/home/<ad>` gibi bir URL artık kırmızı yapabilir. — Karar önerisi: kabul (fail-safe); bugün
  repoda yok. Gerekirse URL istisnası ayrı bir değişiklik olur.
- G-2: Sembolik bağın satır numarası ne olur? — Karar önerisi: `1`. Bağın hedefi git'te tek satırlık içeriktir; çıktı
  sözleşmesi (`dosya:satır`) böylece değişmez.
- G-3: Sembolik bağda her mutlak hedef mi ihlal? — Karar önerisi: hayır, yalnız kişisel yol kalıbına uyanlar.
  `/usr/share/…` gibi sistem yolu kişisel bilgi taşımaz.

## Definition of Done
- [x] `scripts/check` green
- [x] Independent review done; real findings fixed, noise rejected with written rationale, deferred ones in `specs/backlog.md`
- [x] Criterion ↔ evidence table complete for CB-* **and** PB-* (UI: before/after screenshots, agent-captured, judged at SHIP)
- [x] Spec moved to `specs/done/` (immutable there)

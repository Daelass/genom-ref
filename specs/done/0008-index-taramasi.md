# Spec 0008 — gizlilik taraması commit'e giden kopyayı da tarar (mini)

- Status: Shipped
- Mode: lite
- Plan: `specs/plans/0008-plan.md`
- Self-critique: done
- Sensitive area: none
- Lane: change
- Source: B-6 (`specs/backlog.md`; spec 0007, plan check round 2, `araclar/gizlilik-tara:38`)
- Supersedes: 0004/AC-6 (taranan kopya genişler: çalışma ağacına ek olarak index; geri kalanı aynen geçerli)

## Intent
Kullanıcı, git'e giden dosyalarda bilgisayarına ait hiçbir yol ve kişisel e-posta görünmesin istiyor (spec 0004). Commit'e
giden içerik index'teki kopyadır, ama bugünkü tarama düz dosyalarda yalnız çalışma ağacını okur. Kişisel bir yol
`git add` edildikten sonra yalnız çalışma ağacında düzeltilirse tarama yeşil verir, commit'e ise kirli kopya girer. Bu
değişiklik index'teki kopyayı da tarar.

## Changed behavior
- [x] CB-1 — İzlenen bir düz dosyanın index'teki kopyasında (0004 ve 0007 kalıplarına uyan) kişisel yol ya da kişisel
  e-posta varsa, çalışma ağacındaki kopya temiz olsa ya da dosya çalışma ağacından silinmiş olsa da ihlaldir ve
  `dosya:satır` olarak bildirilir; satır, index kopyasındaki satırdır.
- [x] CB-2 — Çalışma ağacındaki kopya kirli, index'teki temizse (henüz `git add` edilmemiş değişiklik) bugünkü gibi
  ihlaldir. Aynı `dosya:satır` iki kopyada da kirliyse tek kez bildirilir.
- [x] CB-3 — `docs/security.md`'deki repo gizliliği kuralı, taramanın hem çalışma ağacını hem commit'e giden index
  kopyasını okuduğunu söyler.

## Preserved behavior
- [x] PB-1 — 0004 ve 0007'nin bugün kırmızı yaptığı her şey yine kırmızı yapar (yol kalıpları, kişisel e-posta,
  sembolik bağ hedefi). `tests/gizlilik.rs`'teki mevcut testler değiştirilmeden yeşildir.
- [x] PB-2 — Kırmızı yapmayanlar aynen kalır: `noreply` adresleri, RFC 2606/6761 ayrılmış test alan adları,
  `fonts/LICENSE.txt` (index kopyası da hariç), ikili dosyalar ve `<ad>` yer tutucusu. Bugünkü repoda tarama yeşildir.
- [x] PB-3 — Çıktı sözleşmesi aynıdır: ihlalde yalnız `dosya:satır` basılır, eşleşen metin hiçbir akışa basılmaz; çıkış
  kodları 0 temiz, 1 ihlal, 2 tarama yapılamadı. Index taramasındaki git hatası da 2'dir.

## Out of scope
- Git geçmişinin (eski commit'lerin) taranması ve temizlenmesi (B-3, kullanıcı yapar).
- Hiç `git add` edilmemiş (izlenmeyen) dosyalar: bugünkü gibi taranmaz (0004/G-3).
- Yeni kalıp, yeni istisna ya da çıktı biçimi değişikliği.

## Self-critique (G-n, onaylandı — Daelass, 2026-12-27)
- G-1: Çıktı ihlalin hangi kopyada olduğunu söylemez. — Karar önerisi: söylemez; sözleşme `dosya:satır` kalır (PB-3).
  Düzeltme her iki kopyada da yapılmalı (`git add` ile), kullanıcı için tek kural budur.
- G-2: İki kopyada satır numaraları farklıysa aynı ihlal iki farklı satırla görünebilir. — Karar önerisi: kabul;
  yanlış kırmızı değil, iki gerçek konum. Tekrar yalnız aynı `dosya:satır` için silinir (CB-2).
- G-3: Index'te çözülmemiş birleştirme çakışması (aynı yolun birden çok aşaması) olursa? — Karar önerisi: `git grep
  --cached` ne okuyorsa o taranır; bir hata verirse çıkış 2 (fail-closed). Ayrı davranış tanımlanmaz.

## Definition of Done
- [x] `scripts/check` green
- [x] Independent review done; real findings fixed, noise rejected with written rationale, deferred ones in `specs/backlog.md`
- [x] Criterion ↔ evidence table complete for CB-* **and** PB-* (UI: before/after screenshots, agent-captured, judged at SHIP)
- [x] Spec moved to `specs/done/` (immutable there)

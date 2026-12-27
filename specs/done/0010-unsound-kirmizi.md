# Spec 0010 — RustSec unsound kayıtları bağımlılık denetimini kırmızı yapar (mini)

- Status: Shipped
- Mode: lite
- Plan: `specs/plans/0010-plan.md`
- Self-critique: done
- Sensitive area: none
- Lane: change
- Source: B-7 (`specs/backlog.md`; spec 0009, plan R2, `deny.toml` `[advisories]`)
- Supersedes: 0009/CB-2 (kırmızı yapan RustSec kayıtlarına `unsound` eklenir; açık, yanked, unmaintained ve notice kuralları aynen geçerli)

## Intent
Bağımlılık denetimi (spec 0009) bugün RustSec'in `unsound` kayıtlarını yalnız uyarı olarak gösteriyor. `unsound`, bir
crate'in güvenli API'siyle bellek güvenliği ihlaline gidilebildiği anlamına gelir ve çoğu zaman bir açığın öncülüdür.
Kullanıcı bunların da CI'ı kırmızı yapmasını istedi (B-7 kararı, 2026-12-27).

## Changed behavior
- [x] CB-1 — Bağımlılık ağacındaki (0009'daki kapsam: doğrudan, dolaylı, dev; aynı hedef platformlar) bir crate sürümü
  için RustSec'te `unsound` kaydı varsa denetim kırmızıdır ve çıktı kaydın kimliğini (`RUSTSEC-YYYY-NNNN`) adlandırır.
  Bu, CI `deny` işinde ve elle `araclar/bagimlilik-denetle` çalıştırmada aynıdır.
- [x] CB-2 — `docs/security.md` Dependencies bölümü `unsound` kayıtlarının kırmızı olduğunu söyler; uyarı olarak
  yalnız bakımı bırakılmış ve notice kayıtları kalır.

## Preserved behavior
- [x] PB-1 — 0009'un geri kalanı aynen geçerlidir: açık ve yanked kırmızı; bakımı bırakılmış ve notice uyarı; izinsiz
  lisans ve crates.io dışı kaynak kırmızı; kopya sürüm uyarı; cargo-deny sürümü 0.22.3 sabit ve CI ile yerel aynı
  komut; `scripts/check` ağ okumaz. `tests/bagimlilik.rs`'teki testler yalnız beklenen bayrak listesi `unsound`
  bayrağından arındırılarak yeşil kalır.
- [x] PB-2 — Bugünkü bağımlılık ağacı (`Cargo.lock` değişmeden) denetimden yeşil geçer; `Cargo.toml` ve `Cargo.lock`
  bu değişiklikte dokunulmaz.

## Out of scope
- Bakımı bırakılmış (unmaintained) kayıtların kırmızı yapılması: bugün üç crate'te var (`rustybuzz`, `ttf-parser`,
  `chrono`), uyarı kalır (0009/G-2).
- Belirli bir `unsound` kaydının kabulü (ignore) — bugünkü ağaçta kayıt yok; gerekirse ayrı spec (0009/G-3).
- Zamanlanmış (cron) çalıştırma.

## Self-critique (G-n, onaylandı — Daelass, 2026-12-27)
- G-1: Bugünkü ağaçta düzeltmesi olmayan bir `unsound` kaydı çıkarsa? — Karar önerisi: 0009'un son gerçek koşusunda
  `unsound` kaydı yoktu; build bunu yeniden ölçer. Çıkarsa liste sessizce genişletilmez, istisna eklenmez: build durur,
  R-08 ile spec değişikliği olarak sorulur.
- G-2: `tests/bagimlilik.rs`'teki `cb5_sabit_surum_ve_bayraklar` beklenen argüman listesinde `-W unsound`'u içeriyor;
  değişiklik bu testi kırmızı yapar. — Karar önerisi: testin beklenen değeri yeni davranışa güncellenir (bu bir
  ölçüt değişikliği, test zayıflatma değil — kural 5): liste yine birebir karşılaştırılır ve `unsound`'un uyarıya
  çevrilmediğini ayrıca doğrular.
- G-3: Yeni bir `unsound` kaydı `main`'i kod değişmeden kırmızı yapabilir. — Karar önerisi: kabul; açıklar için
  0009/G-3'te kabul edilenle aynı.

## Definition of Done
- [x] `scripts/check` green
- [x] Independent review done; real findings fixed, noise rejected with written rationale, deferred ones in `specs/backlog.md`
- [x] Criterion ↔ evidence table complete for CB-* **and** PB-* (UI: before/after screenshots, agent-captured, judged at SHIP)
- [x] Spec moved to `specs/done/` (immutable there)

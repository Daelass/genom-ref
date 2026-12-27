# Spec 0009 — bağımlılık denetimi CI'da çalışır: lisans, RustSec, kaynak (mini)

- Status: In progress
- Mode: lite
- Plan: `specs/plans/0009-plan.md`
- Self-critique: done
- Sensitive area: none
- Lane: change
- Source: B-1 (`specs/backlog.md`; spec 0001, plan check round 1, `docs/security.md` Dependencies)
- Supersedes: —

## Intent
`docs/security.md` bağımlılıkların lisans, RustSec açığı ve kopya sürüm açısından CI'da denetlendiğini söylüyor, ama
böyle bir denetim yok: izinli olmayan lisanslı ya da bilinen açığı olan bir crate (doğrudan ya da dolaylı) bugün fark
edilmeden `main`'e girebilir. Bu değişiklik denetimi CI'da her push'ta ve PR'da çalıştırır ve aynı denetimin sürüm
öncesi elle tek komutla çalıştırılabilmesini sağlar.

## Changed behavior
- [ ] CB-1 — CI her push'ta ve PR'da bağımlılık denetimini ayrı bir iş olarak çalıştırır. Bağımlılık ağacında (doğrudan,
  dolaylı ve dev bağımlılıkları; Linux, macOS ve Windows'un x86_64 ve aarch64 hedefleri — G-4) lisansı `docs/security.md`'deki izinli
  listeyle karşılanamayan bir crate varsa iş kırmızıdır ve çıktı crate'i ve lisansını adlandırır. Lisans ifadesi
  `A OR B` ise biri izinliyse yeter; `A AND B` ise ikisi de izinli olmalıdır.
- [ ] CB-2 — Bağımlılık ağacındaki bir crate sürümü için RustSec veritabanında açık (vulnerability) ya da geri çekilmiş
  (yanked) sürüm kaydı varsa iş kırmızıdır ve çıktı kaydın kimliğini (`RUSTSEC-YYYY-NNNN`) adlandırır. Bakımı
  bırakılmış (unmaintained) ve uyarı (notice) kayıtları kırmızı yapmaz, çıktıda uyarı olarak görünür (G-2).
- [ ] CB-3 — crates.io dışından (git deposu, başka bir kayıt) gelen bir bağımlılık iş'i kırmızı yapar.
- [ ] CB-4 — Aynı crate'in birden çok sürümü ağaçta varsa iş kırmızı olmaz, uyarı olarak çıktıda görünür.
- [ ] CB-5 — Denetim yerelde elle, ağ erişimiyle, tek komutla çalıştırılabilir; komut ve kurulumu `docs/security.md`
  Dependencies bölümünde yazılıdır ve CI'daki işle aynı kuralları uygular. Denetim aracının sürümü sabittir ve CI ile
  yerel komutta aynıdır (G-1).

## Preserved behavior
- [ ] PB-1 — `scripts/check` ağ okumaz ve bağımlılık denetimini çalıştırmaz: `scripts/check.conf`'un adımları
  (fmt, lint, unit, gizlilik, integration) aynıdır.
- [ ] PB-2 — Mevcut CI işleri (doctor, check, extension, cli) aynı adımlarla çalışır; bugünkü bağımlılık ağacı
  (`Cargo.lock` değişmeden) denetimden yeşil geçer.
- [ ] PB-3 — Ürünün bağımlılıkları değişmez: `Cargo.toml` ve `Cargo.lock` bu değişiklikte dokunulmaz; izinli lisans
  listesi `docs/security.md`'deki listedir, genişletilmez.

## Out of scope
- Bağımlılık güncelleme otomasyonu (Dependabot, Renovate).
- Bağımlılık ağacının ürün davranışı açısından gözden geçirilmesi, crate değiştirme.
- GitHub Actions'ların (`actions/checkout@v4` vb.) kendilerinin sürüm/SHA denetimi.
- `scripts/selftest` ve ANEW'in kendi işleri (extension, cli).

## Self-critique (G-n, onaylandı — Daelass, 2026-12-27)
- G-1: Denetim aracı nasıl kurulur — hazır bir GitHub Action mı, `cargo install --locked cargo-deny@<sürüm>` mı? —
  Karar önerisi: plan karar verir, ama ölçüt şu: araç sürümü sabitlenir (Action ise tam commit SHA'sıyla, değilse
  `--locked` ve tam sürümle) ve aynı sürüm CB-5'teki yerel komutta yazılıdır. Backlog'daki "action seçimi ayrı onay
  ister" notu plan onayında karşılanır.
- G-2: RustSec'in "bakımı bırakılmış" (unmaintained) ve "uyarı" (notice) kayıtları kırmızı mı? — Karar önerisi:
  kırmızı değil, uyarı. Kırmızı yalnız açık ve yanked (CB-2). Bakımı bırakılmış bir crate'e karar bir insan işidir,
  CI'ı kilitlememeli.
- G-3: Yeni bir RustSec kaydı kod değişmeden `main`'i kırmızı yapabilir. — Karar önerisi: kabul; amaç zaten bu. Belirli
  bir kaydın bilinçli kabulü yalnız spec ile, gerekçesi ve kaydın kimliğiyle yapılır (bu spec'te istisna yok).
  Zamanlanmış (cron) çalıştırma eklenmez; denetim her push/PR'da çalışır (CB-1).
- G-4: "Hedef platformlar" hangileri? `cargo metadata` bugün Windows/macOS'a özgü dolaylı crate'leri de listeliyor. —
  Karar önerisi: Linux, macOS ve Windows'un x86_64 ve aarch64 hedefleri; araç tek kullanıcılı bir CLI ve üçünde de
  derlenebilir. Bugünkü ağaçta bunların hepsi izinli listeyle karşılanıyor (ön sayım: 164 paket; yalnız `OR`
  seçeneklerinden biri izinli olanlar dahil).
- G-5: Bugünkü ağaçta izinli listede olmayan bir lisans çıkarsa (ör. `BSL-1.0`, `Unlicense`, `0BSD` yalnız `OR`
  seçeneği olarak görünüyor)? — Karar önerisi: `OR` ile izinli bir seçenek varsa sorun yok (CB-1). Build sırasında
  karşılanamayan bir lisans çıkarsa liste sessizce genişletilmez (PB-3): build durur, R-08 ile spec değişikliği olarak
  sorulur.

## Definition of Done
- [ ] `scripts/check` green
- [ ] Independent review done; real findings fixed, noise rejected with written rationale, deferred ones in `specs/backlog.md`
- [ ] Criterion ↔ evidence table complete for CB-* **and** PB-* (UI: before/after screenshots, agent-captured, judged at SHIP)
- [ ] Spec moved to `specs/done/` (immutable there)

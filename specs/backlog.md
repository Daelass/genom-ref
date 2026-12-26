# Backlog — deferred findings

Findings triaged as **defer**: real, but fixed later by decision (`workflows/feature-development.md`,
step 7) — a human's, or `auto` by the Approvals rule (a Low/Info finding still reported after
fix-2 lands here with `Deferred by: auto`). Nothing lands here without that decision; noise is rejected in the triage record, not parked here.

- A criterion moved out at the ship gate (R-08, `→ moved to B-<n>`) lands here too, by the
  human's ship decision; the entry names the spec and criterion.
- One entry per finding, newest last. Delete the entry in the commit of the work that closes it.
- An entry that grows into new behavior becomes a spec (`specs/active/`), not a fix.

<!-- Format (labels stay English):
- **B-<n>** — <finding, one line> — Source: spec <NNNN>, review round <n> (<file:line>) — Severity: <…>
  — Recommendation: <the reviewer's action> — Deferred by: <name, or auto>, <YYYY-MM-DD>, <why>
  A decision deferred at bootstrap (its REPORT) uses Source: bootstrap <YYYY-MM-DD>.
-->

- **B-1** — Lisans/advisory denetimi altyapısı yok: `deny.toml` ve CI'da `cargo deny check` işi eksik — Source: spec 0001, plan check round 1 (`docs/security.md` Dependencies) — Severity: Low
  — Recommendation: küçük bir spec ile `deny.toml` (izinli lisanslar, advisories, bans) ve sabitlenmiş bir CI adımı ekle — Deferred by: auto, 2026-12-25, hiçbir 0001 kriterini etkilemiyor; action seçimi ayrı onay ister
- **B-2** — Terminale giden dış metin (hata mesajlarındaki dosya/dizi adı, "Rapor yazıldı" yolu) denetim/kaçış karakterlerinden temizlenmiyor — Source: spec 0001, review round 2 (`src/hata.rs:20`, `src/main.rs:56`, `src/main.rs:114`) — Severity: Low
  — Recommendation: `rapor::temiz` mantığını terminale giden alanlara da uygula; `docs/security.md`'ye "terminale giden dış metin de temizlenir" satırı ekle (0002/0003 girdi doğrulamasıyla) — Deferred by: auto, 2026-12-25, hiçbir 0001 kriterini veya yazılı kuralı çiğnemiyor; önceden var olan kod
  — Ek (spec 0003, plan check round 1, I-3, auto, 2026-12-26): `Hata::TekrarKromozom` mesajındaki dizi adları da terminale olduğu gibi gider; B-2 bunları da kapsar

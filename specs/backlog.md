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

- **B-3** — Git geçmişinde eski kişisel bilgi var: spec 0004'ten önceki commit'lerin yazar/committer e-postası kişisel
  adres; iki eski commit'te mutlak yerel yol — Source: spec 0004, clarify S10 — Severity: Low (repo private)
  — Recommendation: public'e geçmeden önce, kullanıcı kendisi yapar (force push ajana yasak):
  1) açık PR kalmasın, her şey `main`'e merge edilsin; 2) repo dışında `git clone --mirror`; 3) repo dışında tutulan
  bir mailmap (eski adres → `noreply`) ve bir metin değiştirme dosyasıyla (eski yol → genel tarif)
  `git filter-repo --mailmap … --replace-text …`; 4) doğrula: `git log --all --format='%ae %ce' | sort -u` yalnız
  `noreply`, her ref'te `araclar/gizlilik-tara` eşdeğeri kalıplar boş; 5) GitHub'daki `refs/pull/*` ve önbellek eski
  commit'leri tutar — en güvenlisi temiz geçmişten yeni bir repo açıp onu public yapmak (eskisi arşivlenir/silinir)
  ya da GitHub Support'tan temizleme istemek; 6) GitHub Settings → Emails: "Keep my email addresses private" ve
  "Block command line pushes that expose my email" — Deferred by: Daelass, 2026-12-26, public'e geçişten önce yapılacak
- **B-7** — RustSec `unsound` kayıtları kırmızı mı olmalı? Spec 0009 (G-2) yalnız açık ve yanked'ı kırmızı sayar; `unsound`
  bugün uyarıdır (`araclar/bagimlilik-denetle`, `-W unsound`) — Source: spec 0009, plan R2 (`deny.toml` `[advisories]`) — Severity: Low
  — Recommendation: kullanıcı karar verir; kırmızı olacaksa küçük bir spec ile `-W unsound` kaldırılır — Deferred by: auto, 2026-12-27, spec 0009'un G-2 kararı dışında; karar insanın

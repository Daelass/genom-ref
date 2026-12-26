# Spec 0004 — dış ve kişisel bilginin sızmaması: terminal ve repo (B-2)

- Status: Shipped
- Mode: lite
- Plan: `specs/plans/0004-plan.md`
- Self-critique: done

## Intent
Kullanıcı iki sızıntıyı kapatmak istiyor. Birincisi: program terminale dışarıdan gelen metin (dosya yolu, FASTA
başlığındaki dizi adı) basıyor ve bu metindeki denetim veya yön değiştirici karakterler terminali bozabilir ya da
mesajı olduğundan farklı okutabilir; PDF 0001'den beri korunuyor, terminal korunmuyor (B-2). İkincisi: proje
ileride public olacak ve repoya giden dosyalarda kullanıcının bilgisayarına ait bilgi (mutlak yerel yollar,
kullanıcı adı) veya kişisel e-postası bulunmamalı. Başarı: terminale giden her dış metin PDF'teki kuralla
temizlenir, normal metin birebir korunur; commit'lenen dosyalarda kişisel yol veya izinsiz e-posta kalmaz ve
yenisi girerse `scripts/check` kırmızı olur; bundan sonraki commit'ler GitHub `noreply` adresiyle yazılır.
Bilerek yapılmayanlar: git geçmişinin yeniden yazılması (public'e geçmeden önce, B-3), yeni bir seçenek, PDF
içeriğinde değişiklik, hata metinlerinin anlamında değişiklik. Kapsam bilerek dar tutulur.

## Requirements
**A. Terminal (B-2)**
- R-1: Terminale yazılan her satırdaki dış metin — `Hata:` satırlarındaki dosya adı ve yol, dizi adları
  (izinsiz karakter ve tekrar kromozom mesajları), işletim sisteminin hata iletisi ve `Rapor yazıldı:` yolu —
  PDF'teki kuralla temizlenir: denetim karakterleri ve yön değiştiriciler (U+202A–U+202E, U+2066–U+2069) `?`
  olur. Terminale yazılan hiçbir satırda ham denetim veya yön karakteri bulunmaz. (S1–S3)
- R-2: Hata mesajındaki bir dizi adı, temizlendikten sonra 100 karakterden uzunsa ilk 99 karakteri ve `…`
  yazılır; 100 karakter ve altı değişmez. Karakter, Unicode karakteri olarak sayılır. Dosya yolları
  kısaltılmaz. (S4, G-1)
- R-3: Temizlenecek karakter içermeyen metin birebir korunur: Türkçe ve diğer Unicode harfler, boşluklar, `>`
  gibi işaretler, klasör ayırıcıları. UTF-8 olmayan yol baytları bugünkü gibi `�` görünür. Mesajların geri
  kalanı, çıkış kodları, stdout/stderr ayrımı ve PDF değişmez. (S5)
- R-4: Temizleme yalnız gösterilen metne uygulanır: `-o` ile verilen ad ne ise rapor o adla yazılır. (G-2)

**B. Repo gizliliği**
- R-5: Commit'lenen (git'in izlediği) hiçbir dosyada kişisel yerel yol kalıbı (`/home/<ad>/`, `/Users/<ad>/`,
  `C:\Users\<ad>\`) veya kişisel bir e-posta adresi bulunmaz. Kişisel sayılmayan adresler: `noreply` adresleri
  (GitHub'ın `…@users.noreply.github.com` adresi ve yerel kısmı tam `noreply` olan adres) ve standartta ayrılmış test
  alan adlarındaki adresler (RFC 2606/6761: `example.com`, `example.net`, `example.org`, `*.example`, `*.invalid`,
  `*.test`, `*.localhost`). Karar adres başına verilir: aynı satırdaki kişisel olmayan bir adres yanındaki kişisel
  adresi muaf kılmaz. Tek dosya istisnası yazı tipi lisans dosyasıdır (`fonts/LICENSE.txt`; yazarların adresleri
  lisansın parçası). İstisnaları genişletmek spec değişikliğidir. (S11, G-3; plan check round 1 H-1, L-2 —
  Daelass, 2026-12-26)
- R-6: `scripts/check` (hem fast hem full) R-5'i denetler; ihlalde kırmızı olur ve her ihlali `dosya:satır` ile
  söyler, ihlal edilen metnin kendisini yazmaz. Denetim kullanıcının adını veya e-postasını içermez; yalnız genel
  kalıplar kullanır. (S11, G-4)
- R-7: `AGENTS.md` ve `specs/plans/0001-plan.md` içindeki mutlak yollar genel bir tarifle değiştirilir. Legacy
  reponun gerçek yolu gitignore'lu yerel bir dosyada (`yerel.md`) tutulur; `AGENTS.md` o dosyayı gösterir ve
  dosya yoksa ajanın yolu kullanıcıya sorması gerektiğini söyler. `AGENTS.md` 40 satırı aşmaz. (S11, G-5)
- R-8: `docs/security.md` iki kuralı yazar: terminale giden dış metin PDF'teki kuralla temizlenir; repoya
  kişisel yol, kullanıcı/bilgisayar adı veya kişisel e-posta girmez, commit yazarı `noreply` adresidir ve
  bilgisayar adı gibi genel kalıpla yakalanamayan bilgi gözden geçirmede aranır. (S6, S11)
- R-9: Bu spec'in daldaki bütün commit'lerinin yazar ve committer e-postası GitHub `noreply` adresidir. (S9)
- R-10: Backlog: B-2 bu spec'le kapanır ve silinir; git geçmişinden kişisel e-posta ve yolların temizlenmesi
  B-3 olarak, public'e geçişten önce yapılacak adımlarla yazılır. B-3 kişisel e-postayı veya yolu içermez. (S10)

## User experience
none — no user interface (komut satırı çıktısı R-1…R-4'te tanımlı).

## Constraints & out of scope
- Yeni crate yok.
- Out of scope: git geçmişinin yeniden yazılması ve force push (B-3, kullanıcı yapar); commit mesajlarının
  taranması; bilgisayar adının otomatik tespiti (genel kalıbı yok, R-8 gözden geçirmede arar); U+2028/U+2029 gibi
  ek karakterler (PDF kuralını da değiştirirdi); PDF'teki kısaltma ve temizleme davranışı (değişmez).
- Sensitive area: none (`docs/domain.md`).

## Acceptance criteria
- [x] AC-1 — Adında ESC ve U+202E bulunan bir girdi dosyası hataya yol açtığında stderr'de tek `Hata:` satırı
  çıkar; satırda ham ESC/U+202E yoktur, yerlerinde `?` vardır. (R-1, uçtan uca)
- [x] AC-2 — Başlığında ESC bulunan bir dizi izinsiz karakter hatasına ve tekrar kromozom hatasına (`--tum-diziler`
  dahil) yol açtığında stderr'deki dizi adında ham ESC yoktur, `?` vardır. (R-1, uçtan uca)
- [x] AC-3 — `-o` adında ESC ve U+202E bulunan başarılı bir çalışmada stdout'taki `Rapor yazıldı:` satırı temizdir
  ve rapor diskte tam olarak istenen (ham) adla vardır. (R-1, R-4, uçtan uca)
- [x] AC-4 — Hata mesajındaki dizi adı 101 karakterse 99 karakter + `…` yazılır; 100 karakterse değişmez; çok
  baytlı harflerden oluşan 101 karakterlik adda da kısaltma karakter sınırında olur. (R-2)
- [x] AC-5 — Türkçe harf, boşluk ve `>` içeren bir yol ve dizi adı terminalde birebir görünür; 0001–0003'ün
  mevcut testleri değiştirilmeden yeşildir. (R-3)
- [x] AC-6 — Bugünkü repoda R-5 denetimi yeşildir; izlenen bir dosyaya `/home/<ad>/`, `/Users/<ad>/`,
  `C:\Users\<ad>\` veya kişisel bir e-posta eklendiğinde (bir `noreply` adresiyle aynı satırda olsa da)
  `scripts/check` kırmızı olur ve `dosya:satır` söyler; `noreply` adresleri, ayrılmış test alan adlarındaki adresler
  ve `fonts/LICENSE.txt` kırmızı yapmaz. (R-5, R-6)
- [x] AC-7 — `AGENTS.md` ve `specs/plans/0001-plan.md` mutlak yol içermez; `yerel.md` gitignore'ludur
  (`git check-ignore`); `AGENTS.md` ≤ 40 satır ve değişmez kurallar aynen yerindedir. (R-7)
- [x] AC-8 — `docs/security.md` R-8'deki iki kuralı içerir; backlog'da B-2 yoktur, B-3 vardır ve R-5 denetiminden
  geçer. (R-8, R-10)
- [x] AC-9 — `git log main..HEAD --format='%ae %ce'` yalnız `noreply` adresleri verir. (R-9)

## Self-critique (G-n, onaylandı — Daelass, 2026-12-26)
- G-1: Kısaltma temizlemeden sonra mı? — Karar: önce temizle, sonra say; `?` bir karakter sayılır. Yalnız dizi
  adları; PDF'in kendi kısaltması değişmez.
- G-2: Temizleme dosya adını değiştirir mi? — Karar: hayır; yalnız gösterilen metin (R-4, AC-3).
- G-3: Denetim yalnız izlenen dosyalara mı bakar? — Karar: evet, git'in izlediği dosyalar (gizli dosyalar
  dahil); izlenmeyen dosya `git add` edilince denetime girer, CI zaten her PR'da çalışır.
- G-4: İhlal çıktısı metni yazmalı mı? — Karar: hayır, yalnız `dosya:satır`; yoksa CI günlüğü sızıntıyı tekrarlar.
- G-5: `yerel.md` yoksa ne olur? — Karar: hiçbir şey bozulmaz; legacy yolu yalnız legacy karşılaştırması
  (0005+) ister, ajan o zaman kullanıcıya sorar.

## Definition of Done
- [x] Every acceptance criterion mapped to proof (test or reproducible observation)
- [x] `scripts/check` green
- [x] Independent review done; real findings fixed, noise rejected with written rationale, deferred ones in `specs/backlog.md`
- [x] Docs / ADRs updated if behavior or architecture changed
- [x] Spec moved to `specs/done/` (it becomes immutable there)

## Scorecard (fill at ship — honest numbers make the process improvable)
| Metric | Value |
|---|---|
| Spec revisions | 1 (plan check round 1 H-1: R-5/AC-6 ayrılmış test alanları — Daelass onayı) |
| Fix rounds | 1 (review round 1 → fix-1) |
| Review findings: real / noise / deferred | 1 / 2 / 1 (review + VERIFY; B-4; ayrıca plan check 3 tur: 9 real, 4 noise) |
| Regressions introduced | 0 |
| Bugs escaped to production | 0 (henüz sürüm yok) |

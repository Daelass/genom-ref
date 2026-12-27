# Security

> Bootstrap'ta dolduruldu (2026-12-25). Ajanların her plan ve gözden geçirmede uyduğu temel kurallar.

## Secrets
- Secrets never enter the repo, specs, prompts, or chat. `.env` is gitignored; provide `.env.example`.
- Agents never print secret values, even when debugging.

## Input & output
- Program çalışırken ağa hiç çıkmaz. Genom dosyalarını indirmek kullanıcının işidir.
- Girdi dosyaları güvenilmezdir: bozuk, kesik, boş veya aşırı büyük dosya `panic` üretmez; tipli `Hata` ile,
  Türkçe mesaj ve çıkış kodu 1 ile sonlanır. Kesik veya bozuk gzip "gzip açılamadı (bozuk veya kesik dosya)"
  hatasıyla raporlanır, sessizce yutulmaz; içerik hatasından önce gelir.
- Bellek sınırlıdır: okuma sabit boyutlu tamponla; FASTA başlık satırı en fazla 64 KB, aşarsa "bozuk dosya".
- Çıktı yalnız `-o` ile verilen yola yazılır; var olan dosyanın üzerine yazılır (legacy davranışı).
  Başka hiçbir dosya oluşturulmaz veya silinmez.
- PDF'e giden metin (dosya adları dahil) kaçışlanır: XML özel karakterleri ve denetim karakterleri temizlenir.
- Hata mesajları dosya yolunu içerebilir; ortam değişkeni veya sistem bilgisi içermez.
- Terminale giden dış metin (dosya yolu, dizi adı, işletim sistemi iletisi) PDF'teki kuralla temizlenir: denetim
  karakterleri ve yön değiştiriciler `?` olur; hata mesajındaki dizi adı 100 karakterle sınırlıdır. Yalnız
  gösterilen metin temizlenir, dosya istenen adla yazılır (spec 0004).

## Data
- Genom dosyaları (`*.fa`, `*.fa.gz`, `*.fasta`, `*.2bit`) ve üretilen PDF'ler asla repoya girmez (`.gitignore`).
  İstisna: `tests/veri/` altındaki birkaç KB'lık elle yazılmış örnekler (`.gitignore`'da açıkça izinli).

## Repository visibility
- GitHub reposu **private** oluşturulur. Public'e geçiş yalnız sahibinin kararıyla, GitHub üzerinden yapılır;
  ajan görünürlüğü asla değiştirmez.

## Repo gizliliği
- Repoya giden hiçbir dosyada kişisel makine bilgisi bulunmaz: mutlak yerel yollar (`/home/<ad>/`, `/Users/<ad>/`,
  `C:\Users\<ad>\`), kullanıcı veya bilgisayar adı, yerel ayar dosyaları; ve kişisel e-posta. Repo-göreli yol
  veya genel tarif kullanılır. Makineye özgü bilgi gitignore'lu `yerel.md`'de durur.
- Kişisel sayılmayan adresler: `noreply` adresleri ve standartta ayrılmış test alanları (RFC 2606/6761); yazı tipi
  lisans dosyası tek dosya istisnasıdır. `araclar/gizlilik-tara` bunu her `scripts/check`'te (fast ve full) denetler.
- Taranan yol biçimleri (spec 0007): ayraçsız yol da yoldur (`/home/<ad>` satır sonunda ya da tırnak, boşluk, `)`
  önünde); Windows kullanıcı yolu harf duyarsız ve her ayraçla aranır (`c:\users\<ad>`, JSON'daki `C:\\Users\\<ad>`,
  `C:/Users/<ad>`); git'in izlediği her sembolik bağın hedefi de aynı kalıplarla denetlenir (commit'e giden index
  hedefi ve çalışma ağacındaki hedef). `~/…`, `$HOME` ve düz metindeki adlar kalıpla yakalanmaz, gözden geçirmede
  aranır.
- Düz dosyalar iki kopyada taranır (spec 0008): çalışma ağacı ve commit'e giden index kopyası. `git add` edildikten
  sonra yalnız çalışma ağacında düzeltilen kişisel yol da kırmızıdır; düzeltme `git add` ile index'e de alınmalıdır.
- Commit yazarı ve committer GitHub `noreply` adresidir (`git config user.email`).
- Genel kalıpla yakalanamayanlar gözden geçirmede elle aranır: bilgisayar adı, gerçek ad, ikili dosyalar
  (`git grep -I` onları atlar).
- Git geçmişindeki eski kişisel bilgi 2026-12-27'de temizlendi; repo temizlenmiş geçmişten yeniden oluşturuldu.

## AuthN / AuthZ
Yok — yerel, tek kullanıcılı komut satırı aracı; kimlik doğrulama veya yetki modeli yoktur.

## Dependencies
- Yeni crate yalnız spec'te gerekçesiyle yazılarak ve onayla eklenir (plan onayında görünür).
- İzinli lisanslar: MIT, Apache-2.0, BSD-2-Clause, BSD-3-Clause, Zlib, Unicode-3.0, Unicode-DFS-2016; yazı tipi için
  SIL OFL 1.1 (lisans dosyası `fonts/` altında repoda). Liste `deny.toml`'daki `allow` ile aynıdır.
- Bağımlılık denetimi (cargo-deny 0.22.3, kurallar `deny.toml`'da: lisans, RustSec, kaynak yalnız crates.io, kopya
  sürüm uyarı) ağ okuduğu için `check`'e girmez. CI'da her push ve PR'da `deny` işi olarak, her sürüm öncesi elle
  `araclar/bagimlilik-denetle` ile çalışır; ikisi aynı komut ve aynı sürümdür. Kurulum:
  `cargo install --locked cargo-deny@0.22.3` (ya da GitHub Releases'teki 0.22.3 arşivi). RustSec açığı, `unsound` kaydı
  ve geri çekilmiş sürüm kırmızıdır; bakımı bırakılmış ve notice kayıtları uyarıdır (spec 0009, 0010).
- `Cargo.lock` commit'lenir; derleme ve test `--locked` ile.
- `unsafe` yasak (`#![forbid(unsafe_code)]`).

## Review lens
Security is a mandatory dimension of every independent review (see `prompts/review.md`), not a
separate afterthought phase.

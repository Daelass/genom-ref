# Conventions

> Yalnızca gerçek kurallar: her kural ya araçla zorlanır (tercih edilen) ya da gözden geçirmede denetlenir.

## Language
- Chat language (interviews, sessions): Türkçe (`tr`)
- Document language (docs/, specs, plans, ADRs, review and verify reports): Türkçe (`tr`)
- Always English (protocol, not prose): ANEW core files, template headings and field labels,
  `Status:` values (Draft / Approved / In progress / Shipped), `Approved by / on:`, `Source:`,
  `Lane:` and its value `bug`.
- Code identifiers: Türkçe, yalnızca ASCII (`sayim`, `oran`, `Genom`); yorumlar, hata mesajları ve rapor
  metni Türkçe karakterlerle serbest. Branch names: İngilizce protokol önekleri + ASCII kısa ad
  (`feature/0001-walking-skeleton`). Commit messages: Conventional Commits tipi ve kapsamı protokoldür
  (`feat(sayim):`), açıklama Türkçe.
- Agent messages (handoff summaries, refusals, `Next:` lines): chat language; command names, file
  paths and protocol fields verbatim.

## Language & framework versions
- Rust **1.93 stable**, edition **2024**; `rust-toolchain.toml` ile sabitlenir (`rustfmt`, `clippy` bileşenleri).
- Crate'ler: `clap` 4 (derive) · `flate2` (`MultiGzDecoder`) · `memchr` · `krilla` (PDF) ·
  `thiserror` (hata). Test: `assert_cmd`, `tempfile`, `lopdf` (dev-dependency). Sürümler `Cargo.lock` ile sabit,
  `Cargo.lock` commit'lenir.
- Yazı tipi: Liberation Sans (SIL OFL 1.1), `fonts/` altında lisans dosyasıyla.

## Naming
- Tipler `PascalCase`, fonksiyon/değişken/modül `snake_case`, sabitler `SCREAMING_SNAKE_CASE`.
- `docs/domain.md` terimleri kodda aynen kullanılır (Sayım → `Sayim`, Oran → `oran`).
- Test fonksiyonu adı davranışı söyler ve iş kuralını anar: `br1_payda_yalnizca_kesin_bazlar`.
- Test örnek dosyaları `tests/veri/` altında, ne denediğini söyleyen adla (`cok_parcali.fa.gz`).

## Error handling
- Kütüphane tek bir tipli `Hata` enum'u döndürür (`thiserror`): okuma hatası, bozuk FASTA, sürüm uyuşmazlığı
  (BR-5), tekrarlanan kromozom (BR-6), boş dosya (BR-8). Mesajlar Türkçe ve dosya adını içerir.
- `cli` hatayı stderr'e `Hata: <mesaj>` olarak yazar, çıkış kodu 1; başarı 0.
- Test dışı kodda `unwrap`/`expect`/`panic!` yok; tek istisna kanıtlanmış bir değişmezdir ve gerekçesi yanındaki
  yorumda yazılır. `#![forbid(unsafe_code)]`.

## Data rules
- Baz sayımları her zaman `u64`. Toplama tam sayıyla yapılır; `f64` oran yalnız son aşamada, bir kez bölünerek.
- Payda sıfırsa sonuç `NaN` değil, `None` veya `Hata`.
- Rapordaki sayılar Türkçe biçimde: binlik ayırıcı nokta (`3.080.436.051`), ondalık virgül (`%40,9123`);
  aynı tablodaki yüzdeler sabit sayıda ondalık basamakla.
- Girdi sırası sürümü belirler: 1. hg18, 2. hg19, 3. hg38.

## Known traps
- Tek parçalı gzip okuyucu (`GzDecoder`) çok parçalı UCSC `.fa.gz`'nin yalnız ilk parçasını okuyup sessizce durur — her zaman `MultiGzDecoder` — from bootstrap (legacy).
- `\r\n` satır sonlarında `\r` "diğer" baz sayılabilir — ayrıştırıcı `\r` ve `\n`'yi baz saymaz — from bootstrap.
- Küçük harf tekrar maskesidir; atlanırsa genomun yaklaşık yarısı kaybolur — büyük/küçük harf eşit sayılır (BR-2) — from bootstrap.
- `hg38.fa.gz` ≠ `hg38.analysisSet.fa.gz` (chrY PAR N ile kapalı) — legacy karşılaştırmasında aynı dosya kullanılır — from bootstrap.
- Genom ~3 GB: diziyi belleğe almak bellek taşırır — sabit boyutlu tamponla akış halinde okunur — from bootstrap.
- Oranları toplamak veya ortalamak yuvarlama farkı üretir — önce tam sayılar toplanır, bölme en son — from bootstrap.
- Gerçek genomda debug derleme onlarca kat yavaştır — legacy karşılaştırma testi `--release` ile koşulur — from bootstrap.
- Satır ortasındaki `>` başlık sayılırsa bazlar sessizce kaybolur (legacy de böyleydi) — `>` yalnız satır başında başlıktır, satır ortasında izinsiz karakter hatası — from 0001 review M-1.
- `git grep` okuyamadığı dosyada hata basıp yine 1 ("eşleşme yok") döner; yalnız çıkış koduna bakan denetim fail-open olur — çıkış koduyla birlikte stderr de denetlenir — from 0004 review L-1.
- krilla `Rect::from_xywh` negatif genişlik veya yükseklikte `None` döner; `if let` ile kullanılırsa şekil sessizce çizilmez — `y` üst kenar, `boy ≥ 0` tutulur ve `None` hata olur — from 0006 plan check round 2 L-1.

## Enforced by tooling
- `cargo fmt --check` (varsayılan rustfmt ayarları) — biçim.
- `cargo clippy --all-targets --locked -- -D warnings` — her uyarı hatadır.
- `#![forbid(unsafe_code)]` — derleyici.
- `Cargo.lock` + `--locked` — bağımlılık sürümleri.
(`fmt` ve `clippy`, `scripts/check.conf`'ta ayrı adımdır; `--locked` cargo'nun `lint` ve test adımlarında kullanılır.)

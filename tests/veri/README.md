# tests/veri — elle hazırlanmış test örnekleri

Birkaç baytlık, elle yazılmış FASTA örnekleri (`*.fa`). Bayt bayt korunurlar (`.gitattributes`:
`tests/veri/** -text`; CRLF örneği CRLF kalır). Gerçek genom dosyası buraya girmez (`docs/security.md`).

## Kapsam ve ad örnekleri (spec 0003)

- `yan_diziler.fa` — ana kromozomlar (`chr1`, `chr2`) ve yan diziler (`chr1_random`, `chrUn_…`, `chr6_apd_hap1`).
- `adlar_ucsc.fa`, `adlar_ensembl.fa`, `adlar_refseq.fa` — aynı içerik, üç ad biçimi (1, 2, X, Y, M + bir yan dizi).
- `adlar_yabanci.fa` — ana kromozom sayılmayan adlar (`CHR1`, `chrx`, `NT_…`, `NC_000025.1`, `NC_+1`).
- `adlar_m_eski.fa` — eski RefSeq mitokondri adı `NC_001807.4` (= M).
- `tekrar_ayni.fa`, `tekrar_chr1_1.fa`, `tekrar_m_mt.fa` — aynı ana kromozom iki kez; `tekrar_yan.fa` — yan dizi iki kez (hata değil).
- `ana_yok.fa` — hiç ana kromozom yok.

Gerçek uzunlukta chr1 gereken örnekler (247–249 M baz) repoya girmez; `tests/kapsam.rs` çalışırken üretir.

Çoğu gzip örneği testler çalışırken `flate2` ile üretilir (`tests/gzip.rs`, `src/girdi.rs` testleri).
Tek istisna aşağıdaki dosyadır.

## `cok_parcali_python.fa.gz`

`temel.fa`'nın bağımsız bir kodlayıcıyla (Python `zlib`) üretilmiş çok parçalı gzip hali (spec 0002,
AC-3; plan 0002, R2): kodlayıcı ile çözücü aynı kütüphane olursa ortak bir hata gözden kaçabilir.

- 3 parça; sınırlar bayt 9 (`AAT|TGG`, dizi ortası) ve 22 (`>ch|r2`, başlık ortası).
- 1. parça FNAME (`parca1.fa`), 2. parça FEXTRA (BGZF'deki `BC` alt alanı) taşır — başlıklar elle
  yazılır, çünkü Python `gzip` modülü FEXTRA yazmaz. Sonda BGZF'nin 28 baytlık boş dosya sonu bloğu.
- `mtime=0`: yeniden üretim aynı baytları verir
  (sha256 `dd5317cc819e27ca35df18f351a0c4f66b05c55bd1a5e663c3c7d58297022965`, 138 bayt).

Yeniden üretmek için (betik repoya girmez; buradan kopyalanır):

```sh
python3 -I uret_gz.py tests/veri/temel.fa tests/veri/cok_parcali_python.fa.gz
```

```python
import struct, sys, zlib
def parca(veri, fname=None, fextra=None):
    flg = (0x08 if fname else 0) | (0x04 if fextra else 0)
    bas = b"\x1f\x8b\x08" + bytes([flg]) + struct.pack("<I", 0) + b"\x00\xff"
    if fextra: bas += struct.pack("<H", len(fextra)) + fextra
    if fname: bas += fname + b"\x00"
    k = zlib.compressobj(9, zlib.DEFLATED, -15)
    return bas + k.compress(veri) + k.flush() + struct.pack("<II", zlib.crc32(veri), len(veri) & 0xffffffff)
veri = open(sys.argv[1], "rb").read()
a, b = 9, 22   # parça sınırları: 9 = "AAT|TGG" dizi ortası, 22 = ">ch|r2" başlık ortası
bgzf_eof = bytes.fromhex("1f8b08040000000000ff0600424302001b0003000000000000000000")
out = parca(veri[:a], fname=b"parca1.fa") + parca(veri[a:b], fextra=b"BC\x02\x00\x00\x00") + parca(veri[b:]) + bgzf_eof
open(sys.argv[2], "wb").write(out)
```

## Kromozom sayfaları (spec 0005)
- `kromozom_hg18.fa`, `kromozom_hg19.fa`, `kromozom_hg38.fa` — elle hesaplanabilen kromozom oranları; üç ad biçimi;
  hg18'de yalnız N'den oluşan chrY (A+T+G+C = 0 → `yok`) ve bir yan dizi; hg19'da chr2 yok, MT var.
  Beklenen A oranları: chr1 40 / 25 / 50 (fark +10), chr2 0 / yok / 25 (+25), M yok / 50 / yok;
  GC: chr1 40 / 50 / 20 (−20), chr2 100 / yok / 50 (−50).

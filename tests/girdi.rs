//! `girdi` entegrasyon testleri: `tests/veri/` örnek dosyalarıyla (spec 0001, AC-3, AC-4).

use std::path::PathBuf;

use genom_ref::girdi::dosya_oku;
use genom_ref::sayim::Sayim;

fn veri(ad: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/veri")
        .join(ad)
}

fn toplam(ad: &str) -> Sayim {
    let mut t = Sayim::default();
    for d in dosya_oku(&veri(ad)).unwrap_or_else(|e| panic!("{ad}: {e}")) {
        t += d.sayim;
    }
    t
}

#[test]
fn ac3_harf_buyuklugu_ayni_sayim() {
    let buyuk = toplam("buyuk_harf.fa");
    assert_eq!(buyuk, toplam("kucuk_harf.fa"));
    assert_eq!(
        buyuk,
        Sayim {
            a: 2,
            t: 2,
            g: 2,
            c: 2,
            n: 1,
            diger: 2
        }
    );
    assert_eq!(buyuk.yuzdeler(), Some([25.0; 4]));
}

#[test]
fn ac4_n_ve_diger_ayri() {
    let s = toplam("n_diger.fa");
    assert_eq!(
        s,
        Sayim {
            a: 1,
            t: 1,
            g: 1,
            c: 1,
            n: 4,
            diger: 4
        }
    );
    assert_eq!(s.kesin(), 4, "N ve diğer kodlar paydaya girmez");
}

#[test]
fn ac4_crlf_lf_ayni() {
    let lf = dosya_oku(&veri("lf.fa")).unwrap();
    let crlf = dosya_oku(&veri("crlf.fa")).unwrap();
    assert_eq!(lf, crlf);
    assert_eq!(lf[0].ad, "chr1");
    assert_eq!(
        toplam("crlf.fa"),
        Sayim {
            a: 1,
            t: 1,
            g: 3,
            c: 1,
            n: 2,
            diger: 2
        }
    );
}

#[test]
fn bos_dizi_gecerli_sifir_sayilir() {
    let d = dosya_oku(&veri("bos_dizi.fa")).unwrap();
    assert_eq!(d.len(), 2);
    assert_eq!(d[0].sayim, Sayim::default());
}

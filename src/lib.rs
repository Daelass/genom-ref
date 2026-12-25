//! genom-ref: hg18, hg19 ve hg38 referans genomlarının A/T/G/C oranlarını karşılaştırır.
//!
//! Katmanlar ve yasak bağımlılıklar: `docs/architecture.md`.
#![forbid(unsafe_code)]

pub mod girdi;
pub mod hata;
pub mod karsilastirma;
pub mod rapor;
pub mod sayim;

pub use hata::Hata;

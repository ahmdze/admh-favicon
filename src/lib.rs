//! نواة admh-favicon: مكتبة مستقلة عن قشرة CLI، حتى تُضاف أسطح أخرى
//! لاحقاً طبقاتٍ رقيقة فوق المحرك نفسه بلا إعادة كتابة.
#![forbid(unsafe_code)]

pub mod error;
pub mod generate;
pub mod ico;
pub mod locales;
pub mod manifest;

pub use error::Error;
pub use generate::{generate, GenerateReport, GeneratedFile};
pub use locales::{Lang, Locale};

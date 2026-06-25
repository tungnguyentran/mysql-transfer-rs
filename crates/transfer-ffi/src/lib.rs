//! UniFFI binding layer over `transfer-core`.

uniffi::setup_scaffolding!();

mod types;
pub use types::*;

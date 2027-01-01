//! The voting curve that the selected backend provides.

/// The curve that this crate uses wherever a tree or PIR type is generic.
pub(crate) type SelectedCurve = voting_crypto_deps::Pallas;

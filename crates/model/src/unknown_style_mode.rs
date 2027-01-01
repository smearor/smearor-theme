use thiserror::Error;

/// Error returned by [`StyleMode`](crate::StyleMode)'s `FromStr`
/// when the input names no variant.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("unknown style mode '{input}': expected \"none\", \"fixed\", \"remember\" or \"follow\"")]
pub struct UnknownStyleMode {
    /// The input that did not match a variant name.
    pub input: String,
}

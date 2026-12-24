use thiserror::Error;

/// Error returned by [`ColorScheme`](crate::ColorScheme)'s `FromStr`
/// when the input names no variant.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("unknown color scheme '{input}': expected \"default\", \"prefer-light\", \"prefer-dark\", \"force-light\" or \"force-dark\"")]
pub struct UnknownColorScheme {
    /// The input that did not match a variant name.
    pub input: String,
}

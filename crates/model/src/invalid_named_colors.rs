use thiserror::Error;

/// Error returned by [`NamedColors`](crate::NamedColors)'s `FromStr`
/// when a `;`-separated pair carries no `=` separator.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("malformed named-color pair '{pair}': expected 'name=color'")]
pub struct InvalidNamedColors {
    /// The offending pair.
    pub pair: String,
}

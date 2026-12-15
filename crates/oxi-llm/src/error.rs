/// Errors a provider can report while building or streaming a response.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// The request never got a response (connection, TLS, timeout...).
    #[error("request to the provider failed: {0}")]
    Request(String),

    /// The provider answered with an error status.
    #[error("provider returned an error ({status}): {message}")]
    Api { status: u16, message: String },

    /// The response arrived but did not follow the expected format.
    #[error("malformed response from the provider: {0}")]
    Malformed(String),
}

pub type Result<T> = std::result::Result<T, Error>;

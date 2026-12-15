/// Errors produced by `oxi-core`. Each crate defines its own type so callers
/// can match on causes; only the binary collapses them into `anyhow`.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("could not determine the data directory; set OXI_DATA_DIR to choose one")]
    NoDataDir,
}

pub type Result<T> = std::result::Result<T, Error>;

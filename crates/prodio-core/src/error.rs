use thiserror::Error;

pub type Result<T> = std::result::Result<T, ProdioError>;

#[derive(Debug, Error)]
pub enum ProdioError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("Unsupported .abproj schema version: {0}")]
    UnsupportedSchemaVersion(u32),

    #[error("Invalid project state: {0}")]
    InvalidProject(String),
}

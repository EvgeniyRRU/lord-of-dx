use thiserror::Error;

#[derive(Debug, Error)]
pub enum CoreError {
    #[error("failed to serialize CycloneDX BOM: {0}")]
    Serialize(String),
}

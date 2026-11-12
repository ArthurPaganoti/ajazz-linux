use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
pub enum ProtocolError {
    #[error("failed to access {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("invalid device database: {0}")]
    DeviceDatabase(#[from] toml::de::Error),
    #[error("report of {length} bytes exceeds the maximum of {maximum} bytes")]
    ReportTooLarge { length: usize, maximum: usize },
    #[error("unexpected response from device: {0}")]
    UnexpectedResponse(String),
    #[error("invalid setting: {0}")]
    InvalidSetting(String),
}

impl ProtocolError {
    pub fn io(path: impl Into<PathBuf>, source: std::io::Error) -> Self {
        Self::Io {
            path: path.into(),
            source,
        }
    }
}

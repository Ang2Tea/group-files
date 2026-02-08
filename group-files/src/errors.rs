#[derive(Debug, thiserror::Error)]
pub enum FileProviderError {
    #[error("already exists {0}")]
    AlreadyExists(String),

    #[error("directory \"{0}\" not found")]
    DirectoryNotFound(String),

    #[error("file \"{0}\" not found")]
    FileNotFound(String),

    #[error("{0}")]
    Other(String),
}

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error(transparent)]
    FileProvider(#[from] FileProviderError),
}

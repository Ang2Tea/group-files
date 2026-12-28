use crate::{File, Folder};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Target {
    pub folder: Folder,
    pub name: String,
}

#[derive(Debug, thiserror::Error)]
pub enum FileProviderError {
    #[error("file already exists: {0}")]
    AlreadyExists(String),

    #[error("not found: {0}")]
    NotFound(String),

    #[error("access denied: {0}")]
    AccessDenied(String),

    #[error("{0}")]
    Other(String),
}

pub trait FileProvider {
    fn get_files(&self, folder: &Folder, recursive: bool) -> Result<Vec<File>, FileProviderError>;

    /// Никогда не перезаписывает, недостающие папки создаёт сам
    fn move_file(&self, file: &File, to: &Target) -> Result<File, FileProviderError>;
}

use group_files_contracts::file_provider::FileProviderError;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error(transparent)]
    FileProvider(#[from] FileProviderError),
}

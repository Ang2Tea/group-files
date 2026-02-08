use std::{fs, io, path::Path};

use crate::{
    contacts::{File, FileProvider, FileReceivingParams},
    errors::FileProviderError,
};

pub struct DefaultFileProvider;

impl FileProvider for DefaultFileProvider {
    fn get_files(
        path: &str,
        params: Option<FileReceivingParams>,
    ) -> Result<Vec<File>, FileProviderError> {
        let entries = fs::read_dir(&path).map_err(|err| match err.kind() {
            std::io::ErrorKind::NotFound => FileProviderError::DirectoryNotFound(path.to_owned()),
            _ => FileProviderError::Other(err.to_string()),
        })?;

        // Переменная для результатов
        let mut result = Vec::<File>::new();

        for entry in entries {
            let entry = entry.map_err(|e| FileProviderError::Other(e.to_string()))?;
            let path = entry.path();

            if !path.is_file() {
                continue;
            }

            let name = path
                .file_name()
                .ok_or(FileProviderError::Other("can`t get file name".to_owned()))?
                .to_string_lossy()
                .to_string();
            let file = File { name, path };

            result.push(file);
        }

        Ok(result)
    }

    fn move_file<T>(from: T, to: T) -> Result<(), FileProviderError>
    where
        T: AsRef<Path>,
    {
        let src = from.as_ref();
        let dst = to.as_ref();

        if !src.exists() {
            return Err(FileProviderError::FileNotFound(src.display().to_string()));
        }

        if let Some(parent) = dst.parent() {
            fs::create_dir_all(parent).map_err(|e| FileProviderError::Other(e.to_string()))?;
        }

        fs::rename(src, dst).map_err(|e| match e.kind() {
            io::ErrorKind::AlreadyExists => {
                FileProviderError::AlreadyExists(dst.to_string_lossy().into_owned())
            }
            _ => FileProviderError::Other(e.to_string()),
        })
    }
}

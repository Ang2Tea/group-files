use std::fs::{self, OpenOptions};
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use group_files_contracts::file_provider::{FileProvider, FileProviderError, Target};
use group_files_contracts::{File, FileId, Folder};

#[derive(Debug, Clone, Copy, Default)]
pub struct LocalFileProvider;

impl LocalFileProvider {
    fn folder_path(folder: &Folder) -> Result<PathBuf, FileProviderError> {
        let mut path = std::path::absolute(&folder.base).map_err(io_error)?;
        path.extend(&folder.segments);
        Ok(path)
    }

    fn file_id(path: &Path) -> Result<FileId, FileProviderError> {
        path.to_str()
            .map(|path| FileId(path.to_owned()))
            .ok_or_else(|| invalid_name(path))
    }

    /// Запасной путь: другой диск или ФС без жёстких ссылок
    fn copy_new(from: &Path, to: &Path) -> Result<(), FileProviderError> {
        let mut input = fs::File::open(from).map_err(io_error)?;
        let metadata = input.metadata().map_err(io_error)?;
        let mut output = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(to)
            .map_err(|err| match err.kind() {
                ErrorKind::AlreadyExists => already_exists(to),
                _ => io_error(err),
            })?;

        let copied = io::copy(&mut input, &mut output).and_then(|_| {
            output.set_modified(metadata.modified()?)?;
            output.set_permissions(metadata.permissions())?;
            output.sync_all()
        });

        if let Err(err) = copied {
            drop(output);
            let _ = fs::remove_file(to);
            return Err(io_error(err));
        }

        Ok(())
    }
}

impl FileProvider for LocalFileProvider {
    fn get_files(&self, folder: &Folder, recursive: bool) -> Result<Vec<File>, FileProviderError> {
        if !Self::folder_path(folder)?.is_dir() {
            return Err(FileProviderError::NotFound(folder.base.clone()));
        }

        let mut files = Vec::new();
        let mut pending = vec![folder.clone()];

        while let Some(current) = pending.pop() {
            for entry in fs::read_dir(Self::folder_path(&current)?).map_err(io_error)? {
                let entry = entry.map_err(io_error)?;
                let file_type = entry.file_type().map_err(io_error)?;
                let name = entry
                    .file_name()
                    .into_string()
                    .map_err(|_| invalid_name(&entry.path()))?;
                let created_at = entry.metadata().map_err(io_error)?.created().ok();

                // символические ссылки не попадают ни в одну из веток
                if file_type.is_file() {
                    files.push(File {
                        id: Self::file_id(&entry.path())?,
                        folder: current.clone(),
                        name,
                        created_at,
                    });
                } else if file_type.is_dir() && recursive {
                    pending.push(current.child(name));
                }
            }
        }

        Ok(files)
    }

    fn move_file(&self, file: &File, to: &Target) -> Result<File, FileProviderError> {
        let from = PathBuf::from(&file.id.0);
        let directory = Self::folder_path(&to.folder)?;
        let destination = directory.join(&to.name);

        let moved = File {
            id: Self::file_id(&destination)?,
            folder: to.folder.clone(),
            name: to.name.clone(),
            created_at: file.created_at,
        };

        // файл уже на месте, переименовывать его в дубликат не нужно
        if from == destination {
            return Ok(moved);
        }

        fs::create_dir_all(&directory).map_err(io_error)?;

        // в отличие от rename, hard_link не перезаписывает существующий файл
        match fs::hard_link(&from, &destination) {
            Ok(()) => {}
            Err(err) if err.kind() == ErrorKind::AlreadyExists => {
                return Err(already_exists(&destination));
            }
            Err(_) => Self::copy_new(&from, &destination)?,
        }

        if let Err(err) = fs::remove_file(&from) {
            let _ = fs::remove_file(&destination);
            return Err(io_error(err));
        }

        Ok(moved)
    }
}

fn already_exists(path: &Path) -> FileProviderError {
    FileProviderError::AlreadyExists(path.display().to_string())
}

fn invalid_name(path: &Path) -> FileProviderError {
    FileProviderError::Other(format!("имя не в UTF-8: {}", path.display()).into())
}

fn io_error(err: io::Error) -> FileProviderError {
    match err.kind() {
        ErrorKind::NotFound => FileProviderError::NotFound(err.to_string()),
        ErrorKind::PermissionDenied => FileProviderError::AccessDenied(err.to_string()),
        _ => FileProviderError::Other(err.to_string()),
    }
}

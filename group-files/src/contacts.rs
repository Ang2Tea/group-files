use std::{
    collections::HashMap,
    path::{Path, PathBuf},
};

use super::errors::FileProviderError;

pub trait NameTransformation {
    fn transform(file: String) -> String;
}

pub struct FileReceivingParams {}

pub trait FileProvider {
    fn get_files(
        path: &str,
        params: Option<FileReceivingParams>,
    ) -> Result<Vec<File>, FileProviderError>;
    fn move_file<T>(from: T, to: T) -> Result<(), FileProviderError>
    where
        T: AsRef<Path>;
}

#[derive(Debug, Clone)]
pub struct File {
    pub name: String,
    pub path: PathBuf,
}

pub trait GroupFiles {
    fn group(files: Vec<File>) -> HashMap<String, Vec<File>>;
}

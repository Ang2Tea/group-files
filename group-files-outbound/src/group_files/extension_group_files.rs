use group_files_contracts::{
    File,
    group_file_strategy::{FileGroup, GroupFileStrategy},
};

use crate::group_files::group_by;

const NO_EXTENSION_KEY: &str = "no_extension";

#[derive(Debug, Clone, Copy, Default)]
pub struct ExtensionGroupFiles;

impl GroupFileStrategy for ExtensionGroupFiles {
    fn group(&self, files: Vec<File>) -> Vec<FileGroup> {
        group_by(files, |file| {
            file.extension()
                .map(str::to_lowercase)
                .unwrap_or_else(|| NO_EXTENSION_KEY.to_owned())
        })
    }
}

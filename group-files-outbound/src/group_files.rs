pub mod creation_date_group_files;
pub mod extension_group_files;

use std::collections::BTreeMap;

use group_files_contracts::{File, group_file_strategy::FileGroup};

fn group_by(files: Vec<File>, key: impl Fn(&File) -> String) -> Vec<FileGroup> {
    let mut groups: BTreeMap<String, Vec<File>> = BTreeMap::new();

    for file in files {
        groups.entry(key(&file)).or_default().push(file);
    }

    groups
        .into_iter()
        .map(|(key, files)| FileGroup { key, files })
        .collect()
}

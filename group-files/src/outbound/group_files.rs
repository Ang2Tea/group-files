use std::collections::HashMap;

use crate::contacts::{File, GroupFiles};

pub struct ExtensionGroupFiles;

impl GroupFiles for ExtensionGroupFiles {
    fn group(files: Vec<File>) -> HashMap<String, Vec<File>> {
        let mut groups = HashMap::new();

        for file in files {
            let path = file.path.as_path();

            let ext = path
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("other") // файлы без расширения → ""
                .to_lowercase(); // обычно приводят к нижнему регистру

            groups.entry(ext).or_insert_with(Vec::new).push(file);
        }

        groups
    }
}

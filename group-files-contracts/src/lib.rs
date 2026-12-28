pub mod file_provider;
pub mod group_file_strategy;
pub mod name_transformation;

use std::time::SystemTime;

/// Идентификатор выдаёт провайдер, домен его не разбирает
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct FileId(pub String);

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Folder {
    /// Введено пользователем: путь, s3://bucket/prefix или ссылка на папку Drive
    pub base: String,
    /// Подпапки внутри base
    pub segments: Vec<String>,
}

impl Folder {
    pub fn new(base: impl Into<String>) -> Self {
        Self {
            base: base.into(),
            segments: Vec::new(),
        }
    }

    pub fn child(&self, name: impl Into<String>) -> Self {
        let mut folder = self.clone();
        folder.segments.push(name.into());
        folder
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct File {
    pub id: FileId,
    pub folder: Folder,
    pub name: String,
    pub created_at: Option<SystemTime>,
}

impl File {
    pub fn extension(&self) -> Option<&str> {
        std::path::Path::new(&self.name)
            .extension()
            .and_then(|ext| ext.to_str())
    }
}

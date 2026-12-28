use crate::File;

#[derive(Debug, Clone)]
pub struct FileGroup {
    pub key: String,
    pub files: Vec<File>,
}

pub trait GroupFileStrategy {
    fn group(&self, files: Vec<File>) -> Vec<FileGroup>;
}

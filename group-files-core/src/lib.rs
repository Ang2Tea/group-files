mod errors;

use group_files_contracts::{
    File, Folder,
    file_provider::{FileProvider, FileProviderError, Target},
    group_file_strategy::GroupFileStrategy,
    name_transformation::NameTransformation,
};

use crate::errors::AppError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SameContentStrategy {
    Mark,
    Skip,
}

#[derive(Debug, Clone)]
pub struct App<FP> {
    file_provider: FP,
}

impl<FP> App<FP>
where
    FP: FileProvider,
{
    pub fn new(file_provider: FP) -> Self {
        Self { file_provider }
    }

    fn move_file(
        &self,
        file: &File,
        folder: Folder,
        same_content_strategy: SameContentStrategy,
        name_transformation: &dyn NameTransformation,
    ) -> Result<(), AppError> {
        let mut target = Target {
            folder,
            name: file.name.clone(),
        };

        let mut attempt = 0;

        loop {
            match self.file_provider.move_file(file, &target) {
                Ok(_) => return Ok(()),
                Err(FileProviderError::AlreadyExists(_)) => match same_content_strategy {
                    SameContentStrategy::Mark => {
                        attempt += 1;
                        target.name = name_transformation.transform(&file.name, attempt);
                    }
                    SameContentStrategy::Skip => return Ok(()),
                },
                Err(err) => return Err(err.into()),
            }
        }
    }

    pub fn group_files(
        &self,
        source: &str,
        output: &str,
        recursive: bool,
        group_file_strategy: &dyn GroupFileStrategy,
        name_transformation: &dyn NameTransformation,
        same_content_strategy: SameContentStrategy,
        dry_run: bool,
    ) -> Result<(), AppError> {
        let source = Folder::new(source);
        let output = Folder::new(output);

        let files = self.file_provider.get_files(&source, recursive)?;

        for grouped_file in group_file_strategy.group(files) {
            let folder = output.child(&grouped_file.key);

            for file in grouped_file.files {
                if dry_run {
                    continue;
                }

                self.move_file(
                    &file,
                    folder.clone(),
                    same_content_strategy,
                    name_transformation,
                )?;
            }
        }

        Ok(())
    }
}

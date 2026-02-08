mod contacts;
mod errors;
pub mod outbound;

use std::path::Path;

use contacts::{File, FileProvider, GroupFiles, NameTransformation};
use errors::{AppError, FileProviderError};

pub struct App<NT, FP, GF> {
    name_transformation: NT,
    file_provider: FP,
    group_files: GF,
}

impl<NT, FP, GF> App<NT, FP, GF>
where
    NT: NameTransformation,
    FP: FileProvider,
    GF: GroupFiles,
{
    pub fn new(name_transformation: NT, file_provider: FP, group_files: GF) -> Self {
        Self {
            name_transformation,
            file_provider,
            group_files,
        }
    }

    fn move_file(output_path: &Path, file: File) -> Result<(), AppError> {
        let mut file_name = file.name.clone();

        while let Err(err) = FP::move_file(&file.path, &output_path.join(&file_name)) {
            match err {
                FileProviderError::AlreadyExists(_) => file_name = NT::transform(file_name),
                _ => Err(err)?,
            }
        }

        Ok(())
    }

    pub fn group_files(&self, input_dir: &str, output_dir: &str) -> Result<(), AppError> {
        let files = FP::get_files(input_dir, None)?;

        let grouped_files = GF::group(files);

        for (dir, files) in grouped_files {
            let output_path = Path::new(output_dir).join(dir);
            for file in files {
                Self::move_file(&output_path, file)?;
            }
        }

        Ok(())
    }
}

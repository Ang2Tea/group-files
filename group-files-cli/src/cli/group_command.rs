use clap::{Args, ValueEnum};

#[derive(Debug, Args)]
pub struct GroupArgs {
    /// Откуда читать файлы
    #[arg(default_value = ".")]
    pub source: String,

    /// Где создавать папки с файлами
    #[arg(short, long, default_value = ".", value_name = "DIR")]
    pub output: String,

    /// Читать вложенные папки
    #[arg(short, long)]
    pub recursive: bool,

    /// Способ группировки
    #[arg(short = 'b', long, value_enum, default_value_t = GroupBy::Extension)]
    pub by: GroupBy,

    /// Что делать с файлами с одинаковым содержимым (сравнение по хешу)
    #[arg(short, long, value_enum, default_value_t = SameContent::Mark)]
    pub same_content: SameContent,

    /// Шаблон имени дубликата: {name}, {stem}, {ext}, {num}
    #[arg(
        long,
        default_value = "duplicate_{name}",
        value_name = "TEMPLATE",
        value_parser = parse_template
    )]
    pub duplicate_name: String,

    /// Показать план, ничего не перемещая
    #[arg(long)]
    pub dry_run: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum GroupBy {
    /// По расширению
    Extension,
    /// По дате изменения (год-месяц)
    Date,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum SameContent {
    /// Переместить, переименовав копии по шаблону
    Mark,
    /// Оставить копии на месте
    Skip,
}

impl From<SameContent> for group_files_core::SameContentStrategy {
    fn from(value: SameContent) -> Self {
        match value {
            SameContent::Mark => Self::Mark,
            SameContent::Skip => Self::Skip,
        }
    }
}

fn parse_template(value: &str) -> Result<String, String> {
    if !value.contains("{name}") && !value.contains("{stem}") {
        return Err("шаблон должен содержать {name} или {stem}".into());
    }
    if value.contains(['/', '\\']) {
        return Err("шаблон не должен содержать разделители пути".into());
    }
    Ok(value.to_owned())
}

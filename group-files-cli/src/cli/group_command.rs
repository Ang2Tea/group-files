use clap::{Args, ValueEnum};
use group_files_outbound::group_files::creation_date_group_files;

#[derive(Debug, Args)]
pub struct GroupArgs {
    /// Откуда читать файлы
    #[arg(default_value = ".")]
    pub source: String,

    /// Где создавать папки с файлами
    #[arg(short, long, value_name = "DIR")]
    output: Option<String>,

    /// Читать вложенные папки
    #[arg(short, long)]
    pub recursive: bool,

    /// Способ группировки
    #[arg(short = 'b', long, value_enum, default_value_t = GroupBy::Date)]
    pub by: GroupBy,

    /// Формат даты для группировки (только для --group-by date)
    #[arg(long, value_enum, default_value_t = DatePeriod::Day)]
    pub date_format: DatePeriod,

    /// Что делать с файлами с одинаковым содержимым (сравнение по хешу)
    #[arg(short, long, value_enum, default_value_t = SameContent::Mark)]
    pub same_content: SameContent,

    /// Шаблон имени дубликата: {name}, {stem}, {ext}, {num}
    #[arg(long, default_value = "duplicate_{name}", value_name = "TEMPLATE")]
    pub duplicate_name: String,

    /// Показать план, ничего не перемещая
    #[arg(long)]
    pub dry_run: bool,
}

impl GroupArgs {
    /// Где создавать папки с файлами
    pub fn output(&self) -> String {
        self.output.as_ref().unwrap_or(&self.source).clone()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum GroupBy {
    /// По расширению
    Extension,
    /// По дате изменения (год-месяц)
    Date,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum DatePeriod {
    Day,
    Month,
    Year,
}

impl From<DatePeriod> for creation_date_group_files::DatePeriod {
    fn from(value: DatePeriod) -> Self {
        match value {
            DatePeriod::Day => Self::Day,
            DatePeriod::Month => Self::Month,
            DatePeriod::Year => Self::Year,
        }
    }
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

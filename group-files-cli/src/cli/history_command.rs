use clap::Subcommand;

#[derive(Debug, Subcommand)]
pub enum HistoryCommand {
    /// Список операций, новые сверху
    List {
        /// Сколько показать
        #[arg(short = 'n', long, default_value_t = 10)]
        limit: usize,
    },

    /// Детали операции: какие файлы и куда переехали
    Show {
        /// Хеш операции или его начало
        id: String,
    },

    /// Отмена операции
    Undo {
        /// Хеш операции или его начало
        id: String,

        /// Показать, что вернётся, ничего не перемещая
        #[arg(long)]
        dry_run: bool,
    },
}

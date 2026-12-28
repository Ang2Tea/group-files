mod group_command;
mod history_command;

use clap::{Parser, Subcommand};

use crate::cli::{group_command::GroupArgs, history_command::HistoryCommand};

pub use group_command::GroupBy;

/// Группировка файлов по папкам
#[derive(Debug, Parser)]
#[command(name = "grouper", version, about, propagate_version = true)]
pub struct Cli {
    /// Подробный вывод
    #[arg(short, long, global = true)]
    pub verbose: bool,

    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Сгруппировать файлы
    Group(GroupArgs),

    /// Посмотреть завершённые операции
    #[command(subcommand)]
    History(HistoryCommand),
}

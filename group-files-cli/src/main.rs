mod cli;

use std::error::Error;

use clap::Parser as _;
use group_files_contracts::{
    group_file_strategy::GroupFileStrategy, name_transformation::NameTransformation,
};
use group_files_core::App;
use group_files_outbound::{
    file_provider::LocalFileProvider,
    group_files::{
        creation_date_group_files::{CreationDateGroupFiles, DatePeriod},
        extension_group_files::ExtensionGroupFiles,
    },
    name_transformation::TemplateNameTransformation,
};

use crate::cli::{Cli, Command, GroupBy};

fn main() -> Result<(), Box<dyn Error>> {
    let file_provider = LocalFileProvider;
    let app = App::new(file_provider);

    let cli = Cli::parse();

    match &cli.command {
        Command::Group(args) => {
            let name_transformation: &dyn NameTransformation =
                &TemplateNameTransformation::new(&args.duplicate_name)
                    .ok_or_else(|| String::from("Не подходит шаблон"))?;

            let strategy: &dyn GroupFileStrategy = match args.by {
                GroupBy::Extension => &ExtensionGroupFiles,
                GroupBy::Date => &CreationDateGroupFiles {
                    period: DatePeriod::Day,
                },
            };

            app.group_files(
                &args.source,
                &args.output,
                args.recursive,
                strategy,
                name_transformation,
                args.same_content.into(),
                args.dry_run,
            )?;
        }
        Command::History(args) => println!("Команда группировки {args:?}"),
    }

    Ok(())
}

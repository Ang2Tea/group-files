use clap::{arg, builder::OsStr, command};
use group_files::{
    App,
    outbound::{
        file_provider::DefaultFileProvider, group_files::ExtensionGroupFiles,
        name_transformation::DefaultNameTransformation,
    },
};

fn main() {
    let matches = command!()
        .arg(
            arg!([input] "Set input")
                .required(false)
                .default_value(OsStr::from(".")),
        )
        .arg(
            arg!(
                -o --output <DIR> "Set output directory"
            )
            .required(false)
            .default_value(OsStr::from(".")),
        )
        .get_matches();

    let name_transformation = DefaultNameTransformation;
    let file_provider = DefaultFileProvider;
    let group_files = ExtensionGroupFiles;

    let app = App::new(name_transformation, file_provider, group_files);

    let input = matches.get_one::<String>("input");
    let output = matches.get_one::<String>("output");

    if let (Some(input), Some(output)) = (input, output) {
        if let Err(e) = app.group_files(input, output) {
            eprintln!("{}", e)
        }
    } else {
        panic!("Not found parameters")
    }
}

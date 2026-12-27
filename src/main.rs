use clap::Parser;

mod cli;

fn main() {
    let cli = cli::Cli::parse();
    match cli.run() {
        Ok(0) => {}
        Ok(code) => std::process::exit(i32::from(code)),
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(1);
        }
    }
}

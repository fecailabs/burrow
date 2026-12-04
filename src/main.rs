mod banner;
mod calibrate;
mod cli;
mod engine;
mod links;
mod output;
mod request;
mod rules;
mod wordlist;

use clap::Parser;

#[tokio::main]
async fn main() {
    let args = cli::Cli::parse();
    let color = !args.no_color && std::env::var_os("NO_COLOR").is_none();
    if !args.quiet {
        eprint!("{}", banner::render(env!("CARGO_PKG_VERSION"), color));
    }
    if let Err(error) = engine::run(&args).await {
        eprintln!("error: {error:#}");
        std::process::exit(1);
    }
}

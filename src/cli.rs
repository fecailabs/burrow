use clap::Parser;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(
    name = "burrow",
    version,
    about = "A fast, recursive web content and endpoint fuzzer.",
    disable_help_subcommand = true
)]
pub struct Cli {
    #[arg(value_name = "URL")]
    pub targets: Vec<String>,

    #[arg(short = 'u', long = "url", value_name = "URL")]
    pub url: Vec<String>,

    #[arg(short = 'w', long = "wordlist", value_name = "FILE[:KEYWORD]")]
    pub wordlist: Vec<String>,

    #[arg(long = "mode", value_enum, default_value_t = crate::wordlist::Mode::Clusterbomb)]
    pub mode: crate::wordlist::Mode,

    #[arg(short = 'x', long = "extensions", value_name = "LIST")]
    pub extensions: Option<String>,

    #[arg(short = 't', long = "threads", default_value_t = 40)]
    pub threads: usize,

    #[arg(short = 'm', long = "method", default_value = "GET")]
    pub method: String,

    #[arg(short = 'H', long = "header", value_name = "HEADER")]
    pub headers: Vec<String>,

    #[arg(short = 'b', long = "cookie", value_name = "COOKIE")]
    pub cookie: Option<String>,

    #[arg(short = 'd', long = "data", value_name = "BODY")]
    pub data: Option<String>,

    #[arg(short = 'a', long = "agent", default_value = "burrow")]
    pub agent: String,

    #[arg(long = "timeout", default_value_t = 10)]
    pub timeout: u64,

    #[arg(long = "retries", default_value_t = 2)]
    pub retries: usize,

    #[arg(long = "rate", default_value_t = 0, value_name = "RPS")]
    pub rate: usize,

    #[arg(long = "match-codes", value_name = "LIST")]
    pub match_codes: Option<String>,

    #[arg(long = "filter-codes", value_name = "LIST")]
    pub filter_codes: Option<String>,

    #[arg(long = "match-size", value_name = "LIST")]
    pub match_size: Option<String>,

    #[arg(long = "filter-size", value_name = "LIST")]
    pub filter_size: Option<String>,

    #[arg(long = "match-words", value_name = "LIST")]
    pub match_words: Option<String>,

    #[arg(long = "filter-words", value_name = "LIST")]
    pub filter_words: Option<String>,

    #[arg(long = "match-lines", value_name = "LIST")]
    pub match_lines: Option<String>,

    #[arg(long = "filter-lines", value_name = "LIST")]
    pub filter_lines: Option<String>,

    #[arg(long = "match-regex", value_name = "RE")]
    pub match_regex: Option<String>,

    #[arg(long = "filter-regex", value_name = "RE")]
    pub filter_regex: Option<String>,

    #[arg(short = 'r', long = "recurse")]
    pub recurse: bool,

    #[arg(long = "extract-links")]
    pub extract_links: bool,

    #[arg(long = "depth", default_value_t = 4)]
    pub depth: usize,

    #[arg(short = 'L', long = "follow")]
    pub follow: bool,

    #[arg(short = 'k', long = "insecure")]
    pub insecure: bool,

    #[arg(long = "proxy", value_name = "URL")]
    pub proxy: Option<String>,

    #[arg(long = "no-calibrate")]
    pub no_calibrate: bool,

    #[arg(short = 'o', long = "output", value_name = "FILE")]
    pub output: Option<PathBuf>,

    #[arg(long = "json")]
    pub json: bool,

    #[arg(long = "csv")]
    pub csv: bool,

    #[arg(long = "md", visible_alias = "markdown")]
    pub markdown: bool,

    #[arg(long = "no-color")]
    pub no_color: bool,

    #[arg(short = 'q', long = "quiet")]
    pub quiet: bool,
}

impl Cli {
    pub fn all_targets(&self) -> Vec<String> {
        let mut out = Vec::new();
        for t in self.url.iter().chain(self.targets.iter()) {
            let t = t.trim();
            if !t.is_empty() {
                out.push(t.to_string());
            }
        }
        out
    }
}

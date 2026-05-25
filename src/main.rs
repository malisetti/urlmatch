use anyhow::Result;
use clap::Parser;
use std::io::{self, BufRead};
use urlmatch::matches_url;

#[derive(Parser)]
#[command(name = "urlmatch", version = "0.1.0", about = "Filter URLs from stdin by regex or glob pattern")]
struct Args {
    /// Regex or glob pattern to match against each URL
    pattern: String,

    /// Print lines that do not match the pattern
    #[arg(long)]
    invert: bool,

    /// Comma-separated allowed URL schemes (e.g. http,https,ftp)
    #[arg(long, value_delimiter = ',')]
    scheme: Option<Vec<String>>,

    /// Match pattern against host only instead of the full URL string
    #[arg(long)]
    host_only: bool,
}

fn main() -> Result<()> {
    let args = Args::parse();
    let scheme_filter = args.scheme.as_deref();

    let stdin = io::stdin();
    for line in stdin.lock().lines() {
        let line = line?;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        let matched = matches_url(trimmed, &args.pattern, scheme_filter, args.host_only)
            .unwrap_or(false);
        let emit = if args.invert { !matched } else { matched };
        if emit {
            println!("{trimmed}");
        }
    }

    Ok(())
}

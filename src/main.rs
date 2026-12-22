use anyhow::Result;
use clap::Parser;

use flabild::Chooser;

#[derive(Debug, Parser)]
#[command(version, about, long_about = "Generator of fake pronounceable words")]
struct Args {
    /// number of words to generate
    #[arg(short, long, default_value_t = 1)]
    number: u8,

    /// output words as a JSON array
    #[arg(short, long)]
    json: bool,
}

fn main() {
    if let Err(e) = run(Args::parse()) {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}

fn run(args: Args) -> Result<()> {
    let words = Chooser::new().take(usize::from(args.number));

    if args.json {
        let words = words.collect::<Result<Vec<_>>>()?;
        println!("{}", serde_json::to_string(&words)?);
    } else {
        for word in words {
            println!("{}", word?);
        }
    }

    Ok(())
}

use clap::Parser;
use std::path::PathBuf;

use biostudy_sanity_check::run;

#[derive(Parser)]
struct Args {
    /// Project root directory
    root: PathBuf,

    /// Output markdown report
    #[arg(short, long, default_value = "biostudy_report.md")]
    output: PathBuf,
}

fn main() {
    let args = Args::parse();

    if !args.root.exists() {
        eprintln!("❌ Project path does not exist");
        std::process::exit(1);
    }

    run( &args.root, &args.output ).expect("Internal Problems?!");


    println!("✅ Report written to {:?}", args.output);
}

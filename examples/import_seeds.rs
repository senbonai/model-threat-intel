//! One-off importer: writes one record per entry of the shipped malicious model
//! list into an archive's `records/` folder. Re-running it overwrites the same
//! files, so the output is repeatable.
//!
//! Usage: cargo run --example import_seeds -- <list.json> <archive-root>

use std::fs;
use std::path::Path;
use std::process::exit;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() != 2 {
        eprintln!("usage: import_seeds <list.json> <archive-root>");
        exit(2);
    }
    let list_path = Path::new(&args[0]);
    let root = Path::new(&args[1]);
    let list = match fs::read_to_string(list_path) {
        Ok(text) => text,
        Err(e) => {
            eprintln!("error: cannot read {}: {e}", list_path.display());
            exit(1);
        }
    };
    let seeds = match mti::seed::render(&list) {
        Ok(seeds) => seeds,
        Err(reason) => {
            eprintln!("error: {reason}");
            exit(1);
        }
    };
    for seed in &seeds {
        let path = root.join(&seed.relative);
        if let Some(parent) = path.parent() {
            if let Err(e) = fs::create_dir_all(parent) {
                eprintln!("error: cannot create {}: {e}", parent.display());
                exit(1);
            }
        }
        if let Err(e) = fs::write(&path, &seed.text) {
            eprintln!("error: cannot write {}: {e}", path.display());
            exit(1);
        }
    }
    println!("Wrote {} seed records.", seeds.len());
}

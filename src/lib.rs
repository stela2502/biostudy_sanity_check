mod scan;
mod report;
mod ai;

use std::path::Path;
use ai::ollama::Ollama;

pub fn run(root: &Path, output: &Path) -> Result<(), String> {
    let ollama = Ollama::new(); // Optional AI

    let scripts = scan::scripts::scan_scripts(root, ollama.as_ref());

    println!("SCRIPTS FOUND = {}", scripts.len());

    let mut report = scan::scripts::sanity_check(root, &scripts);
    scan::scripts::relocate_missing( &mut report,  root);

    report::markdown::write_report(&report, &scripts, output)
        .map_err(|e| format!("Failed to write report: {e}"))?;

    Ok(())
}
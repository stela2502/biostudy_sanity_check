use std::collections::{BTreeMap};
use std::path::Path;
use crate::scan::scripts::{FileHit, Report};



pub fn write_report(report: &Report, output: &Path) -> Result<(), std::io::Error> {
    let mut md = String::new();
    md.push_str("# BioStudySanityCheck\n\n");

    // Collect all hits per script
    let mut by_script: BTreeMap<String, ScriptBucket> = BTreeMap::new();

    for f in &report.missing {
        by_script.entry(f.script.clone()).or_default().missing.push(f);
    }
    for f in &report.warnings {
        by_script.entry(f.script.clone()).or_default().warnings.push(f);
    }
    for f in &report.found {
        by_script.entry(f.script.clone()).or_default().found.push(f);
    }

    // Render per-script sections
    for (script, bucket) in by_script {
        md.push_str(&format!("## {}\n", script));
        md.push_str(&format!("`{}`\n\n", script));

        if bucket.is_empty() {
            md.push_str("✅ No problems in this file.\n\n");
            continue;
        }

        // -------- Missing --------
        if !bucket.missing.is_empty() {
            md.push_str("### ❌ Missing Files\n\n");
            write_hits(&mut md, &bucket.missing);
        }

        // -------- Warnings --------
        if !bucket.warnings.is_empty() {
            md.push_str("### ⚠️ Warnings - external path \n\n");
            write_hits(&mut md, &bucket.warnings);
        }

        // -------- Found --------
        if !bucket.found.is_empty() {
            md.push_str("### ✅ Found Files\n\n");
            write_hits(&mut md, &bucket.found);
        }

        md.push('\n');
    }

    std::fs::write(output, md)?;
    Ok(())
}

fn write_hits(md: &mut String, hits: &[&FileHit]) {
    for f in hits {
        md.push_str(&format!(
            "- line {} → {}\n  `{}`\n\n",
            f.line,
            f.path.display(),
            f.snippet.trim()
        ));
    }
}



#[derive(Default)]
struct ScriptBucket<'a> {
    missing: Vec<&'a FileHit>,
    warnings: Vec<&'a FileHit>,
    found: Vec<&'a FileHit>,
}

impl<'a> ScriptBucket<'a> {
    fn is_empty(&self) -> bool {
        self.missing.is_empty() && self.warnings.is_empty() && self.found.is_empty()
    }
}

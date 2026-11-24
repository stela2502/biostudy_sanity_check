use std::path::{Path, PathBuf};
use std::collections::HashSet;
use std::fmt;

use walkdir::WalkDir;
use regex::Regex;

use crate::ai::ollama::Ollama;

#[derive(Debug)]
pub struct Script {
    pub path: PathBuf,
    pub references: Vec<FileHit>,
}

#[derive(Debug, Clone)]
pub struct FileHit {
    pub path: PathBuf,
    pub line: usize,
    pub snippet: String,
    pub script: String,
}

impl fmt::Display for FileHit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let filename = self.path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or(self.path.to_str().unwrap_or("<invalid-path>"));
        write!(
            f,
            "- {} → {}\n  script line {}: `{}`",
            filename,
            self.path.display(),
            self.line,
            self.snippet
        )
    }
}

#[derive(Debug)]
pub struct Report {
    pub found: Vec<FileHit>,
    pub missing: Vec<FileHit>, // (script, missing file)
    pub warnings: Vec<FileHit>, // like external references that might need saving!
}

pub fn scan_scripts(root: &Path, ollama: Option<&Ollama>) -> Vec<Script> {
    let mut scripts = vec![];

    for entry in WalkDir::new(root)
        .into_iter().
        filter_map(Result::ok).
        filter(|e| !is_ipynb_checkpoint(e.path())) {
        let path = entry.path();

        if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
            let valid = ["r", "py", "ipynb", "sh", "sbatch"];
            if valid.contains(&ext.to_lowercase().as_str()) {
                let references = extract_references(path, ollama);
                scripts.push(Script {
                    path: path.to_path_buf(),
                    references,
                });
            }
        }
    }

    scripts
}
fn is_ipynb_checkpoint(path: &Path) -> bool {
    path.components()
        .any(|c| c.as_os_str() == ".ipynb_checkpoints")
}

fn is_shell_like_line(line: &str) -> bool {
    let l = line.trim_start();

    l.starts_with('!')
        || l.contains('|')
        || l.contains(" >")
        || l.contains("2>")
        || l.contains("&&")
        || l.contains("||")
        || l.contains(';')
}

fn is_sane_path_token(s: &str) -> bool {
    let s = s.trim();

    // No quoting allowed in filesystem paths
    if s.contains('"') || s.contains('\'') {
        return false;
    }

    // No shell junk
    if s.contains('|') || s.contains(';') || s.contains('&') {
        return false;
    }

    // No sed/regex nonsense
    if s.contains("\\")
        || s.contains("[:")
        || s.contains("]/")
        || s.contains("/g")
        || s.contains("/d")
    {
        return false;
    }

    // Must look like a path (extension OR directory)
    if !(s.contains('/') || s.contains('.')) {
        return false;
    }

    // Don't allow leading flags
    if s.starts_with('-') {
        return false;
    }

    true
}

pub fn extract_references(path: &Path, ollama: Option<&Ollama>) -> Vec<FileHit> {
    let content = std::fs::read_to_string(path).unwrap_or_default();
    let mut found = Vec::new();
    let mut seen = HashSet::new();
    let script = format!("{}", path.display());

    // QUOTED FILES (R / Python)
    let quoted = Regex::new(
        r#"["']([^"']+\.(csv|tsv|txt|mtx|h5|h5ad|rds|bam|fastq\.gz|fq\.gz))["']"#
    ).unwrap();

    // FLAG PATHS
    let flags = Regex::new(r#"--\w+=([^\s]+)"#).unwrap();

    // SEPARATE FLAGS
    let separate = Regex::new(r#"(?m)(?:^|\s)(-[\w\d]+|--\w+)\s+([^\s]+)"#).unwrap();

    for (lineno, line) in content.lines().enumerate() {
        let ln = lineno + 1;

        for cap in quoted.captures_iter(line) {
            try_insert_hit(&mut found, &mut seen, &cap[1], ln, line, &script);
        }

        for cap in flags.captures_iter(line) {
            let value = &cap[1];

            if ! is_sane_path_token( value ){
                continue
            }

            #[cfg(debug_assertions)]
            println!("CLI MATCH {} -> {}", &cap[0], value);

            if value.starts_with('$') { continue; }
            if !value.contains('/') && !value.contains('.') { continue; }            
            if is_shell_like_line( value ) {
                continue;
            }

            try_insert_hit(&mut found, &mut seen, value, ln, line, &script);
        }

        for cap in separate.captures_iter(line) {
            let value = &cap[2];

            if value.starts_with('$') { continue; }
            if !value.contains('/') && !value.contains('.') { continue; }

            try_insert_hit(&mut found, &mut seen, value, ln, line, &script);
        }
    }

    // AI (added after regex)
    if let Some(ai) = ollama {
        match ai.analyze_script(path) {
            Ok(result) => {
                for p in result.inputs {
                    try_insert_hit(&mut found, &mut seen, &p, 0, "AI inferred", &script);
                }
            }
            Err(e) => {
                eprintln!("⚠️ AI failed for {:?}: {}", path, e);
            }
        }
    }

    found
}

pub fn relocate_missing(
    report: &mut Report,
    project_root: &Path,
) {
    let mut new_missing = Vec::new();
    let mut promoted = Vec::new();
    let mut warnings = Vec::new();

    for hit in report.missing.drain(..) {
        if let Some(new_path) = find_relocated(&hit, project_root) {

            // Promote to found
            let mut found = hit.clone();
            found.path = new_path.clone();
            promoted.push(found);

            // Add warning (original path)
            let mut warn = hit;
            warn.snippet = format!(
                "Relocated: {} → {}",
                warn.path.display(),
                new_path.display()
            );
            warnings.push(warn);

        } else {
            new_missing.push(hit);
        }
    }

    report.missing = new_missing;
    report.found.extend(promoted);
    report.warnings.extend(warnings);
}

fn find_relocated(hit: &FileHit, root: &Path) -> Option<PathBuf> {
    let target = &hit.path;

    // Only attempt relocation for absolute or upward-relative paths
    if !target.is_absolute() && !target.starts_with("..") {
        return None;
    }

    let parts: Vec<_> = target.iter().collect();
    let max_depth = parts.len();   // <- full search, no arbitrary limit

    // Try all suffixes
    for depth in 1..=max_depth {
        let suffix: PathBuf = parts[parts.len() - depth..].iter().collect();
        let guess = root.join(&suffix);

        if guess.exists() {
            return Some(guess);
        }
    }

    // Filename fallback
    if let Some(name) = target.file_name() {
        let shallow = root.join(name);
        if shallow.exists() {
            return Some(shallow);
        }
    }

    None
}


fn normalize_candidate(raw: &str) -> Option<String> {
    let mut v = raw.trim();

    // Strip shell magic prefix
    if let Some(s) = v.strip_prefix('!') {
        v = s.trim();
    }

    // Reject shell commands
    if v.contains('|') || v.contains("&&") || v.contains("||") || v.contains(';') {
        return None;
    }

    // Reject flags / options
    if v.starts_with('-') {
        return None;
    }

    // sed / regex patterns (more precise)
    if v.contains("[:")
        || v.ends_with("/g")
        || v.ends_with("/d") 
    {
        return None;
    }


    // Remove surrounding quotes
    let v = v.trim_matches(&['"', '\''][..]);

    /* Must look like filesystem path
    if !(v.contains('/') || v.contains('.')) {
        return None;
    }
    */

    Some(v.to_string())
}

fn try_insert_hit(
    found: &mut Vec<FileHit>,
    seen: &mut HashSet<PathBuf>,
    raw: &str,
    ln: usize,
    line: &str,
    script: &String,
) {
    let raw = raw.trim();

    if let Some(path) = normalize_candidate(raw) {
        insert_hit(found, seen, &path, ln, line, script );
    }else {
        println!("Rejected shell glibberish: {raw}")
    }
}

// helper function
fn insert_hit(
    out: &mut Vec<FileHit>,
    seen: &mut HashSet<PathBuf>,
    raw: &str,
    line: usize,
    snippet: &str,
    script: &String,
) {
    let pb = PathBuf::from(raw);

    if seen.insert(pb.clone()) {
        out.push(FileHit {
            path: pb,
            line,
            snippet: snippet.trim().to_string(),
            script: script.to_string(),
        });
    }
}

pub fn sanity_check(root: &Path, scripts: &[Script]) -> Report {
    let mut found = vec![];
    let mut missing = vec![];
    let mut warnings = vec![];

    let root = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());

    for s in scripts {
        let script_dir = s.path.parent().unwrap();

        #[cfg(debug_assertions)]
        println!("SCRIPT {:?} REFS: {:?}", s.path, s.references);

        for r in &s.references {

            // ABSOLUTE PATH
            if r.path.is_absolute() {
                if !r.path.starts_with(&root) {
                    warnings.push(r.clone());
                }

                if r.path.exists() {
                    let real = r.path.canonicalize().unwrap_or(r.path.clone());
                    found.push(FileHit {
                        path: real,
                        line: r.line,
                        snippet: r.snippet.clone(),
                        script: s.path.display().to_string(),
                    });
                } else {
                    missing.push(FileHit {
                        path: r.path.clone(),
                        line: r.line,
                        snippet: r.snippet.clone(),
                        script: s.path.display().to_string(),
                    });
                }

                continue;
            }

            // SCRIPT-RELATIVE FIRST
            let local_try = script_dir.join(&r.path);
            if local_try.exists() {
                let real = local_try.canonicalize().unwrap_or(local_try);
                found.push(FileHit {
                    path: real,
                    line: r.line,
                    snippet: r.snippet.clone(),
                    script: s.path.display().to_string(),
                });
                continue;
            }

            // ROOT SECOND
            let root_try = root.join(&r.path);
            if root_try.exists() {
                let real = root_try.canonicalize().unwrap_or(root_try);
                found.push(FileHit {
                    path: real,
                    line: r.line,
                    snippet: r.snippet.clone(),
                    script: s.path.display().to_string(),
                });
                continue;
            }

            // UNRESOLVED
            missing.push(FileHit {
                path: root_try,
                line: r.line,
                snippet: r.snippet.clone(),
                script: s.path.display().to_string(),
            });
        }
    }

    Report {
        found,
        missing,
        warnings,
    }
}
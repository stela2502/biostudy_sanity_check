use std::path::Path;

use biostudy_sanity_check::run;

// High-level smoke test
#[test]
fn test_detect_missing_files() {
    let project = Path::new("tests/data/test_project");
    let output = Path::new("tests/output.md");

    let _ = std::fs::remove_file(output);

    let result = run(project, output);
    assert!(result.is_ok(), "Audit failed to run");

    let report = std::fs::read_to_string(output)
        .expect("Report was not created");

    // -----------------------------
    // 1) Ensure script sections exist
    // -----------------------------
    let expected_scripts = [
        "tests/data/test_project/scripts/analyze.R",
        "tests/data/test_project/scripts/cellranger.sh",
        "tests/data/test_project/scripts/qc.py",
    ];

    for script in expected_scripts {
        assert!(
            report.contains(script),
            "Missing script section: {script}\n\n{report}"
        );
    }

    // ----------------------------------------------
    // 2) Missing file detection (script-specific)
    // ----------------------------------------------
    assert!(
        report.contains("this_file_does_not_exist.csv"),
        "Missing CSV was not detected\n\n{report}"
    );

    assert!(
        report.contains("/ref/genome"),
        "Missing external reference '/ref/genome' not detected\n\n{report}"
    );

    // ------------------------------
    // 3) Count missing entries
    // ------------------------------
    let mut missing_count = 0;
    let mut in_missing_block = false;

    for line in report.lines() {
        let line = line.trim();

        if line.starts_with("### ❌ Missing Files") {
            in_missing_block = true;
            continue;
        }

        if line.starts_with("##") {
            in_missing_block = false;
        }

        if in_missing_block && line.starts_with("- line") {
            println!("detected miissing file line: {line}");
            missing_count += 1;
        }
    }

    assert_eq!(
        missing_count, 1,
        "Expected exactly ONE missing files, got {missing_count}\n\n{report}"
    );

    // -------------------------------------
    // 4) External warning duplicate check
    // -------------------------------------
    let warning_count = report.lines()
        .filter(|l| l.contains("⚠️"))
        .count();

    assert_eq!(
        warning_count, 1,
        "Expected exactly ONE warning entry, got {warning_count}\n\n{report}"
    );

    // -------------------------------------
    // 5) Found entries count
    // -------------------------------------
    let found_count = report.lines()
        .filter(|l| l.contains("✅") && l.contains("Found Files"))
        .count();

    assert!(
        found_count >= 2,
        "Expected found files to be listed\n\n{report}"
    );

    // ------------------------------------------
    // 6) Fastq path must be confirmed as found
    // ------------------------------------------
    assert!(
        report.contains("tests/data/test_project/fastq"),
        "FASTQ path not detected as found\n\n{report}"
    );

    // relocation must be announced
    assert!(
        report.contains("Relocated: /ref/genome"),
        "Relocation warning missing\n\n{report}"
    );

    // relocated target must exist in Found
    assert!(
        report.contains("tests/data/test_project/ref/genome"),
        "Relocated path not reported as found\n\n{report}"
    );

    // ------------------------------------------
    // 7) Overlap logic: missing AND warning same path
    // ------------------------------------------
    let genome_missing = report
        .matches("/ref/genome")
        .count();

    assert_eq!(
        genome_missing, 7,
        "/ref/genome must appear 7 times as it is not found relocated\n\n{report}"
    );

    // ------------------------------------------
    // 8) QC script should NOT contain missing
    // ------------------------------------------
    let qc_block = report
        .split("## tests/data/test_project/scripts/qc.py")
        .nth(1)
        .unwrap();

    assert!(
        !qc_block.contains("Missing"),
        "QC script must not contain missing entries\n\n{qc_block}"
    );
}
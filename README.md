# BioStudySanityCheck

**BioStudySanityCheck** is a Rust command-line tool that performs sanity checks on scripted bioinformatics
project folders. It scans analysis scripts (R, Python, Bash, etc.), detects file references, and verifies
that all referenced paths exist within the project directory structure.

The output is a Markdown report listing:
- ✅ Files that exist
- ❌ Missing input files
- ⚠️ Suspicious absolute paths (e.g. /ref/genome)
- 🔁 Relocated paths inside the project tree

This makes it useful for:
- validating shared analysis projects
- reproducibility checks
- detecting broken pipelines
- preparing projects for publication or hand-over


---

## Installation

Clone and build the project using Cargo:

```bash
git clone git@github.com:stela2502/biostudy_sanity_check.git
cd biostudy_sanity_check
cargo build --release
```

The binary will be available at:

```bash
target/release/biostudy_sanity_check
```


---

## Usage

```bash
biostudy_sanity_check [OPTIONS] <ROOT>
```

### Arguments

| Argument | Description |
|----------|-------------|
| `<ROOT>` | Project root directory |


### Options

| Option | Description |
|--------|-------------|
| `-o, --output <FILE>` | Output markdown file (default: biostudy_report.md) |
| `-h, --help` | Print help |


---

## Example

```bash
biostudy_sanity_check tests/data/test_project -o report.md
```

This generates a Markdown report similar to:

```markdown
# BioStudySanityCheck

## scripts/analyze.R
`scripts/analyze.R`

### ❌ Missing Files

- line 4 → counts/this_file_does_not_exist.csv
  `missing <- read.csv("../counts/this_file_does_not_exist.csv")`

### ✅ Found Files

- line 1 → counts/matrix.mtx
  `Read10X("../counts/matrix.mtx")`
```


---

## External Path Detection

Paths that reference system-wide or hard-coded locations are detected automatically:

Example:

```markdown
### ⚠️ Warnings - external path

- line 7 → /ref/genome
  `--transcriptome=/ref/genome`

- Relocated inside project:
  `/ref/genome → project_root/ref/genome`
```

This catches:
- accidental references to cluster-specific paths
- hardcoded environments
- incorrect assumptions in scripts


---

## Supported Script Types

BioStudySanityCheck currently extracts file paths from:

- R scripts (.R)
- Python scripts (.py and .ipynb)
- Shell scripts (.sh and .sbatch)

The tool is pattern-based and designed to work on **real-world messy scripts** rather than enforcing a strict syntax.


---

## License

MIT

---

## Author

Stefan Lang

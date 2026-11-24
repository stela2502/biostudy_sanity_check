# BioStudySanityCheck

## Table of Contents

- [Scripts](#scripts)
  - [tests/data/test_project/scripts/analyze.R](#testsdatatestprojectscriptsanalyzer)
  - [tests/data/test_project/scripts/qc.py](#testsdatatestprojectscriptsqcpy)
  - [tests/data/test_project/scripts/cellranger.sh](#testsdatatestprojectscriptscellrangersh)

## tests/data/test_project/scripts/analyze.R
`tests/data/test_project/scripts/analyze.R`

### ❌ Missing Files

- this_file_does_not_exist.csv → /home/med-sal/git_Projects/biostudy_sanity_check/tests/data/test_project/../counts/this_file_does_not_exist.csv
  script line 4: `missing <- read.csv("../counts/this_file_does_not_exist.csv")`

### ✅ Found Files

- matrix.mtx → /home/med-sal/git_Projects/biostudy_sanity_check/tests/data/test_project/counts/matrix.mtx
  script line 1: `counts <- Read10X("../counts/matrix.mtx")`

- meta.csv → /home/med-sal/git_Projects/biostudy_sanity_check/tests/data/test_project/counts/meta.csv
  script line 2: `meta   <- read.csv("../counts/meta.csv")`


## tests/data/test_project/scripts/cellranger.sh
`tests/data/test_project/scripts/cellranger.sh`

### ❌ Missing Files

- some_missing_file.txt → /home/med-sal/git_Projects/biostudy_sanity_check/tests/data/test_project/some_missing_file.txt
  script line 10: `find ./ -name some_missing_file.txt`

### ✅ Found Files

- fastq → /home/med-sal/git_Projects/biostudy_sanity_check/tests/data/test_project/fastq
  script line 5: `--fastqs=../fastq \`


## tests/data/test_project/scripts/qc.py
`tests/data/test_project/scripts/qc.py`

### ✅ Found Files

- meta.csv → /home/med-sal/git_Projects/biostudy_sanity_check/tests/data/test_project/counts/meta.csv
  script line 3: `df = pd.read_csv("../counts/meta.csv")`



# BioStudySanityCheck

## tests/data/test_project/scripts/analyze.R
`tests/data/test_project/scripts/analyze.R`

### ❌ Missing Files

- line 4 → /home/med-sal/git_Projects/biostudy_sanity_check/tests/data/test_project/../counts/this_file_does_not_exist.csv
  `missing <- read.csv("../counts/this_file_does_not_exist.csv")`

### ✅ Found Files

- line 1 → /home/med-sal/git_Projects/biostudy_sanity_check/tests/data/test_project/counts/matrix.mtx
  `counts <- Read10X("../counts/matrix.mtx")`

- line 2 → /home/med-sal/git_Projects/biostudy_sanity_check/tests/data/test_project/counts/meta.csv
  `meta   <- read.csv("../counts/meta.csv")`


## tests/data/test_project/scripts/cellranger.sh
`tests/data/test_project/scripts/cellranger.sh`

### ⚠️ Warnings - external path 

- line 7 → /ref/genome
  `--transcriptome=/ref/genome`

- line 7 → /ref/genome
  `Relocated: /ref/genome → tests/data/test_project/ref/genome`

### ✅ Found Files

- line 5 → /home/med-sal/git_Projects/biostudy_sanity_check/tests/data/test_project/fastq
  `--fastqs=../fastq \`

- line 7 → tests/data/test_project/ref/genome
  `--transcriptome=/ref/genome`


## tests/data/test_project/scripts/qc.py
`tests/data/test_project/scripts/qc.py`

### ✅ Found Files

- line 3 → /home/med-sal/git_Projects/biostudy_sanity_check/tests/data/test_project/counts/meta.csv
  `df = pd.read_csv("../counts/meta.csv")`



#!/bin/bash

cellranger count \
  --id=test_run \
  --fastqs=../fastq \
  --sample=sample1 \
  --transcriptome=/ref/genome


find ./ -name some_missing_file.txt
# BioStudySanityCheck

## Warnings

⚠️ /home/med-sal/sens05_home/NAS/Sigvardsson/Mouse_Spleen_CD45/.ipynb_checkpoints/Restart_analysis_2025-checkpoint.ipynb:3227 → /projects/fs1/stefanl/Sigvardsson/Mouse_Spleen_CD45"
    "! ls -lh /projects/fs1/stefanl/Sigvardsson/Mouse_Spleen_CD45"

⚠️ /home/med-sal/sens05_home/NAS/Sigvardsson/Mouse_Spleen_CD45/Restart_analysis_2025.ipynb:2535 → /projects/fs1/stefanl/Sigvardsson/Mouse_Spleen_CD45"
    "! ls -lh /projects/fs1/stefanl/Sigvardsson/Mouse_Spleen_CD45"


## Missing Files

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/Mouse_Spleen_CD45/start_on_n4.sh:9 → /home/med-sal/sens05_home/NAS/Sigvardsson/SingSing.%j.out
    #SBATCH -o SingSing.%j.out

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/Mouse_Spleen_CD45/start_on_n4.sh:10 → /home/med-sal/sens05_home/NAS/Sigvardsson/SingSing.%j.err
    #SBATCH -e SingSing.%j.err

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/Mouse_Spleen_CD45/bend_the_cells.sh:8 → /home/med-sal/sens05_home/NAS/Sigvardsson/samp1.%j.out
    #SBATCH -o samp1.%j.out

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/Mouse_Spleen_CD45/bend_the_cells.sh:9 → /home/med-sal/sens05_home/NAS/Sigvardsson/samp1.%j.err
    #SBATCH -e samp1.%j.err

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/Mouse_Spleen_CD45/bend_the_cells.sh:12 → /home/med-sal/sens05_home/NAS/Sigvardsson/./2023_244/2023_244/2_count/PBS_CD45_Neg_gex/outs/raw_feature_bc_matrix_cellbent.h5
    singularity shell -B/projects,/local,/sw  ~/common/software/SingSingCell/1.5/SingleCells_v1.5.sif cellbender remove-background --input ./2023_244/2023_244/2_count/PBS_CD45_Neg_gex/outs/raw_feature_bc_matrix.h5 --output ./2023_244/2023_244/2_count/PBS_CD45_Neg_gex/outs/raw_feature_bc_matrix_cellbent.h5

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/Mouse_Spleen_CD45/bend_the_cells.sh:13 → /home/med-sal/sens05_home/NAS/Sigvardsson/./2023_244/2023_244/2_count/PBS_CD45_Pos_gex/outs/raw_feature_bc_matrix_cellbent.h5
    singularity shell -B/projects,/local,/sw  ~/common/software/SingSingCell/1.5/SingleCells_v1.5.sif cellbender remove-background --input ./2023_244/2023_244/2_count/PBS_CD45_Pos_gex/outs/raw_feature_bc_matrix.h5 --output ./2023_244/2023_244/2_count/PBS_CD45_Pos_gex/outs/raw_feature_bc_matrix_cellbent.h5

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/Mouse_Spleen_CD45/bend_the_cells.sh:14 → /home/med-sal/sens05_home/NAS/Sigvardsson/./2023_244/2023_244/2_count/TM_CD45_Neg_gex/outs/raw_feature_bc_matrix_cellbent.h5
    singularity shell -B/projects,/local,/sw  ~/common/software/SingSingCell/1.5/SingleCells_v1.5.sif cellbender remove-background --input ./2023_244/2023_244/2_count/TM_CD45_Neg_gex/outs/raw_feature_bc_matrix.h5 --output ./2023_244/2023_244/2_count/TM_CD45_Neg_gex/outs/raw_feature_bc_matrix_cellbent.h5

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/Mouse_Spleen_CD45/bend_the_cells.sh:15 → /home/med-sal/sens05_home/NAS/Sigvardsson/./2023_244/2023_244/2_count/TM_CD45_Pos_gex/outs/raw_feature_bc_matrix_cellbent.h5
    singularity shell -B/projects,/local,/sw  ~/common/software/SingSingCell/1.5/SingleCells_v1.5.sif cellbender remove-background --input ./2023_244/2023_244/2_count/TM_CD45_Pos_gex/outs/raw_feature_bc_matrix.h5 --output ./2023_244/2023_244/2_count/TM_CD45_Pos_gex/outs/raw_feature_bc_matrix_cellbent.h5

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/Mouse_Spleen_CD45/.ipynb_checkpoints/Analyze_all_withMito_and_Ribo-checkpoint.ipynb:654 → /home/med-sal/sens05_home/NAS/Sigvardsson/SingleR_predicted_main.csv
    "Celltypes = pd.read_csv( 'SingleR_predicted_main.csv', delimiter=\"\\t\" )\n",

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/Mouse_Spleen_CD45/.ipynb_checkpoints/Analyze_all_withMito_and_Ribo-checkpoint.ipynb:2204 → /home/med-sal/sens05_home/NAS/Sigvardsson/! head Analyze_all_louvain_sample_counts.csv
    "! head Analyze_all_louvain_sample_counts.csv"

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/Mouse_Spleen_CD45/.ipynb_checkpoints/Analyze_all_withMito_and_Ribo-checkpoint.ipynb:2475 → /home/med-sal/sens05_home/NAS/Sigvardsson/! cat Analyze_all_labels_sample_counts.csv
    "! cat Analyze_all_labels_sample_counts.csv"

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/Mouse_Spleen_CD45/.ipynb_checkpoints/Analyze_all_withMito_and_Ribo-checkpoint.ipynb:2744 → /home/med-sal/sens05_home/NAS/Sigvardsson/! head Analyze_all_louvain_CellTypes_counts.csv
    "! head Analyze_all_louvain_CellTypes_counts.csv"

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/Mouse_Spleen_CD45/.ipynb_checkpoints/Analyze_all_noSpleen_withMito_and_Ribo-checkpoint.ipynb:654 → /home/med-sal/sens05_home/NAS/Sigvardsson/SingleR_predicted_main.csv
    "Celltypes = pd.read_csv( 'SingleR_predicted_main.csv', delimiter=\"\\t\" )\n",

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/Mouse_Spleen_CD45/.ipynb_checkpoints/Analyze_all_noSpleen_withMito_and_Ribo-checkpoint.ipynb:2152 → /home/med-sal/sens05_home/NAS/Sigvardsson/! head Analyze_all_louvain_sample_counts.csv
    "! head Analyze_all_louvain_sample_counts.csv"

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/Mouse_Spleen_CD45/.ipynb_checkpoints/Analyze_all_noSpleen_withMito_and_Ribo-checkpoint.ipynb:2604 → /home/med-sal/sens05_home/NAS/Sigvardsson/! head Analyze_all_louvain_CellTypes_counts.csv
    "! head Analyze_all_louvain_CellTypes_counts.csv"

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/Mouse_Spleen_CD45/.ipynb_checkpoints/Restart_analysis_2025-checkpoint.ipynb:265 → /home/med-sal/sens05_home/NAS/Sigvardsson/d').read().split(\"\\n\")\n",
    "paths = os.popen('find ./ -name filtered_feature_bc_matrix -type d').read().split(\"\\n\")\n",

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/Mouse_Spleen_CD45/.ipynb_checkpoints/Restart_analysis_2025-checkpoint.ipynb:1373 → /home/med-sal/sens05_home/NAS/Sigvardsson/SingleR_predicted_main.csv
    "Celltypes = pd.read_csv( 'SingleR_predicted_main.csv', delimiter=\"\\t\" )\n",

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/Mouse_Spleen_CD45/.ipynb_checkpoints/Restart_analysis_2025-checkpoint.ipynb:3208 → /home/med-sal/sens05_home/NAS/Sigvardsson/*.h5ad
    "! find ./ -type f ! -name \" *checkpoin*\" ! -name '*.h5ad'  -newermt \"$(date -d '8 hours ago' +'%Y-%m-%d %H:%M:%S')\" ! -newermt \"$(date +'%Y-%m-%d %H:%M:%S')\" -exec tar -cf 20231219_first_analysis_spleen.tar {} +"

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/Mouse_Spleen_CD45/.ipynb_checkpoints/Restart_analysis_2025-checkpoint.ipynb:3208 → /home/med-sal/sens05_home/NAS/Sigvardsson/'*.h5ad'
    "! find ./ -type f ! -name \" *checkpoin*\" ! -name '*.h5ad'  -newermt \"$(date -d '8 hours ago' +'%Y-%m-%d %H:%M:%S')\" ! -newermt \"$(date +'%Y-%m-%d %H:%M:%S')\" -exec tar -cf 20231219_first_analysis_spleen.tar {} +"

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/Mouse_Spleen_CD45/.ipynb_checkpoints/Restart_analysis_2025-checkpoint.ipynb:3208 → /home/med-sal/sens05_home/NAS/Sigvardsson/20231219_first_analysis_spleen.tar
    "! find ./ -type f ! -name \" *checkpoin*\" ! -name '*.h5ad'  -newermt \"$(date -d '8 hours ago' +'%Y-%m-%d %H:%M:%S')\" ! -newermt \"$(date +'%Y-%m-%d %H:%M:%S')\" -exec tar -cf 20231219_first_analysis_spleen.tar {} +"

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/Mouse_Spleen_CD45/.ipynb_checkpoints/Restart_analysis_2025-checkpoint.ipynb:3227 → /projects/fs1/stefanl/Sigvardsson/Mouse_Spleen_CD45"
    "! ls -lh /projects/fs1/stefanl/Sigvardsson/Mouse_Spleen_CD45"

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/Mouse_Spleen_CD45/.ipynb_checkpoints/Restart_analysis_2025-checkpoint.ipynb:3247 → /home/med-sal/sens05_home/NAS/Sigvardsson/20231219_first_analysis_spleen.tar*"
    "! ls -lh 20231219_first_analysis_spleen.tar*"

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/Mouse_Spleen_CD45/.ipynb_checkpoints/Analyze_all_noSpleen-checkpoint.ipynb:186 → /home/med-sal/sens05_home/NAS/Sigvardsson/d').read().split(\"\\n\")\n",
    "paths = os.popen('find ./ -name filtered_feature_bc_matrix -type d').read().split(\"\\n\")\n",

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/Mouse_Spleen_CD45/.ipynb_checkpoints/Analyze_all_noSpleen-checkpoint.ipynb:866 → /home/med-sal/sens05_home/NAS/Sigvardsson/SingleR_predicted_main.csv
    "Celltypes = pd.read_csv( 'SingleR_predicted_main.csv', delimiter=\"\\t\" )\n",

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/Mouse_Spleen_CD45/.ipynb_checkpoints/Analyze_all_noSpleen-checkpoint.ipynb:2359 → /home/med-sal/sens05_home/NAS/Sigvardsson/! head Analyze_all_louvain_sample_counts.csv
    "! head Analyze_all_louvain_sample_counts.csv"

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/Mouse_Spleen_CD45/.ipynb_checkpoints/Analyze_all_noSpleen-checkpoint.ipynb:2823 → /home/med-sal/sens05_home/NAS/Sigvardsson/! head Analyze_all_louvain_CellTypes_counts.csv
    "! head Analyze_all_louvain_CellTypes_counts.csv"

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/Mouse_Spleen_CD45/.ipynb_checkpoints/start_on_n4-checkpoint.sh:9 → /home/med-sal/sens05_home/NAS/Sigvardsson/SingSing.%j.out
    #SBATCH -o SingSing.%j.out

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/Mouse_Spleen_CD45/.ipynb_checkpoints/start_on_n4-checkpoint.sh:10 → /home/med-sal/sens05_home/NAS/Sigvardsson/SingSing.%j.err
    #SBATCH -e SingSing.%j.err

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/Mouse_Spleen_CD45/Restart_analysis_2025.ipynb:242 → /home/med-sal/sens05_home/NAS/Sigvardsson/d').read().split(\"\\n\")\n",
    "paths = os.popen('find ./ -name filtered_feature_bc_matrix -type d').read().split(\"\\n\")\n",

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/Mouse_Spleen_CD45/Restart_analysis_2025.ipynb:2516 → /home/med-sal/sens05_home/NAS/Sigvardsson/*.h5ad
    "! find ./ -type f ! -name \" *checkpoin*\" ! -name '*.h5ad'  -newermt \"$(date -d '8 hours ago' +'%Y-%m-%d %H:%M:%S')\" ! -newermt \"$(date +'%Y-%m-%d %H:%M:%S')\" -exec tar -cf 20231219_first_analysis_spleen.tar {} +"

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/Mouse_Spleen_CD45/Restart_analysis_2025.ipynb:2516 → /home/med-sal/sens05_home/NAS/Sigvardsson/'*.h5ad'
    "! find ./ -type f ! -name \" *checkpoin*\" ! -name '*.h5ad'  -newermt \"$(date -d '8 hours ago' +'%Y-%m-%d %H:%M:%S')\" ! -newermt \"$(date +'%Y-%m-%d %H:%M:%S')\" -exec tar -cf 20231219_first_analysis_spleen.tar {} +"

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/Mouse_Spleen_CD45/Restart_analysis_2025.ipynb:2516 → /home/med-sal/sens05_home/NAS/Sigvardsson/20231219_first_analysis_spleen.tar
    "! find ./ -type f ! -name \" *checkpoin*\" ! -name '*.h5ad'  -newermt \"$(date -d '8 hours ago' +'%Y-%m-%d %H:%M:%S')\" ! -newermt \"$(date +'%Y-%m-%d %H:%M:%S')\" -exec tar -cf 20231219_first_analysis_spleen.tar {} +"

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/Mouse_Spleen_CD45/Restart_analysis_2025.ipynb:2535 → /projects/fs1/stefanl/Sigvardsson/Mouse_Spleen_CD45"
    "! ls -lh /projects/fs1/stefanl/Sigvardsson/Mouse_Spleen_CD45"

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/Mouse_Spleen_CD45/Restart_analysis_2025.ipynb:2555 → /home/med-sal/sens05_home/NAS/Sigvardsson/20231219_first_analysis_spleen.tar*"
    "! ls -lh 20231219_first_analysis_spleen.tar*"

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/Export_Gene_names_For_Autolog_Table_Creation.ipynb:919 → /home/med-sal/sens05_home/NAS/Sigvardsson/matrix.mtx
    "    scipy.io.mmwrite(os.path.join(opath, 'matrix.mtx'), expr_matrix)\n",

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/Export_Gene_names_For_Autolog_Table_Creation.ipynb:926 → /home/med-sal/sens05_home/NAS/Sigvardsson/features.tsv
    "with open( os.path.join(opath, 'features.tsv'), 'w') as f:\n",

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/Export_Gene_names_For_Autolog_Table_Creation.ipynb:932 → /home/med-sal/sens05_home/NAS/Sigvardsson/barcodes.tsv
    "with open( os.path.join(opath,'barcodes.tsv'), 'w') as f:\n",

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/create_summarizes_eries.R:19 → /home/med-sal/sens05_home/NAS/Sigvardsson/.counts.txt
    colnames(data) <- gsub(".counts.txt", "", file)  # Remove .counts.txt from the column name

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/start_Scanpy_XL.sbatch:8 → /home/med-sal/sens05_home/NAS/Sigvardsson/SingSin16.%j.out
    #SBATCH -o SingSin16.%j.out

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/start_Scanpy_XL.sbatch:9 → /home/med-sal/sens05_home/NAS/Sigvardsson/SingSin16.%j.err
    #SBATCH -e SingSin16.%j.err

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/Micke_Experiment2.ipynb:248 → /home/med-sal/sens05_home/NAS/Sigvardsson/d').read().split(\"\\n\")\n",
    "paths = os.popen('find -L ./ -name filtered_feature_bc_matrix -type d').read().split(\"\\n\")\n",

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/.ipynb_checkpoints/BatchCorrectionHolistic-checkpoint.ipynb:283 → /home/med-sal/sens05_home/NAS/Sigvardsson/d').read().split(\"\\n\")\n",
    "paths = os.popen('find -L ./ -name filtered_feature_bc_matrix -type d').read().split(\"\\n\")\n",

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/.ipynb_checkpoints/Micke_Experiment1_from_raw_h5ad_mapped_with_scvi-checkpoint.ipynb:1106 → /home/med-sal/sens05_home/NAS/Sigvardsson/Experiment3_Spleen_only.h5ad
    "adata = anndata.read_h5ad('Experiment3_Spleen_only.h5ad')"

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/.ipynb_checkpoints/Micke_Experiment3-checkpoint.ipynb:246 → /home/med-sal/sens05_home/NAS/Sigvardsson/d').read().split(\"\\n\")\n",
    "paths = os.popen('find -L ./ -name filtered_feature_bc_matrix -type d').read().split(\"\\n\")\n",

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/.ipynb_checkpoints/Micke_Experiment3-checkpoint.ipynb:1093 → /home/med-sal/sens05_home/NAS/Sigvardsson/Experiment3_Spleen_only.h5ad
    "adata.write('Experiment3_Spleen_only.h5ad')"

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/.ipynb_checkpoints/create_summarizes_eries-checkpoint.R:7 → /home/med-sal/sens05_home/NAS/Sigvardsson/GSM1662409_E12.5_090410_FL1_lox_lox_EpoCre_KO.counts.txt
    "GSM1662409_E12.5_090410_FL1_lox_lox_EpoCre_KO.counts.txt",

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/.ipynb_checkpoints/create_summarizes_eries-checkpoint.R:8 → /home/med-sal/sens05_home/NAS/Sigvardsson/GSM1662413_E12.5_290410_FL4_wt_ko_EpoCre_het.counts.txt
    "GSM1662413_E12.5_290410_FL4_wt_ko_EpoCre_het.counts.txt",

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/.ipynb_checkpoints/create_summarizes_eries-checkpoint.R:9 → /home/med-sal/sens05_home/NAS/Sigvardsson/GSM1662410_E12.5_090410_FL3_lox_wt_EpoCre_het.counts.txt
    "GSM1662410_E12.5_090410_FL3_lox_wt_EpoCre_het.counts.txt",

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/.ipynb_checkpoints/create_summarizes_eries-checkpoint.R:10 → /home/med-sal/sens05_home/NAS/Sigvardsson/GSM1662414_E12.5_290410_FL5_lox_lox_NEG_WT.counts.txt
    "GSM1662414_E12.5_290410_FL5_lox_lox_NEG_WT.counts.txt",

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/.ipynb_checkpoints/create_summarizes_eries-checkpoint.R:11 → /home/med-sal/sens05_home/NAS/Sigvardsson/GSM1662411_E12.5_090410_FL7_lox_lox_NEG_WT.counts.txt
    "GSM1662411_E12.5_090410_FL7_lox_lox_NEG_WT.counts.txt",

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/.ipynb_checkpoints/create_summarizes_eries-checkpoint.R:12 → /home/med-sal/sens05_home/NAS/Sigvardsson/GSM1662415_E12.5_290410_FL7_lox_lox_EpoCre_KO.counts.txt
    "GSM1662415_E12.5_290410_FL7_lox_lox_EpoCre_KO.counts.txt",

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/.ipynb_checkpoints/create_summarizes_eries-checkpoint.R:13 → /home/med-sal/sens05_home/NAS/Sigvardsson/GSM1662412_E12.5_290410_FL2_wt_ko_EpoCre_het.counts.txt
    "GSM1662412_E12.5_290410_FL2_wt_ko_EpoCre_het.counts.txt"

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/.ipynb_checkpoints/create_summarizes_eries-checkpoint.R:19 → /home/med-sal/sens05_home/NAS/Sigvardsson/.counts.txt
    colnames(data) <- gsub(".counts.txt", "", file)  # Remove .counts.txt from the column name

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/.ipynb_checkpoints/Micke_Experiment2-checkpoint.ipynb:250 → /home/med-sal/sens05_home/NAS/Sigvardsson/d').read().split(\"\\n\")\n",
    "paths = os.popen('find -L ./ -name filtered_feature_bc_matrix -type d').read().split(\"\\n\")\n",

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/.ipynb_checkpoints/Micke_Experiment2-checkpoint.ipynb:1099 → /home/med-sal/sens05_home/NAS/Sigvardsson/Experiment2_BM_only.h5ad
    "adata.write('Experiment2_BM_only.h5ad')"

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/.ipynb_checkpoints/Prepare_4_CellPhoneDB_louvain15_merge.98-checkpoint.ipynb:27 → /home/med-sal/sens05_home/NAS/Sigvardsson/Hongze_healthy_2020_10_downsampled_1000_2D_overclustered.h5ad
    "x = as_cellexalvrR( 'Hongze_healthy_2020_10_downsampled_1000_2D_overclustered.h5ad', embeddings='umap', embeddingDims=2, specie = 'uman')\n",

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/.ipynb_checkpoints/Prepare_4_CellPhoneDB_louvain15_merge.98-checkpoint.ipynb:618 → /home/med-sal/sens05_home/NAS/Sigvardsson/CellPhoneDBin_louvain15_merged.98_renamed/louvain15_merged.98_renamed_stats.csv
    "'CellPhoneDBin_louvain15_merged.98_renamed/louvain15_merged.98_renamed_stats.csv'"

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/.ipynb_checkpoints/Prepare_4_CellPhoneDB_louvain15_merge.98-checkpoint.ipynb:621 → /home/med-sal/sens05_home/NAS/Sigvardsson/CellPhoneDBin\\_louvain15\\_merged.98\\_renamed/louvain15\\_merged.98\\_renamed\\_stats.csv
    "'CellPhoneDBin\\_louvain15\\_merged.98\\_renamed/louvain15\\_merged.98\\_renamed\\_stats.csv'"

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/.ipynb_checkpoints/Prepare_4_CellPhoneDB_louvain15_merge.98-checkpoint.ipynb:653 → /home/med-sal/sens05_home/NAS/Sigvardsson/features.tsv
    "#writeLines(rownames(cellexalObj@data), file.path(path,'features.tsv'))\n",

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/.ipynb_checkpoints/Prepare_4_CellPhoneDB_louvain15_merge.98-checkpoint.ipynb:654 → /home/med-sal/sens05_home/NAS/Sigvardsson/barcodes.tsv
    "#writeLines(colnames(cellexalObj@data), file.path(path,'barcodes.tsv'))\n",

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/.ipynb_checkpoints/Prepare_4_CellPhoneDB_louvain15_merge.98-checkpoint.ipynb:655 → /home/med-sal/sens05_home/NAS/Sigvardsson/matrix.mtx
    "#writeMM(cellexalObj@data, file=file.path(path,'matrix.mtx'))"

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/.ipynb_checkpoints/Prepare_4_CellPhoneDB_louvain15_merge.98-checkpoint.ipynb:671 → /home/med-sal/sens05_home/NAS/Sigvardsson/CellPhone_meta.txt
    "<ol class=list-inline><li>'AA_Start_louvain15_merged.98_renamed.html'</li><li>'cellexalObj.RData'</li><li>'CellPhone_meta.txt'</li><li>'groupingVR.txt'</li><li>'louvain15_merged.98_renamed'</li><li>'mainServer.sessionName'</li></ol>\n"

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/.ipynb_checkpoints/Prepare_4_CellPhoneDB_louvain15_merge.98-checkpoint.ipynb:671 → /home/med-sal/sens05_home/NAS/Sigvardsson/groupingVR.txt
    "<ol class=list-inline><li>'AA_Start_louvain15_merged.98_renamed.html'</li><li>'cellexalObj.RData'</li><li>'CellPhone_meta.txt'</li><li>'groupingVR.txt'</li><li>'louvain15_merged.98_renamed'</li><li>'mainServer.sessionName'</li></ol>\n"

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/.ipynb_checkpoints/Prepare_4_CellPhoneDB_louvain15_merge.98-checkpoint.ipynb:677 → /home/med-sal/sens05_home/NAS/Sigvardsson/CellPhone\\_meta.txt
    "\\item 'CellPhone\\_meta.txt'\n",

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/.ipynb_checkpoints/Prepare_4_CellPhoneDB_louvain15_merge.98-checkpoint.ipynb:788 → /home/med-sal/sens05_home/NAS/Sigvardsson/cellphonedb method statistical-analysis --counts-data gene_name --project-name louvain15_merged.98_renamed CellPhoneDBin_louvain15_merged.98_renamed/CellPhone_meta.txt CellPhoneDBin_louvain15_merged.98_renamed/CellPhone_data.txt
    "'cellphonedb method statistical-analysis --counts-data gene_name --project-name louvain15_merged.98_renamed CellPhoneDBin_louvain15_merged.98_renamed/CellPhone_meta.txt CellPhoneDBin_louvain15_merged.98_renamed/CellPhone_data.txt'"

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/.ipynb_checkpoints/Prepare_4_CellPhoneDB_louvain15_merge.98-checkpoint.ipynb:791 → /home/med-sal/sens05_home/NAS/Sigvardsson/cellphonedb method statistical-analysis --counts-data gene\\_name --project-name louvain15\\_merged.98\\_renamed CellPhoneDBin\\_louvain15\\_merged.98\\_renamed/CellPhone\\_meta.txt CellPhoneDBin\\_louvain15\\_merged.98\\_renamed/CellPhone\\_data.txt
    "'cellphonedb method statistical-analysis --counts-data gene\\_name --project-name louvain15\\_merged.98\\_renamed CellPhoneDBin\\_louvain15\\_merged.98\\_renamed/CellPhone\\_meta.txt CellPhoneDBin\\_louvain15\\_merged.98\\_renamed/CellPhone\\_data.txt'"

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/.ipynb_checkpoints/Prepare_4_CellPhoneDB_louvain15_merge.98-checkpoint.ipynb:847 → /home/med-sal/sens05_home/NAS/Sigvardsson/cellphonedb plot heatmap-plot --pvalues-path out/louvain15_merged.98_renamed/pvalues.txt CellPhoneDBin_louvain15_merged.98_renamed/CellPhone_meta.txt
    "'cellphonedb plot heatmap-plot --pvalues-path out/louvain15_merged.98_renamed/pvalues.txt CellPhoneDBin_louvain15_merged.98_renamed/CellPhone_meta.txt'"

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/.ipynb_checkpoints/Prepare_4_CellPhoneDB_louvain15_merge.98-checkpoint.ipynb:850 → /home/med-sal/sens05_home/NAS/Sigvardsson/cellphonedb plot heatmap-plot --pvalues-path out/louvain15\\_merged.98\\_renamed/pvalues.txt CellPhoneDBin\\_louvain15\\_merged.98\\_renamed/CellPhone\\_meta.txt
    "'cellphonedb plot heatmap-plot --pvalues-path out/louvain15\\_merged.98\\_renamed/pvalues.txt CellPhoneDBin\\_louvain15\\_merged.98\\_renamed/CellPhone\\_meta.txt'"

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/.ipynb_checkpoints/Export_Gene_names_For_Autolog_Table_Creation-checkpoint.ipynb:46 → /home/med-sal/sens05_home/NAS/Sigvardsson/2025_merged_Stroma_samples_gene_names.txt
    "with open('2025_merged_Stroma_samples_gene_names.txt', 'w') as f:\n",

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/.ipynb_checkpoints/Export_Gene_names_For_Autolog_Table_Creation-checkpoint.ipynb:191 → /home/med-sal/sens05_home/NAS/Sigvardsson/2025_merged_Stroma_samples_gene_human_orthologues.txt
    "ortholog = pd.read_csv('2025_merged_Stroma_samples_gene_human_orthologues.txt', sep=\"\\t\")\n",

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/.ipynb_checkpoints/Export_Gene_names_For_Autolog_Table_Creation-checkpoint.ipynb:919 → /home/med-sal/sens05_home/NAS/Sigvardsson/matrix.mtx
    "    scipy.io.mmwrite(os.path.join(opath, 'matrix.mtx'), expr_matrix)\n",

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/.ipynb_checkpoints/Export_Gene_names_For_Autolog_Table_Creation-checkpoint.ipynb:926 → /home/med-sal/sens05_home/NAS/Sigvardsson/features.tsv
    "with open( os.path.join(opath, 'features.tsv'), 'w') as f:\n",

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/.ipynb_checkpoints/Export_Gene_names_For_Autolog_Table_Creation-checkpoint.ipynb:932 → /home/med-sal/sens05_home/NAS/Sigvardsson/barcodes.tsv
    "with open( os.path.join(opath,'barcodes.tsv'), 'w') as f:\n",

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/.ipynb_checkpoints/AnnotateCellTypesUsingAI-checkpoint.ipynb:42 → /home/med-sal/sens05_home/NAS/Sigvardsson/your_analyzed_anndata.h5ad
    "adata= anndata.read('your_analyzed_anndata.h5ad')\n",

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/Micke_Experiment2_from_raw_h5ad_old.ipynb:248 → /home/med-sal/sens05_home/NAS/Sigvardsson/d').read().split(\"\\n\")\n",
    "paths = os.popen('find -L ./ -name filtered_feature_bc_matrix -type d').read().split(\"\\n\")\n",

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/WhatCanWeUseFromHere.ipynb:314 → /home/med-sal/sens05_home/NAS/Sigvardsson/d').read().split(\"\\n\")\n",
    "paths = os.popen('find -L ./ -name filtered_feature_bc_matrix -type d').read().split(\"\\n\")\n",

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/Micke_Experiment3_from_raw_h5ad_old.ipynb:246 → /home/med-sal/sens05_home/NAS/Sigvardsson/d').read().split(\"\\n\")\n",
    "paths = os.popen('find -L ./ -name filtered_feature_bc_matrix -type d').read().split(\"\\n\")\n",

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/2025_merged_Strome_Create_humaized_mtx_data.ipynb:47 → /home/med-sal/sens05_home/NAS/Sigvardsson/matrix.mtx
    "    scipy.io.mmwrite(os.path.join(opath, 'matrix.mtx'), expr_matrix)\n",

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/2025_merged_Strome_Create_humaized_mtx_data.ipynb:54 → /home/med-sal/sens05_home/NAS/Sigvardsson/features.tsv
    "with open( os.path.join(opath, 'features.tsv'), 'w') as f:\n",

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/2025_merged_Strome_Create_humaized_mtx_data.ipynb:60 → /home/med-sal/sens05_home/NAS/Sigvardsson/barcodes.tsv
    "with open( os.path.join(opath,'barcodes.tsv'), 'w') as f:\n",

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/Micke_Experiment1.ipynb:221 → /home/med-sal/sens05_home/NAS/Sigvardsson/d').read().split(\"\\n\")\n",
    "paths = os.popen('find -L ./ -name filtered_feature_bc_matrix -type d').read().split(\"\\n\")\n",

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/translate_mouse_genes_2_human.R:27 → /home/med-sal/sens05_home/NAS/Sigvardsson/Usage: Rscript translate_mouse_genes_2_human.R -g input.txt -o output.txt
    stop("Usage: Rscript translate_mouse_genes_2_human.R -g input.txt -o output.txt")

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/translate_mouse_genes_2_human.R:27 → /home/med-sal/sens05_home/NAS/Sigvardsson/input.txt
    stop("Usage: Rscript translate_mouse_genes_2_human.R -g input.txt -o output.txt")

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/translate_mouse_genes_2_human.R:27 → /home/med-sal/sens05_home/NAS/Sigvardsson/output.txt")
    stop("Usage: Rscript translate_mouse_genes_2_human.R -g input.txt -o output.txt")

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/Micke_Experiment3.ipynb:246 → /home/med-sal/sens05_home/NAS/Sigvardsson/d').read().split(\"\\n\")\n",
    "paths = os.popen('find -L ./ -name filtered_feature_bc_matrix -type d').read().split(\"\\n\")\n",

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/Prepare_4_CellPhoneDB_louvain15_merge.98.ipynb:27 → /home/med-sal/sens05_home/NAS/Sigvardsson/Hongze_healthy_2020_10_downsampled_1000_2D_overclustered.h5ad
    "x = as_cellexalvrR( 'Hongze_healthy_2020_10_downsampled_1000_2D_overclustered.h5ad', embeddings='umap', embeddingDims=2, specie = 'uman')\n",

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/Prepare_4_CellPhoneDB_louvain15_merge.98.ipynb:618 → /home/med-sal/sens05_home/NAS/Sigvardsson/CellPhoneDBin_louvain15_merged.98_renamed/louvain15_merged.98_renamed_stats.csv
    "'CellPhoneDBin_louvain15_merged.98_renamed/louvain15_merged.98_renamed_stats.csv'"

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/Prepare_4_CellPhoneDB_louvain15_merge.98.ipynb:621 → /home/med-sal/sens05_home/NAS/Sigvardsson/CellPhoneDBin\\_louvain15\\_merged.98\\_renamed/louvain15\\_merged.98\\_renamed\\_stats.csv
    "'CellPhoneDBin\\_louvain15\\_merged.98\\_renamed/louvain15\\_merged.98\\_renamed\\_stats.csv'"

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/Prepare_4_CellPhoneDB_louvain15_merge.98.ipynb:653 → /home/med-sal/sens05_home/NAS/Sigvardsson/features.tsv
    "#writeLines(rownames(cellexalObj@data), file.path(path,'features.tsv'))\n",

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/Prepare_4_CellPhoneDB_louvain15_merge.98.ipynb:654 → /home/med-sal/sens05_home/NAS/Sigvardsson/barcodes.tsv
    "#writeLines(colnames(cellexalObj@data), file.path(path,'barcodes.tsv'))\n",

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/Prepare_4_CellPhoneDB_louvain15_merge.98.ipynb:655 → /home/med-sal/sens05_home/NAS/Sigvardsson/matrix.mtx
    "#writeMM(cellexalObj@data, file=file.path(path,'matrix.mtx'))"

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/Prepare_4_CellPhoneDB_louvain15_merge.98.ipynb:671 → /home/med-sal/sens05_home/NAS/Sigvardsson/CellPhone_meta.txt
    "<ol class=list-inline><li>'AA_Start_louvain15_merged.98_renamed.html'</li><li>'cellexalObj.RData'</li><li>'CellPhone_meta.txt'</li><li>'groupingVR.txt'</li><li>'louvain15_merged.98_renamed'</li><li>'mainServer.sessionName'</li></ol>\n"

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/Prepare_4_CellPhoneDB_louvain15_merge.98.ipynb:671 → /home/med-sal/sens05_home/NAS/Sigvardsson/groupingVR.txt
    "<ol class=list-inline><li>'AA_Start_louvain15_merged.98_renamed.html'</li><li>'cellexalObj.RData'</li><li>'CellPhone_meta.txt'</li><li>'groupingVR.txt'</li><li>'louvain15_merged.98_renamed'</li><li>'mainServer.sessionName'</li></ol>\n"

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/Prepare_4_CellPhoneDB_louvain15_merge.98.ipynb:677 → /home/med-sal/sens05_home/NAS/Sigvardsson/CellPhone\\_meta.txt
    "\\item 'CellPhone\\_meta.txt'\n",

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/Prepare_4_CellPhoneDB_louvain15_merge.98.ipynb:788 → /home/med-sal/sens05_home/NAS/Sigvardsson/cellphonedb method statistical-analysis --counts-data gene_name --project-name louvain15_merged.98_renamed CellPhoneDBin_louvain15_merged.98_renamed/CellPhone_meta.txt CellPhoneDBin_louvain15_merged.98_renamed/CellPhone_data.txt
    "'cellphonedb method statistical-analysis --counts-data gene_name --project-name louvain15_merged.98_renamed CellPhoneDBin_louvain15_merged.98_renamed/CellPhone_meta.txt CellPhoneDBin_louvain15_merged.98_renamed/CellPhone_data.txt'"

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/Prepare_4_CellPhoneDB_louvain15_merge.98.ipynb:791 → /home/med-sal/sens05_home/NAS/Sigvardsson/cellphonedb method statistical-analysis --counts-data gene\\_name --project-name louvain15\\_merged.98\\_renamed CellPhoneDBin\\_louvain15\\_merged.98\\_renamed/CellPhone\\_meta.txt CellPhoneDBin\\_louvain15\\_merged.98\\_renamed/CellPhone\\_data.txt
    "'cellphonedb method statistical-analysis --counts-data gene\\_name --project-name louvain15\\_merged.98\\_renamed CellPhoneDBin\\_louvain15\\_merged.98\\_renamed/CellPhone\\_meta.txt CellPhoneDBin\\_louvain15\\_merged.98\\_renamed/CellPhone\\_data.txt'"

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/Prepare_4_CellPhoneDB_louvain15_merge.98.ipynb:847 → /home/med-sal/sens05_home/NAS/Sigvardsson/cellphonedb plot heatmap-plot --pvalues-path out/louvain15_merged.98_renamed/pvalues.txt CellPhoneDBin_louvain15_merged.98_renamed/CellPhone_meta.txt
    "'cellphonedb plot heatmap-plot --pvalues-path out/louvain15_merged.98_renamed/pvalues.txt CellPhoneDBin_louvain15_merged.98_renamed/CellPhone_meta.txt'"

❌ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/Prepare_4_CellPhoneDB_louvain15_merge.98.ipynb:850 → /home/med-sal/sens05_home/NAS/Sigvardsson/cellphonedb plot heatmap-plot --pvalues-path out/louvain15\\_merged.98\\_renamed/pvalues.txt CellPhoneDBin\\_louvain15\\_merged.98\\_renamed/CellPhone\\_meta.txt
    "'cellphonedb plot heatmap-plot --pvalues-path out/louvain15\\_merged.98\\_renamed/pvalues.txt CellPhoneDBin\\_louvain15\\_merged.98\\_renamed/CellPhone\\_meta.txt'"

## Found Files

✅ /home/med-sal/sens05_home/NAS/Sigvardsson/Mouse_Spleen_CD45/bend_the_cells.sh:12 → /home/med-sal/sens05_home/NAS/Sigvardsson/Mouse_Spleen_CD45/2023_244/2023_244/2_count/PBS_CD45_Neg_gex/outs/raw_feature_bc_matrix.h5
    singularity shell -B/projects,/local,/sw  ~/common/software/SingSingCell/1.5/SingleCells_v1.5.sif cellbender remove-background --input ./2023_244/2023_244/2_count/PBS_CD45_Neg_gex/outs/raw_feature_bc_matrix.h5 --output ./2023_244/2023_244/2_count/PBS_CD45_Neg_gex/outs/raw_feature_bc_matrix_cellbent.h5

✅ /home/med-sal/sens05_home/NAS/Sigvardsson/Mouse_Spleen_CD45/bend_the_cells.sh:13 → /home/med-sal/sens05_home/NAS/Sigvardsson/Mouse_Spleen_CD45/2023_244/2023_244/2_count/PBS_CD45_Pos_gex/outs/raw_feature_bc_matrix.h5
    singularity shell -B/projects,/local,/sw  ~/common/software/SingSingCell/1.5/SingleCells_v1.5.sif cellbender remove-background --input ./2023_244/2023_244/2_count/PBS_CD45_Pos_gex/outs/raw_feature_bc_matrix.h5 --output ./2023_244/2023_244/2_count/PBS_CD45_Pos_gex/outs/raw_feature_bc_matrix_cellbent.h5

✅ /home/med-sal/sens05_home/NAS/Sigvardsson/Mouse_Spleen_CD45/bend_the_cells.sh:14 → /home/med-sal/sens05_home/NAS/Sigvardsson/Mouse_Spleen_CD45/2023_244/2023_244/2_count/TM_CD45_Neg_gex/outs/raw_feature_bc_matrix.h5
    singularity shell -B/projects,/local,/sw  ~/common/software/SingSingCell/1.5/SingleCells_v1.5.sif cellbender remove-background --input ./2023_244/2023_244/2_count/TM_CD45_Neg_gex/outs/raw_feature_bc_matrix.h5 --output ./2023_244/2023_244/2_count/TM_CD45_Neg_gex/outs/raw_feature_bc_matrix_cellbent.h5

✅ /home/med-sal/sens05_home/NAS/Sigvardsson/Mouse_Spleen_CD45/bend_the_cells.sh:15 → /home/med-sal/sens05_home/NAS/Sigvardsson/Mouse_Spleen_CD45/2023_244/2023_244/2_count/TM_CD45_Pos_gex/outs/raw_feature_bc_matrix.h5
    singularity shell -B/projects,/local,/sw  ~/common/software/SingSingCell/1.5/SingleCells_v1.5.sif cellbender remove-background --input ./2023_244/2023_244/2_count/TM_CD45_Pos_gex/outs/raw_feature_bc_matrix.h5 --output ./2023_244/2023_244/2_count/TM_CD45_Pos_gex/outs/raw_feature_bc_matrix_cellbent.h5

✅ /home/med-sal/sens05_home/NAS/Sigvardsson/Mouse_Spleen_CD45/Restart_analysis_2025.ipynb:1081 → /home/med-sal/sens05_home/NAS/Sigvardsson/Mouse_Spleen_CD45/SingleR_predicted_main.csv
    "Celltypes = pd.read_csv( 'SingleR_predicted_main.csv', delimiter=\"\\t\" )\n",

✅ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/Export_Gene_names_For_Autolog_Table_Creation.ipynb:46 → /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/2025_merged_Stroma_samples_gene_names.txt
    "with open('2025_merged_Stroma_samples_gene_names.txt', 'w') as f:\n",

✅ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/Export_Gene_names_For_Autolog_Table_Creation.ipynb:191 → /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/2025_merged_Stroma_samples_gene_human_orthologues.txt
    "ortholog = pd.read_csv('2025_merged_Stroma_samples_gene_human_orthologues.txt', sep=\"\\t\")\n",

✅ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/download_Ery_data.sh:9 → /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/GSM1662409_E12.5_090410_FL1_lox_lox_EpoCre_KO.counts.txt
    mget "GSM1662409_E12.5_090410_FL1_lox_lox_EpoCre_KO.counts.txt"

✅ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/download_Ery_data.sh:10 → /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/GSM1662415_E12.5_290410_FL7_lox_lox_EpoCre_KO.counts.txt
    mget "GSM1662415_E12.5_290410_FL7_lox_lox_EpoCre_KO.counts.txt"

✅ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/download_Ery_data.sh:11 → /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/GSM1662413_E12.5_290410_FL4_wt_ko_EpoCre_het.counts.txt
    mget "GSM1662413_E12.5_290410_FL4_wt_ko_EpoCre_het.counts.txt"

✅ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/download_Ery_data.sh:12 → /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/GSM1662412_E12.5_290410_FL2_wt_ko_EpoCre_het.counts.txt
    mget "GSM1662412_E12.5_290410_FL2_wt_ko_EpoCre_het.counts.txt"

✅ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/download_Ery_data.sh:13 → /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/GSM1662410_E12.5_090410_FL3_lox_wt_EpoCre_het.counts.txt
    mget "GSM1662410_E12.5_090410_FL3_lox_wt_EpoCre_het.counts.txt"

✅ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/download_Ery_data.sh:14 → /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/GSM1662411_E12.5_090410_FL7_lox_lox_NEG_WT.counts.txt
    mget "GSM1662411_E12.5_090410_FL7_lox_lox_NEG_WT.counts.txt"

✅ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/download_Ery_data.sh:15 → /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/GSM1662414_E12.5_290410_FL5_lox_lox_NEG_WT.counts.txt
    mget "GSM1662414_E12.5_290410_FL5_lox_lox_NEG_WT.counts.txt"

✅ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/download_Ery_data.sh:16 → /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/E-GEOD-68083.idf.txt
    mget "E-GEOD-68083.idf.txt"

✅ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/download_Ery_data.sh:17 → /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/E-GEOD-68083.sdrf.txt
    mget "E-GEOD-68083.sdrf.txt"

✅ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/Micke_Experiment1_from_raw_h5ad_mapped_with_scvi.ipynb:1385 → /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/Experiment3_Spleen_only.h5ad
    "adata = anndata.read_h5ad('Experiment3_Spleen_only.h5ad')"

✅ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/create_summarizes_eries.R:7 → /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/GSM1662409_E12.5_090410_FL1_lox_lox_EpoCre_KO.counts.txt
    "GSM1662409_E12.5_090410_FL1_lox_lox_EpoCre_KO.counts.txt",

✅ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/create_summarizes_eries.R:8 → /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/GSM1662413_E12.5_290410_FL4_wt_ko_EpoCre_het.counts.txt
    "GSM1662413_E12.5_290410_FL4_wt_ko_EpoCre_het.counts.txt",

✅ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/create_summarizes_eries.R:9 → /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/GSM1662410_E12.5_090410_FL3_lox_wt_EpoCre_het.counts.txt
    "GSM1662410_E12.5_090410_FL3_lox_wt_EpoCre_het.counts.txt",

✅ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/create_summarizes_eries.R:10 → /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/GSM1662414_E12.5_290410_FL5_lox_lox_NEG_WT.counts.txt
    "GSM1662414_E12.5_290410_FL5_lox_lox_NEG_WT.counts.txt",

✅ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/create_summarizes_eries.R:11 → /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/GSM1662411_E12.5_090410_FL7_lox_lox_NEG_WT.counts.txt
    "GSM1662411_E12.5_090410_FL7_lox_lox_NEG_WT.counts.txt",

✅ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/create_summarizes_eries.R:12 → /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/GSM1662415_E12.5_290410_FL7_lox_lox_EpoCre_KO.counts.txt
    "GSM1662415_E12.5_290410_FL7_lox_lox_EpoCre_KO.counts.txt",

✅ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/create_summarizes_eries.R:13 → /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/GSM1662412_E12.5_290410_FL2_wt_ko_EpoCre_het.counts.txt
    "GSM1662412_E12.5_290410_FL2_wt_ko_EpoCre_het.counts.txt"

✅ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/Micke_Experiment2.ipynb:248 → /home/med-sal/sens05_home/NAS/Sigvardsson/20250219
    "paths = os.popen('find -L ./ -name filtered_feature_bc_matrix -type d').read().split(\"\\n\")\n",

✅ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/Micke_Experiment2.ipynb:1097 → /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/Experiment2_BM_only.h5ad
    "adata.write('Experiment2_BM_only.h5ad')"

✅ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/.ipynb_checkpoints/BatchCorrectionHolistic-checkpoint.ipynb:283 → /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/.ipynb_checkpoints
    "paths = os.popen('find -L ./ -name filtered_feature_bc_matrix -type d').read().split(\"\\n\")\n",

✅ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/.ipynb_checkpoints/Micke_Experiment3-checkpoint.ipynb:246 → /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/.ipynb_checkpoints
    "paths = os.popen('find -L ./ -name filtered_feature_bc_matrix -type d').read().split(\"\\n\")\n",

✅ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/.ipynb_checkpoints/Micke_Experiment2-checkpoint.ipynb:250 → /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/.ipynb_checkpoints
    "paths = os.popen('find -L ./ -name filtered_feature_bc_matrix -type d').read().split(\"\\n\")\n",

✅ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/Micke_Experiment2_from_raw_h5ad_old.ipynb:248 → /home/med-sal/sens05_home/NAS/Sigvardsson/20250219
    "paths = os.popen('find -L ./ -name filtered_feature_bc_matrix -type d').read().split(\"\\n\")\n",

✅ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/Micke_Experiment2_from_raw_h5ad_old.ipynb:1097 → /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/Experiment2_BM_only.h5ad
    "adata.write('Experiment2_BM_only.h5ad')"

✅ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/WhatCanWeUseFromHere.ipynb:314 → /home/med-sal/sens05_home/NAS/Sigvardsson/20250219
    "paths = os.popen('find -L ./ -name filtered_feature_bc_matrix -type d').read().split(\"\\n\")\n",

✅ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/WhatCanWeUseFromHere.ipynb:3051 → /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/WhatCaWeDoFromHere_raw_humanized_azimuth_pred.tsv
    "cell_types = pd.read_csv('WhatCaWeDoFromHere_raw_humanized_azimuth_pred.tsv', sep=\"\\t\")\n",

✅ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/Micke_Experiment3_from_raw_h5ad_old.ipynb:246 → /home/med-sal/sens05_home/NAS/Sigvardsson/20250219
    "paths = os.popen('find -L ./ -name filtered_feature_bc_matrix -type d').read().split(\"\\n\")\n",

✅ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/Micke_Experiment3_from_raw_h5ad_old.ipynb:1093 → /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/Experiment3_Spleen_only.h5ad
    "adata.write('Experiment3_Spleen_only.h5ad')"

✅ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/2025_merged_Strome_Create_humaized_mtx_data.ipynb:37 → /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/2025_merged_Stroma_samples_humanized.h5ad
    "adata = ad.read('2025_merged_Stroma_samples_humanized.h5ad')\n",

✅ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/Micke_Experiment1.ipynb:221 → /home/med-sal/sens05_home/NAS/Sigvardsson/20250219
    "paths = os.popen('find -L ./ -name filtered_feature_bc_matrix -type d').read().split(\"\\n\")\n",

✅ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/summary_humanized/ConvertTheAnndata_ToBecome_Azimuth_compatible_SingSingCell_1.2.ipynb:71 → /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/WhatCaWeDoFromHere_raw_humanized/matrix.mtx
    "mtx = readMM('../WhatCaWeDoFromHere_raw_humanized/matrix.mtx')\n",

✅ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/summary_humanized/ConvertTheAnndata_ToBecome_Azimuth_compatible_SingSingCell_1.2.ipynb:83 → /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/WhatCaWeDoFromHere_raw_humanized/barcodes.tsv
    "barcodes <- readLines('../WhatCaWeDoFromHere_raw_humanized/barcodes.tsv')"

✅ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/Micke_Experiment3.ipynb:246 → /home/med-sal/sens05_home/NAS/Sigvardsson/20250219
    "paths = os.popen('find -L ./ -name filtered_feature_bc_matrix -type d').read().split(\"\\n\")\n",

✅ /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/Micke_Experiment3.ipynb:1093 → /home/med-sal/sens05_home/NAS/Sigvardsson/20250219/Experiment3_Spleen_only.h5ad
    "adata.write('Experiment3_Spleen_only.h5ad')"


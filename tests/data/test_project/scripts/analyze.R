counts <- Read10X("../counts/matrix.mtx")
meta   <- read.csv("../counts/meta.csv")

missing <- read.csv("../counts/this_file_does_not_exist.csv")

print("Done!")

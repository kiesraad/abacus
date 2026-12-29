#!/bin/bash

# Dependencies:
# - typst: https://typst.app/
# - diff-pdf: https://vslavik.github.io/diff-pdf/

models=(
  "model-n-10-1"
  "model-n-10-1-inlegvel"
  "model-n-10-2"
  "model-n-29-1"
  "model-n-29-1-bijlage-1"
  "model-n-29-2"
  "model-n-29-2-bijlage-1"
  "model-n-29-2-bijlage-2"
  "model-na-14-1-versie-1"
  "model-na-14-1-versie-2"
  "model-na-14-2"
  "model-na-14-2-bijlage-1"
  "model-na-31-1"
  "model-na-31-1-inlegvel"
  "model-na-31-2"
  "model-na-31-2-bijlage-1"
  "model-na-31-2-inlegvel"
  "model-o-7"
  "model-p-2a"
  "model-p-22-2"
  "model-p-22-2-bijlage-1"
)

# instruct the user to switch to the main branch before generating the "old" PDFs
echo "Please make sure you are on the main branch to generate the 'old' PDFs."
read -p "Press Enter to continue..."

for m in "${models[@]}"; do
  typst compile --font-path fonts "${m}.typ" "${m}-old.pdf"
done

# instruct the user to switch to the feature branch before generating the "new" PDFs
echo "Please make sure you are on the feature branch to generate the 'new' PDFs."
read -p "Press Enter to continue..."

for m in "${models[@]}"; do
  typst compile --font-path fonts "${m}.typ" "${m}-new.pdf"
done

for m in "${models[@]}"; do
  diff-pdf --view "${m}-old.pdf" "${m}-new.pdf"
done

#!/bin/sh
set -e
cd "$(dirname "$0")"
OUT="${OUT:-numchess.nwa}"
TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target}"
(cd app && cargo build --profile nwa)
arm-none-eabi-ld -r --gc-sections -e main "$TARGET_DIR/thumbv7em-none-eabihf/nwa/numchess" -o "$OUT"
arm-none-eabi-objcopy -R .llvmbc -R .comment "$OUT"
arm-none-eabi-size -A "$OUT" | awk 'NR>2 { n=$1; s=$2+0; if (n ~ /^\.text/) t+=s; else if (n ~ /^\.rodata/) r+=s; else if (n ~ /^\.data/) d+=s; else if (n ~ /^\.bss/) b+=s }
  END { printf "flash: texte %d + constantes %d + donnees %d octets, RAM: %d octets (donnees + bss)\n", t, r, d, d + b }'
ls -l "$OUT"

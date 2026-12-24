#!/usr/bin/env bash
# Escribe en la salida la lista de licencias de los crates que enlaza la app en Windows, la que muestra la Ayuda:
#   bash scripts/licencias.sh > crates/app/src/licencias.txt
# El CI la compara con el archivo.
set -euo pipefail
cargo tree --locked -p app --target x86_64-pc-windows-msvc -e normal --prefix none --format '{p}|{l}' |
  sed -E 's/ \(\*\)$//; s/ \([^|]*\)\|/|/' |
  grep -vE '^(app|nucleo|informe-pdf|verificacion|verificado) v' |
  LC_ALL=C sort -u

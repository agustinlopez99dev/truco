#!/bin/sh
# Baja la estrategia desde la versión publicada a datos/tabla (unos 600 MB; ocupa 1,4 GB).
# Uso: crates/web/bajar-datos.sh [dirección-de-la-web]
set -eu
cd "$(dirname "$0")/../.."
web=${1:-https://agustinlopez99dev.github.io/truco}
mkdir -p datos/tabla
curl -fsS "$web/datos/equity.bin" -o datos/tabla/equity.bin
for mano in $(seq 0 29); do
  for pie in $(seq 0 29); do
    archivo="datos/tabla/$mano-$pie.bin"
    [ -f "$archivo" ] && continue
    curl -fsS "$web/datos/$mano-$pie.bin.gz" | gunzip > "$archivo.parte"
    mv "$archivo.parte" "$archivo"
  done
  echo "tanteadores con $mano en la mano: listos"
done

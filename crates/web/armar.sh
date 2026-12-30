#!/bin/sh
# Arma la versión web en dist/ (para GitHub Pages).
# Uso: crates/web/armar.sh [carpeta-de-la-estrategia]
# Necesita: rustup target add wasm32-unknown-unknown
set -eu
cd "$(dirname "$0")/../.."
datos=${1:-datos/tabla}
[ -f "$datos/equity.bin" ] || { echo "No están los datos en $datos" >&2; exit 1; }

RUSTFLAGS='--cfg getrandom_backend="custom" -C target-feature=+simd128' \
  cargo build --release -p web --target wasm32-unknown-unknown

mkdir -p dist/datos
cp "${CARGO_TARGET_DIR:-target}/wasm32-unknown-unknown/release/truco_web.wasm" dist/truco.wasm
cp crates/web/pagina/web.js crates/web/pagina/worker.js dist/
cp crates/juego/src/sonido.js crates/juego/cartas/baraja.png dist/
cp crates/juego/cartas/LICENCIA.md dist/LICENCIA-cartas.md
cp terceros/truco-solver/LICENSE dist/LICENCIA-truco-solver.txt

# Las mismas páginas que el juego local, más web.js antes de su programa.
for pagina in pagina:index historial:historial; do
  awk '!puesto && /^<script/ { print "<script src=\"web.js\"></script>"; puesto = 1 } { print }' \
    "crates/juego/src/${pagina%:*}.html" > "dist/${pagina#*:}.html"
  grep -q 'src="web.js"' "dist/${pagina#*:}.html"
done

# La estrategia, comprimida: cada tanteador se baja solo cuando hace falta.
cp "$datos/equity.bin" dist/datos/
for f in "$datos"/*-*.bin; do
  salida="dist/datos/$(basename "$f").gz"
  [ -f "$salida" ] || gzip -9 -n -c "$f" > "$salida"
done
touch dist/.nojekyll
du -sh dist

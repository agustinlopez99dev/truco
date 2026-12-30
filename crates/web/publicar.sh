#!/bin/sh
# Arma la versión web y la sube a la rama gh-pages, que es la que muestra GitHub Pages.
# Uso: crates/web/publicar.sh [carpeta-de-la-estrategia]
set -eu
cd "$(dirname "$0")/../.."
destino=$(git remote get-url origin)
autor=$(git config user.name)
correo=$(git config user.email)
crates/web/armar.sh "$@"

# dist/ lleva su propio historial: así solo se vuelve a subir lo que cambió.
[ -d dist/.git ] || git -C dist init -q -b gh-pages
git -C dist config user.name "$autor"
git -C dist config user.email "$correo"
git -C dist add -A
git -C dist diff --cached --quiet || git -C dist commit -q -m "Publicar la versión web"
git -C dist -c credential.helper= -c 'credential.helper=!gh auth git-credential' push -f "$destino" gh-pages

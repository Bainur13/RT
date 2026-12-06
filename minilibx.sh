#!/bin/bash

# Télécharge et compile la minilibx-linux à côté de ce script.
# On vérifie la présence de libmlx.a (la bibliothèque dont le linker a besoin)
# et pas seulement celle du dossier : un clone ou un make raté laissait un
# dossier sans libmlx.a que le script ne réparait jamais.
#
# La minilibx est compilée avec -fPIC : Rust produit un exécutable PIE, et une
# libmlx.a compilée sans -fPIC (compilateur sans PIE par défaut, comme sur les
# machines de 42) fait échouer le linker avec
# "relocation R_X86_64_32 ... can not be used when making a PIE object".

cd "$(dirname "$0")" || exit 1
MLX=minilibx-linux

# Vrai si libmlx.a contient des adresses absolues (compilée sans -fPIC).
# Sans readelf, on ne peut pas vérifier : on considère la bibliothèque correcte.
has_absolute_relocs() {
    command -v readelf > /dev/null 2>&1 || return 1
    readelf -r "$MLX/libmlx.a" 2> /dev/null | grep -q "R_X86_64_32"
}

if [ -f "$MLX/libmlx.a" ]; then
    if ! has_absolute_relocs; then
        echo "minilibx-linux est déjà compilée."
        exit 0
    fi
    echo "libmlx.a a été compilée sans -fPIC : recompilation."
    make -C "$MLX" clean > /dev/null 2>&1
fi

# Dossier vide (clone interrompu) : on le retire pour pouvoir recloner
if [ -d "$MLX" ] && [ -z "$(ls -A "$MLX")" ]; then
    rmdir "$MLX"
fi

if [ ! -d "$MLX" ]; then
    if ! git clone https://github.com/42Paris/minilibx-linux.git "$MLX"; then
        echo "Erreur : le téléchargement de minilibx-linux a échoué." >&2
        exit 1
    fi
    echo "minilibx-linux téléchargée."
fi

if [ ! -f "$MLX/Makefile" ]; then
    echo "Erreur : $MLX existe mais ne contient pas la minilibx." >&2
    echo "Supprimez ce dossier puis relancez ce script." >&2
    exit 1
fi

if ! make -C "$MLX" CC="gcc -fPIC"; then
    echo "Erreur : la compilation de minilibx-linux a échoué (paquets libx11-dev et libxext-dev installés ?)." >&2
    exit 1
fi

if [ ! -f "$MLX/libmlx.a" ]; then
    echo "Erreur : libmlx.a est introuvable après la compilation." >&2
    exit 1
fi
if has_absolute_relocs; then
    echo "Erreur : libmlx.a contient encore des adresses absolues malgré -fPIC." >&2
    exit 1
fi
echo "minilibx-linux compilée."

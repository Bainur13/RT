#!/bin/bash

# Télécharge et compile la minilibx-linux à côté de ce script.
# On vérifie la présence de libmlx.a (la bibliothèque dont le linker a besoin)
# et pas seulement celle du dossier : un clone ou un make raté laissait un
# dossier sans libmlx.a que le script ne réparait jamais.

cd "$(dirname "$0")" || exit 1
MLX=minilibx-linux

if [ -f "$MLX/libmlx.a" ]; then
    echo "minilibx-linux est déjà compilée."
    exit 0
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

if ! make -C "$MLX"; then
    echo "Erreur : la compilation de minilibx-linux a échoué (paquets libx11-dev et libxext-dev installés ?)." >&2
    exit 1
fi

if [ ! -f "$MLX/libmlx.a" ]; then
    echo "Erreur : libmlx.a est introuvable après la compilation." >&2
    exit 1
fi
echo "minilibx-linux compilée."

#!/bin/bash

# Télécharge la minilibx-linux dans le dossier courant
if [ -d "minilibx-linux" ]; then
    echo "Le dossier minilibx-linux existe déjà."
else
    git clone https://github.com/42Paris/minilibx-linux.git
    echo "minilibx-linux téléchargé."
    cd ./minilibx-linux/
    make
fi

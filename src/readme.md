# HyperWall

Plugin [rustyfiles](https://github.com/gelenmedya/rustyfiles) pour changer le fond d'écran et les icônes des raccourcis.
Aucun `.exe` ni `.dll` n'est modifié. Rien n'est envoyé sur le réseau.

## Compiler et publier (GitHub Actions)

- Un push sur `main` compile et dépose les fichiers dans l'onglet **Actions** (artefact `hyperwall`).
- Un tag `v1.0.0` crée la release : `setup.exe`, le zip du plugin et `addons-entry.json`.

## Ajouter à l'onglet plugins de rustyfiles

Ouvrir une pull request qui ajoute le contenu de `addons-entry.json` à la fin de la liste `addons.json`
de rustyfiles (règles : `docs/addons.md` de leur dépôt).

## Limites de la v1

- Les icônes changées sont celles des raccourcis (.lnk), pas celles des fichiers .exe affichés directement.
- Les raccourcis communs à tous les utilisateurs demandent les droits administrateur.
- HyperGlass n'est pas dessiné (flou Windows à la place). ARM64 non compilé.
- Images seulement, pas de vidéo.

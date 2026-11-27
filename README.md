# ExFret pour le bureau

Application de bureau ExFret pour Mac et Windows : une fenêtre native qui ouvre app.exfret.com, avec l'écran de connexion habituel. Outil open source et gratuit : Tauri (licence MIT et Apache 2.0).

- Fabrication : onglet Actions, « Publier ExFret bureau », puis « Run workflow ».
- Résultat : une version GitHub contenant le `.dmg` (Mac, Apple Silicon et Intel) et l'installateur `.exe` (Windows).
- Nouvelle version : augmenter `version` dans `src-tauri/tauri.conf.json`, puis relancer la fabrication.


<center>
   <img src="assets/icon.ico">
    <h1>Journal Intime</h1>
</center>

**Journal Intime** est une application écrite en Rust permettant de gérer vos journaux personnels de manière sécurisée. Elle utilise une interface graphique basée sur `eframe` et `egui`, et intègre des fonctionnalités de chiffrement AES-256 pour protéger vos données sensibles.

![Journal Intime](Journal_Intime.png)

## Fonctionnalités principales :
- **Chiffrement sécurisé** : Utilisation de `ring` pour le chiffrement des titres et contenus des journaux.
- **Gestion des journaux** : Créez, importez, sauvegardez et supprimez vos journaux.
- **Base de données SQLite** : Stockage des journaux avec `rusqlite`.
- **Interface utilisateur moderne** : Conçue avec `egui` pour une expérience fluide.
- **Support multi-plateforme** : Fonctionne sur Windows, Linux et macOS.

## Configuration :
- **Rust** : Utilise `cargo` pour la gestion des dépendances.
- **Windows** : Intègre un fichier `build.rs` pour définir une icône personnalisée.

## Installation :
1. Clonez le dépôt :
   ```bash
   git clone https://github.com/Trouve-Me/JournalIntime.git
   cd JournalIntime
   ```
2. Compilez et exécutez :
   ```bash
   cargo run
   ```

## Licence :
Ce projet est sous licence MIT.
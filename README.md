![Icon](assets/icon.ico)
# Journal Intime

**Journal Intime** est une application écrite en Rust permettant de gérer vos journaux personnels de manière sécurisée. Elle utilise une interface graphique basée sur `eframe` et `egui`, et intègre des fonctionnalités de chiffrement AES-256 pour protéger vos données sensibles.

## ![Journal Intime](Journal_Intime.png)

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

## Hash (Sha256)
- **src/main.rs** : 6E39694F68D9C9A74E2339DD86EE054BFC7B7AE5F277D816E326A3C96D673655
---
- **build.rs** : 8DFE7DC8FE0CA7F457B1E53C52F11386C1AA3922CA53362FD277F01CE7DF0174
---
- **Cargo.toml** : 53F1F3C24A3C14A99837760B809CBF0010C7E45C3FF716BFE9C2A2DB01349896



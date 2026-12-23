# AuditOS-Desktop — M1 Application Shell (0.2.0-dev)
Dépôt privé AuditOS, logiciel d'audit offline-first. M0 validé pour poursuite par le porteur du projet (voir docs/M0_Decision_2026-12-23.md). M1 livré en source ; recette Windows et approbation avant M2 restent requises.
## Structure
- apps/desktop : React/TypeScript/Tailwind et Tauri 2 ; lancement, configuration cabinet, shell, thèmes, packs et réglages.
- crates/foundation : règles métier initiales, droits Standard/Enterprise, configuration locale chiffrée.
- crates/poc-core et poc/ : POC M0 Rust/Python, SQLCipher, Polars, ReportLab, simulation sync.
- docs/ : références inchangées, rapports de validation, décision M0.
## Développer
Node 24, Rust stable :
```sh
cargo test --locked --manifest-path crates/foundation/Cargo.toml
cargo test --locked --manifest-path crates/poc-core/Cargo.toml
cd apps/desktop
npm ci
npm test
npm run build
npm run dev
```
Aperçu web : données de configuration en mémoire seulement. Sur Windows avec les prérequis Tauri :
```sh
npm run tauri -- dev
npm run tauri -- build --bundles nsis
```
Le workflow manuel M1 Windows installer produit un artefact NSIS ; pas de compilation automatique sur chaque commit. Voir docs/M1_Validation_Report.md. Pour les POC Python, suivre docs/M0_Validation_Report.md et les dépendances requirements-poc.txt.
## Sécurité
Données fictives exclusivement. Le stockage M1 n'est pas une base SQLCipher métier ; l'intégration complète, la recette Windows, la gestion récupération des clés et l'authentification Cloud ne sont pas prouvées. Ne pas utiliser pour des missions réelles.

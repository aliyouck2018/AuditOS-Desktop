# AuditOS-Desktop — M2 en développement (0.3.0-dev)
Dépôt privé AuditOS, logiciel d'audit offline-first. M0 validé pour poursuite par le porteur du projet (voir docs/M0_Decision_2026-12-23.md). M1 (installateur Windows 0.2.0) validé par le porteur du projet ; voir docs/M1_User_Acceptance_2026-12-23.md. M2 lot 1 en développement, moteur métier isolé et wireframes à valider (docs/M2_Lot1_Report.md). La prochaine compilation Windows de livraison est M4.
## Structure
- apps/desktop : React/TypeScript/Tailwind et Tauri 2 ; lancement, configuration cabinet, shell, thèmes, packs et réglages.
- crates/business : moteur métier M2 avec SQLCipher réel, migration, clients, missions, acceptation, planning, événements ; pas encore raccordé à Tauri.
- crates/foundation : règles métier initiales, droits Standard/Enterprise, configuration locale chiffrée.
- crates/poc-core et poc/ : POC M0 Rust/Python, SQLCipher, Polars, ReportLab, simulation sync.
- docs/ : références inchangées, rapports de validation, décision M0.
## Développer
Node 24, Rust stable :
```sh
cargo test --locked --manifest-path crates/foundation/Cargo.toml
cargo test --locked --manifest-path crates/business/Cargo.toml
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
Données fictives exclusivement. Le stockage de configuration M1 est distinct du moteur SQLCipher M2. Le raccordement natif et la recette métier Windows M2, la récupération des clés et l'authentification Cloud restent à valider. Ne pas utiliser pour des missions réelles.

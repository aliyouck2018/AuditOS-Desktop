# AuditOS-Desktop — M2 en développement (0.3.0-dev)
Dépôt privé AuditOS, logiciel d'audit offline-first. M0 validé pour poursuite par le porteur du projet (voir docs/M0_Decision_2026-12-23.md). M1 (installateur Windows 0.2.0) validé par le porteur du projet ; voir docs/M1_User_Acceptance_2026-12-23.md. M2 intégré, audité par Dot ; correctif de perte de base testé et passage M3 autorisé (docs/M2_Audit_Fix_and_Gate_2026-12-23.md). M3 lot 1 : moteur CSV autonome de test (docs/M3_Lot1_Import_Engine.md), pas encore intégré au desktop. La prochaine compilation Windows de livraison est M4.
## Structure
- apps/desktop : React/TypeScript/Tailwind et Tauri 2 ; lancement, configuration cabinet, shell, thèmes, packs, clients, dossier permanent, équipe, missions, acceptation et planning.
- crates/business : moteur métier M2 avec SQLCipher réel, migration, clients, documents versionnés, missions, acceptation, planning et événements ; adaptateur natif LocalService raccordé dans le code, à vérifier sur Windows.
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
Aperçu web seul : configuration en mémoire, moteur métier indisponible. Pour reproduire l'intégration Chromium avec le véritable moteur Rust (sans Tauri) :

```sh
# À la racine, dans un environnement de test isolé
cargo build --locked --example integration_driver --manifest-path crates/business/Cargo.toml
# Installer Playwright dans un répertoire de test, hors de l'application
npm install --prefix /tmp/auditos-test-tools --no-save playwright
/tmp/auditos-test-tools/node_modules/.bin/playwright install chromium
# Dans un terminal séparé : cd apps/desktop && npm run preview -- --port 4173
NODE_PATH=/tmp/auditos-test-tools/node_modules AUDITOS_DRIVER="$PWD/crates/business/target/debug/examples/integration_driver" node apps/desktop/tests/m2-integration.cjs
```
Optionnel : CHROMIUM_PATH pour un exécutable Chromium déjà installé ; AUDITOS_PREVIEW_URL pour un autre port. Ce test n'est pas un test Tauri natif.

 Sur Windows avec les prérequis Tauri :
```sh
npm run tauri -- dev
npm run tauri -- build --bundles nsis
```
Le workflow manuel M1 Windows installer produit un artefact NSIS ; pas de compilation automatique sur chaque commit. Voir docs/M1_Validation_Report.md. Pour les POC Python, suivre docs/M0_Validation_Report.md et les dépendances requirements-poc.txt.
## Sécurité
Données fictives exclusivement. Le stockage de configuration M1 est distinct du moteur SQLCipher M2. La compilation de l'adaptateur natif et la recette métier Windows, la récupération des clés et l'authentification Cloud restent à valider. Ne pas utiliser pour des missions réelles.

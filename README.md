# AuditOS-Desktop — M4 candidat à la recette (v0.5.0)
Dépôt privé AuditOS, logiciel d'audit offline-first. M0 validé pour poursuite par le porteur du projet (voir docs/M0_Decision_2026-12-23.md). M1 (installateur Windows 0.2.0) validé par le porteur du projet ; voir docs/M1_User_Acceptance_2026-12-23.md. M2 intégré, audité par Dot ; correctif de perte de base testé et passage M3 autorisé (docs/M2_Audit_Fix_and_Gate_2026-12-23.md). M3 lots 2–4 : assistant d’import CSV/XLSX, stockage SQLCipher v3, profils et exploration paginée (docs/M3_Lots2_3_4_Validation_Report.md). M3.5–M3.7 : rapprochements GL/balance et bancaire, analytics, migration v4, recette Linux et benchmark indépendant (docs/M3_Lots5_6_7_Validation_Report.md). M3.8 : stabilisation suivant l’audit Dot, flux CSV chiffré, annulation, profils portables et rapprochement avant commit (docs/M3_8_Validation_Report.md). M3.9 : trois correctifs ciblés issus du contre-audit Dot (agrégation diversifiée sur disque chiffré, provenance CSV physique, nettoyage du staging à la navigation ; docs/M3_9_Validation_Report.md). Gate M3 soumis à courte revalidation indépendante ; limites et critères résiduels documentés. La prochaine compilation Windows de livraison est M4.
## Structure
- apps/desktop : React/TypeScript/Tailwind et Tauri 2 ; lancement, configuration cabinet, shell, thèmes, packs, clients, dossier permanent, équipe, missions, acceptation, planning et import du Grand Livre.
- crates/business : moteur métier M2/M3 avec SQLCipher réel, migration, clients, documents versionnés, missions, acceptation, planning et événements ; adaptateur natif LocalService raccordé dans le code, à vérifier sur Windows.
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

Pour tester les imports en complément du parcours M2, préfixer la commande Chromium par `AUDITOS_TEST_M3=1`. M3 est une préversion de développement limitée aux fixtures fictives ; le rapprochement GL/balance peut être effectué avant l’enregistrement, ou reporté avec justification. Le CSV GL est traité par flux ; le XLSX et les références restent bornés. Voir le rapport M3.8 pour la recette, les limites et la reproduction.


## M4 — Risques et planification (candidat audit indépendant)
La version de développement 0.5.0 raccorde les écrans connaissance de l’entité, matérialité, risques/assertions, contrôles/questionnaires, programme d’audit et comparaison des mouvements N/N-1 au moteur natif SQLCipher. Le catalogue SYSCOHADA STD 1.0.0-rc.1 reste candidat et doit être revu par un méthodologue. Les calculs et relations proviennent de Rust ; l’interface web seule n’enregistre aucune donnée métier.

Recette reproductible : compiler le pilote de test avec `cargo build --locked --manifest-path crates/business/Cargo.toml --example integration_driver`, lancer Vite après build, puis `CHROMIUM_PATH=/chemin/chromium node .recette-m4/native.cjs` à la racine. `node .recette-m4/benchmark.cjs 100000` teste deux GL fictifs et les agrégats exacts du comparatif. Le pilote JSON est uniquement une infrastructure de test : ne pas le distribuer.

Le workflow Windows M4 est manuel et ne doit être déclenché qu’après contre-audit et accord du PO. Voir `docs/M4_Final_Validation_Report_2026-12-24.md`. Pas de données réelles avant recette native, sauvegarde vérifiée et validation professionnelle.

### Correctif M4.4 et extension M2.1
- Comparatif N/N-1 : exercices annuels non chevauchants, progression exacte ; enregistrements de planification verrouillés pendant la sauvegarde et version méthodologique épinglée cohérente.
- Mission → Acceptation et maintien : dix modèles originaux candidats, filtrés par décision/type ; aperçu, génération locale PDF + DOCX, historique immuable chiffré et empreintes. Les versions restent des projets non signés à revoir. Schéma métier v9, sauvegarder un profil/base correspondant avant migration.
- Voir [rapport de recette et ADR M4.4 / M2.1](docs/M4_4_M2_1_Validation_Report.md). Attente du contre-audit avant toute compilation Windows.

# AuditOS Desktop — Rapport de finalisation M4 (v0.5.0)
**24 décembre 2026 — Candidat au contre-audit indépendant, non distribué.**

## 1. Décision du propriétaire et périmètre
Alex Liyouck a approuvé les wireframes M4.1 puis M4.2–M4.3 (« OK. Finalises M4. Ensuite je demande un audit a Dot. »). Le travail raccorde F05, F06, F07, F08, F11, F12, G01, G02 au socle livré dans 7e9cb81fef83597d3c971fbadf376020ef9d563c. Validation UX ≠ validation professionnelle. Ce rapport complète M4_2_3_Validation_Report_2026-12-24.md sans modifier les références historiques.

## 2. Résultat
| Lot | État observable |
|---|---|
| M4.0 | Pack STD 1.0.0-rc.1 embarqué, consultable, 17 cycles, 12 assertions, 255 risques, 306 contrôles, 561 questions, 510 procédures ; empreinte et statut candidat. Le moteur épingle une version après reconnaissance explicite et justification. |
| M4.1 | Connaissance, seuils exacts, justification, preuves versionnées, historique ; signalement de matérialité périmée. |
| M4.2 | Périmètre et catalogue ; fiche libre ou modèle ; liens aux assertions, comptes et GL, évaluation du risque, contrôle et questionnaire ; pièces, révisions et états à réexaminer. |
| M4.3 | Programme, affectations et relations plusieurs-à-plusieurs, GL / traitement M3 et références d'intégrité ; indicateurs de couverture, historique ; comparatif N/N-1 persistant, paginé et justification avec seuil de revue facultatif. |

Les écrans React / TypeScript utilisent uniquement les commandes Rust existantes. Pas de moteur fictif ni de stockage métier dans localStorage. Le Design System clair/sombre, sidebar réversible et panneaux uniformes sont conservés. Navigation M4 protège les saisies non enregistrées et bloque les changements d'écran pendant un traitement ; les changements de questionnaire/modèle demandent confirmation si nécessaire. La comparaison utilise le mécanisme job Tauri déjà disponible (annulation coopérative côté moteur). Le pilote de recette ne simule pas la couche d'annulation Tauri.
Métadonnées package, Tauri et Cargo Desktop alignées sur 0.5.0. Le workflow m4-windows.yml est uniquement workflow_dispatch, prêt pour la validation ultérieure, sans exécution.

## 3. Vérifications réellement exécutées
| Suite | Résultat |
|---|---|
| Rust Business (binaire Linux issu de la compilation précédente, sources Rust métier inchangées) | 48 réussis, 0 échec, 3 benchmarks ignorés |
| Rust Foundation (binaire Linux de la compilation précédente) | 7 réussis |
| Frontend | 3 réussis |
| Catalogue Python | 6 réussis |
| TypeScript/Vite | Build OK ; avertissements Lucide directives module non bloquants |
| Chromium 1366×768 → pilote IPC JSON → Rust → SQLCipher | PASS : connaissance, matérialité exacte, pin, périmètre, risque lié à GL/compte, contrôle et question avec pièce, risque réévalué, programme lié à data_run M3, comparaison exacte (montants > 2^53, présence distincte), thème sombre/menu, réexamen et persistance après redémarrage, zéro erreur JS |

Total 64 tests unitaires/catalogue plus recette intégrée. La nouvelle UI a été recompilée ; Rust n'a pas été recompilé dans ce tour (outil cargo absent) mais les binaires de test existants ont réellement été réexécutés et le moteur métier n'a pas changé depuis 7e9cb81. Les changements finaux de ce tour portent sur UI, documentation, version et workflow manuel.

Commandes exécutées à la racine:
- `crates/business/target/debug/deps/auditos_business-394d586aa646a8c7 --test-threads=4`
- `crates/foundation/target/debug/deps/auditos_foundation-e813ae0e31d20955`
- `python methodology/standard-v1/test_catalogue.py`
- `cd apps/desktop && npm run build && npm test`
- `CHROMIUM_PATH=/chemin/chrome-headless-shell AUDITOS_URL=http://127.0.0.1:4175/ node .recette-m4/native.cjs` après lancement de Vite preview au port 4175.
- `node .recette-m4/benchmark.cjs 100000` et `node .recette-m4/benchmark.cjs 1000000`.

Pour Dot, reconstruire les binaires au lieu de supposer leur identité : `OPENSSL_NO_VENDOR=1 cargo test --locked --manifest-path crates/business/Cargo.toml`, idem foundation, puis `OPENSSL_NO_VENDOR=1 cargo build --locked --manifest-path crates/business/Cargo.toml --example integration_driver` (SQLCipher OpenSSL système Linux). Driver isolé fictif ; ne pas distribuer.

## 4. Performances (Linux/debug, pilote natif, pas Windows)
| Écritures par exercice | Import N (s) | Import N-1 (s) | Comparaison (s) | RSS max moteur (Mio) | Comptes | Agrégats |
|---:|---:|---:|---:|---:|---:|---|
| 100 000 | 7,78 | 9,21 | 1,71 | 17,12 | 5 001 | PASS |
| 1 000 000 | 108,63 | 103,88 | 12,37 | 17,90 | 5 001 | PASS |
Les jeux sont intégralement synthétiques : lignes et références distinctes, 5 000 comptes débit diversifiés + compte de contrepartie, aucun accès à des données réelles. L'import comprend transfert staged, validation et enregistrement ; la durée du comparatif est distincte. Le script vérifie chaque delta exact sur les 5 001 comptes et le net agrégé total, puis pagine tous les résultats. Le pic RSS est échantillonné pendant le comparatif du processus Rust (pas mémoire totale import/Chromium, ni benchmark de production). Limite de 100 000 comptes distincts et 30 comparatifs/mission inchangée.

## 5. Points de contre-audit et limites
- Vérifier les accès cabinet/mission, édition, mutations de dossiers non actifs, pin et empreintes, absence de déduction automatique de conclusion d'audit, conflits de révision, preuves, couverture après changement de contrôle/question/risque/matérialité. La politique de réexamen des contrôles est volontairement conservatrice (tous les risques).
- Tester cas de comparaison M3 : même source, devises, périodes, comptes absents, soldes/mouvements, données diversifiées, zéro au dénominateur, intégrité et annulation transactionnelle. Les résultats sont des **mouvements** et non des soldes de clôture. Pas de remapping inter-exercices ni de notes structurées versionnées par compte dans M4 : le commentaire/ seuil choisi sont consignés dans la justification du run, sans marquage automatique des anomalies.
- Référentiel candidat non validé par un CAC ; pas d’ISA ou taux imposé. Pas d’éditeur de pack déjà épinglé, ni de question libre sur un contrôle personnalisé. L'explorateur du référentiel est intégré aux pages de la mission (pas un module administrateur autonome de publication méthodologique).
- Les affectations sont gérées par administrateur local ; ce n’est pas un visa indépendant ni une authentification multicomptes. Le programme planifie, n’exécute pas les procédures. Pas de banking/insurance avant Enterprise.
- Version 8 de la base métier inchangée depuis M4.2/3. Sauvegarder profil, base et clés associées avant installation 0.5.0 ; pas de migration descendante en place.
- Pas de recompilation Rust dans ce dernier environnement, pas de tests natifs Tauri/WebView2 ni d'installateur Windows, pas de validation professionnelle. Workflow Windows manuel créé, non lancé. Refaire une compilation propre de la version M4 en audit indépendant et tester ensuite le véritable installateur. Ne pas présenter cette version comme M7/Standard prêt à la diffusion.

## 6. Gate
Candidat M4 livré à Dot ; attendre son GO et la validation PO avant compilation Windows v0.5.0 et avant M5. Aucun GitHub Actions lancé dans ce travail, aucun coût/API payante. Aucune donnée réelle.

# AuditOS — M4.1 raccordement, M4.2 / M4.3 moteur et wireframes
**24 décembre 2026 — Révision de développement, pas une release Windows.**

## Décision PO et portée
Le PO a validé le wireframe M4.1 (« Je valide le wireframe. Continues avec M4.2 et M4.3 »). Cette validation concerne l’UX F05/F06, pas les seuils, le catalogue ou la conformité méthodologique. M4.2 couvre F07/F08, M4.3 F11/F12. Les wireframes F07/F08/F11/F12 sont à valider avant le raccordement React, conformément à AGENTS.md. Aucun changement aux documents de référence. Pas de M4.4/M5 ni de recette Windows avant le gate M4.

## Livré
- M4.1 : routes natives Connaissance et Matérialité, saisies versionnées, preuves du dossier permanent, historiques, calcul exact via Rust, confirmation et signalement des seuils périmés. Pas de taux par défaut ni de visa indépendant. Montants affichés en unités mineures.
- Migration SQLCipher 7 → 8 : cinq tables immuables ; conservation des originaux et seuils. Aucune rétrogradation en place ; sauvegarder le profil et la base associée avant toute recette native.
- M4.2 : catalogue embarqué reproductible à partir du générateur M4.0 (17 cycles, 12 assertions, 255 risques, 306 contrôles, 561 questions, 510 procédures), pin à STD 1.0.0-rc.1 par mission, SHA-256 du JSON 7062feeee94cbd63fb2d1ecd031a1a7979712870c3117aa59685ffee0753e675, accusé explicite du caractère candidat. Référentiel original non revu. Aucun Banking/Insurance.
- Périmètre, risques états financiers/assertions, risques propres à la mission, probabilités/impacts/résiduels et choix significatif motivés par l’auditeur ; rattachement facultatif aux comptes exacts d’un GL, preuves et versions. Contrôles et réponses versionnés, conception distincte de l’efficacité ; justification et pièce nécessaires dans les situations prévues au contrat.
- M4.3 : programme lié aux risques (plusieurs-à-plusieurs), assignee actif et habilité à la mission, référence facultative à une exécution M3 (jeu/règle/population/résultat), couverture et réexamen calculés, aucun travail marqué exécuté automatiquement. Comparaison N/N-1 de GL importés, même client, devise, échelle et période annuelle comparable, sources distinctes. Net = débit − crédit, variation = net N − net N-1, taux relatif calculé sur la valeur absolue du net N-1, non calculé si nullité ou absence. Valeurs exactes i128 sérialisées en chaîne. Compte absent distinct de zéro : aucune variation chiffrée si une des périodes manque. Résultat transactionnel paginé et conservé avec ses sources.
- Décision d'implémentation conservative : tout changement de contrôle ou de questionnaire rend à réexaminer les risques évalués, y compris lorsqu’un lien de contrôle a été retiré ; une révision risque ou seuil rend les procédures dépendantes périmées.
- Le prototype HTML autonome contient les quatre écrans, thèmes clair/sombre et sidebar repliable, encadrés uniformes. Les données du prototype sont fictives et les actions simulées ; ce n’est pas un écran React de production.

## Recette exécutée
| Suite | Résultat |
|---|---|
| Rust Business (Linux, SQLCipher avec OpenSSL système) | 48 réussis, 0 échec, 3 benchmarks ignorés |
| Rust Foundation | 7 réussis |
| Frontend domaine | 3 réussis |
| Catalogue Python | 6 réussis |
| TypeScript/Vite | Build OK, avertissements de directives module Lucide non bloquants |
| Chromium 1366×768 → pilote IPC JSON de test → Rust → SQLCipher | OK, connaissance et matérialité, seuil 2 000 000, réexamen après version nouvelle, persistance après redémarrage, aucune erreur JS |
| Chromium 1366×768, HTML autonome | OK, ajout risque, programme, questionnaire/invalidation, comparaison, thèmes, sidebar, aucune erreur JS |

Commandes : `OPENSSL_NO_VENDOR=1 cargo test --locked --manifest-path crates/business/Cargo.toml`, idem foundation ; `python methodology/standard-v1/test_catalogue.py` ; `cd apps/desktop && npm test && npm run build`. Pour la recette Chromium : `CHROMIUM_PATH=/chemin/chromium node .recette-m42/wireframes.cjs`; compiler le pilote isolé `cargo build --locked --manifest-path crates/business/Cargo.toml --example integration_driver`, lancer `npm run preview -- --port 4174` dans apps/desktop, puis `CHROMIUM_PATH=/chemin/chromium node .recette-m42/native.cjs` à la racine. Le pilote ne doit jamais être distribué.
Tests ajoutés : pin catalogue candidat, refus version concurrente/dupliquée, invalidation et couverture du programme, histoire immuable et accès inconnu ; exactitude >2^53, compte absent, accès inter-mission, pagination comparatif ; migration v7→8 préservant GL et matérialité.

## Limites et gate
- M4.2/M4.3 : moteur et contrat IPC/TS réalisés, maquettes à approuver ; UI React non raccordée. Les scénarios de liaison M3→risque/procédure et les populations analytiques diversifiées à grande échelle restent à renforcer en intégration. Pas de test Tauri/WebView2 natif. Le parcours M4.1 exécuté via pilote JSON n’est pas un test IPC Tauri.
- Comparatif : mouvements des GL et non soldes d’ouverture ou de clôture, comptes exacts sans mapping inter-exercices, périodes annuelles identiques décalées d’un an ; aucun agrégat sectoriel, résultat non assimilable à une balance rapprochée. Limite développement : 100 000 comptes distincts, 30 comparatifs/mission, 200 missions candidates au plus ; pas de benchmark comparatif massif, job UI à raccorder.
- Référentiel candidat figé, pas de mécanisme de migration de pack déjà épinglé ; validation experte requise avant diffusion. Questionnaire sur modèle de contrôle, pas encore auteur de questions libres. Brouillons de formulaire non conservés entre changements de route ; traitement du dirty-state à compléter pendant le raccordement M4.2/3. Limites métier 2 000 fiches actives/20 000 révisions par mission et 16 Mio d’état courant ; pagination métier et limites à éprouver avec cas complets.
- Matérialité : saisie manuelle justifiée, aucune sélection automatique depuis les comptes ; pas de seuil sectoriel, revue professionnelle, comparaison avec documents financiers à prévoir.
- Aucun lancement Github Actions, aucune compilation Windows ni dépense. M4 reste ouvert. Après validation UX : raccorder F07/F08/F11/F12, intégrer les liens M3, renforcer les tests d'intégration et de charge, faire la recette d'ensemble puis seulement compiler v0.5.0.

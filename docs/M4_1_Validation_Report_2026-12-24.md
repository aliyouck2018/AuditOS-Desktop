# AuditOS — M4.1 | Connaissance de l’entité et matérialité
24 décembre 2026. Lot technique F05 / F06 (PG-009 et PG-010), avant raccordement des écrans. M3 validé ; M4.0 autorisé pour poursuite. Le corpus M4.0 demeure candidat à la revue professionnelle ; aucune publication 1.0 approuvée implicite.

## Livrables
- Migration SQLCipher v6→v7 atomique : entity_assessment et materiality_version, deux historiques append-only avec FK cabinet, mission, acteur affecté et version de connaissance, triggers contre UPDATE/DELETE. Aucun changement aux données M3. Les nouvelles bases reçoivent directement v7. L'ancienne application v6 refusera v7 : sauvegarder profil et base ensemble avant migration réelle ; retour possible uniquement depuis une sauvegarde d'avant migration, jamais par rétrogradation manuelle.
- Repository Rust planning.rs et Request IPC : planning_detail, save_assessment, save_materiality. Version attendue obligatoire, checks de mission acceptée et pack Standard, droits côté moteur, journal transactionnel. Documentation de la connaissance : activité, gouvernance, processus, SI, cadre juridique, changements, motif et références précises de pièces du dossier permanent du client. Brouillon incomplet permis ; état documenté exige les six champs et au moins une pièce. Les pièces sont référencées par ID/version/empreinte et non copiées.
- Les seuils dépendent de la dernière connaissance documentée ; nouvelle version de connaissance rend les seuils précédents à réexaminer. Historique conservé. 100 versions par catégorie et mission, 30 pièces distinctes par version, textes 4000 caractères. Le terme « documenté » n'est pas un visa indépendant.
- Contrat TypeScript typé, messages d'erreur. Aucun nouvel écran de production relié au moteur jusqu'à validation des wireframes, conformément à AGENTS.md.
- Prototype HTML autonome des deux écrans, données fictives, navigation, thème clair/sombre/système, sidebar repliable, éléments probants, simulation de versions et calcul. Aucun stockage métier ni backend dans le prototype. Autres menus volontairement non actifs.

## Règle candidate de calcul exact
Aucun taux par défaut dans le moteur. Base positive en unité mineure de la devise de mission, chaîne d'entier <= i64::MAX. Nature de base choisie parmi chiffre d'affaires, total bilan, résultat avant impôt, capitaux propres, charges, autre. Le signe initial, la pertinence et retraitements sont documentés dans le motif ; les justificatifs sont des pièces du dossier permanent. Les résultats sont des chaînes décimales, pas des nombres JS.

Taux en % sous forme de chaîne avec jusqu'à 4 décimales, 0 à 100 ; global et performance strictement positifs. Performance et négligeable en proportion du global ; négligeable <= performance. Multiplication i128, règle versionnée materiality-minor-half-up-v1, demi-unité arrondie vers le haut à chaque étape. Aucun seuil global ou performance arrondi à zéro accepté. Les taux et la règle doivent être validés par un méthodologue ; les fixtures ne prescrivent aucun taux réglementaire.

Golden fictif : 250 000 000 XAF, global 0,8 %, performance 65 % du global, négligeable 4 % du global => 2 000 000 / 1 300 000 / 80 000 XAF. Tests également sur 2^53+1, i64::MAX, taux mal formés, seuil arrondi nul. La matérialité reste une décision humaine documentée et non une opinion ou un visa professionnel.

## Recette locale
- Rust 1.95.0 Linux, OPENSSL_NO_VENDOR=1 cargo test --locked --manifest-path crates/business/Cargo.toml : 45 tests passés, 0 échec, 3 benchmarks ignorés. SQLCipher livré par dépendance rusqlite, utilisé avec OpenSSL système ; pas de compilation Windows ni de Tauri natif. 3 nouveaux tests M4 couvrent golden exact, limites, blocages, preuves d'un autre client, conflits de version, immutabilité, persistance et migration réelle v6→v7 avec original GL préservé. Les anciennes fixtures de migration recréent les schémas précédents.
- Frontend : npm test 3/3 ; npm run build (tsc + Vite) réussi, avertissements non bloquants de directive use client du paquet lucide-react ; dépendances locales présentes (pas de réinstallation revendiquée).
- Playwright Chromium headless 1366×768 : calcul indicatif, refus tant que connaissance non documentée, brouillon, nouvelle version documentée, sauvegarde simulée de matérialité, rejet taux >100, statut à réexaminer après nouvelle version, thème, repli/restauration sidebar ; zéro erreur JavaScript. Test reproductible docs/wireframes/test_m4_1_wireframes.cjs avec Playwright et CHROMIUM_PATH. Inspection visuelle du mode sombre.
- Pas de GitHub Actions ; pas d'installateur Windows. Tests natifs UAC/WebView2 à la recette de fin M4.

## Reste à faire avant clôture M4
1. Validation de ces wireframes puis raccordement des deux écrans au contrat de production Rust/Tauri. Validation métier du calcul et de la règle d'arrondi ; aucune approbation indépendante authentifiée ne peut être simulée par le compte local unique.
2. M4.2 : intégrer la bibliothèque versionnée, pin de version/empreinte, sélection des cycles et instances de risques, comptes/assertions M:N, évaluation inhérente et résiduelle humaine, contrôles et réponses versionnées F07/F08. Le référentiel RC ne doit jamais être injecté ou déclaré définitif sans validation.
3. M4.3 : programme de travail F12, choix et adaptation des réponses, affectation, couverture et justification, liens M3, comparaison N/N-1 F11.
4. M4.4 : recette intégrée, audit indépendant Dot, correction et validation ; compilation Windows v0.5.0 uniquement lorsque le périmètre réellement terminé est accepté. Banking/Insurance réservés à M8/M9.

**Verdict : M4.1 moteur technique prêt pour validation UI ; M4 non clos.** Aucun changement aux références historiques ni édition sectorielle. Choix du découpage M4.1–M4.4 proposé pour préserver la recette progressive.

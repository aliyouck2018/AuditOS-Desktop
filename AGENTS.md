# AGENTS.md — AuditOS
**V1 · 23 décembre 2026 · Consignes racine proposées pour le monorepo après validation**

## 1. Mission et collaboration
AuditOS est un logiciel original d'audit financier/CAC pour l'Afrique francophone, SYSCOHADA en priorité, puis Banking et Insurance. Alex Liyouck est Product Owner. L'objectif est un MVP réellement exécutable, local-first et orienté preuve, pas une collection de maquettes. Base documentaire et prototypes disponibles ; aucun backend production attesté.
- Lire les documents opératoires et références pertinentes avant changement ; relier chaque tâche au milestone et aux IDs source.
- Ne pas démarrer un lot massif, étendre périmètre, modifier références historiques ni créer dépôt/branche distante/déploiement sans mandat. Changement significatif : ADR, impacts, alternatives, validation.
- À chaque gate : code, tests, fixtures, migrations, instructions build, rapport de recette/limites et artefact vérifié si possible. Attendre validation PO avant lot suivant.
- Distinguer mock, unit, intégration, E2E, Windows réel, validation métier. Ne jamais inventer tests, benchmarks, installations, dépôt, conformité ou résultats.
- Aucun coût, API payante, hébergement, données réelles, publication, accès concurrent authentifié sans autorisation. Ne pas copier interfaces/contenus propriétaires ; catalogues et procédures originaux, sources/licences documentées.

## 2. Sources et ordre de lecture
Références immuables, dossier AuditOS Drive (copier dans docs/references si autorisé) :
1. AuditOS_Master_Reference_V1.md (§§4–5/9/10 : métier, archi, POC, ADR).
2. AuditOS_Catalogue_Fonctionnel_Etudes_de_Cas_V1.html (195 fonctions, 40 MVP).
3. AuditOS_Mapping_UI_UX_Donnees_V1.html (champs et workflows).
4. AuditOS_UI_Screen_Inventory_V1.html (78 pages, 30 MVP ; 6 modales, 8 drawers, 9 assistants, 27 composants MVP).
5. AuditOS_UX_UI_Foundation_V2.md, AuditOS_Prototype_Interactif_V2.html.
6. AuditOS_Data_Import_Mapping_V1.html, AuditOS_Onboarding_V1.html, AuditOS_Pack_Engine_UI_V1.html, AuditOS_Wireframe_Feuille_de_Travail_V1.html, AuditOS_Splash_Screen_V2.html.
Documents opératoires à placer dans docs/ :
- AuditOS_Development_Roadmap_V1.md : M0–M10/C0–C5, gates.
- AuditOS_Product_Backlog_V1.md : 40 IDs MVP, 30 routes, stories techniques/sectorielles proposées.
- AuditOS_Data_Model_V1.md : modèle logique, relations, états et contrats.
En cas de contradiction : préserver sources, identifier précisément écart, demander arbitrage. Les décisions utilisateur récentes sur thème, sidebar, encadrés, pack et onboarding priment sur anciennes maquettes ; ne pas assimiler toutes les propositions à une validation explicite.

## 3. Architecture proposée à éprouver M0
- Monorepo apps/desktop (React, TypeScript, Vite, Tailwind, Tauri 2/Rust), apps/cloud-server (Spring Boot/PostgreSQL/Flyway proposé), apps/cloud-portal (ultérieur), packages/{ui,contracts,audit-core,data-import,document-engine,pack-engine}, python/{analytics,reporting}, packs/{standard,banking,insurance}, fixtures/, tests/, docs/, AGENTS.md.
- Rust = frontière de confiance, autorisations, transactions, orchestration, stockage, audit trail, IPC. Python sidecar à la demande pour Polars/documents (ReportLab, docxtpl, XlsxWriter), sans chemins arbitraires ni clé maîtresse ; contrat versionné, jobs, progression/cancel/timeout.
- SQLite/SQLCipher local, objets et Parquet protégés, Postgres et objets serveur. Pas de copie directe DB entre postes.
- Un code source. Editions Standard/Enterprise via manifests/version/capabilities/licence ; enforcement côté moteur/API/sync, pas juste menu. Mode local/Cloud/privé distinct de l'édition.
- Séparer UI/domaine/repository/adaptateurs, types explicites, limiter any/casts, modules testables ; pas de duplication de formules Rust/Java/Python sans contrat et golden fixtures.
- Pas de choix définitif framework/installateur/service sans POC/ADR ; versions pin + lockfiles, licences dépendances à vérifier avant distribution.

## 4. UX commune
Design System V2. Desktop-first 1440×900 et 1366×768, tableaux virtualisés/paginés, clavier/focus, contraste ; vide/chargement/erreur/refus/offline/dirty/conflit/lecture seule. Interface française, affichage localisé, données canoniques neutres. Logo n°16, splash photo/overlay.
- Light : bg #F6F7FA, surface #FFFFFF, text #192436, muted #566477, border #E0E4EB, nav #202B3B, primary #4C46B5.
- Dark : bg #101821, surface #151E2A, text #E9EEF7, muted #A8B7CA, border #293747, nav #08131F, primary #125BC6.
- Clair/Sombre/Système, préférence persistée sans perte des saisies. Sidebar totalement masquable/restaurable, bouton toujours accessible, préférence persistée. Encadrés uniformes **sans bandes latérales colorées** ; statut texte + couleur.
- Splash → données cabinet → choix mode/stockage → admin Cloud si Cloud ; Desktop acteur local et verrou selon ADR, pas de compte distant forcé → dashboard. Choix pack à création mission selon édition ; dashboard de mission adapté.
- Respecter PG/WZ/DR/MD/CP et routes. Produire/faire valider wireframes restants par lots avant réalisation. Les cinq pages existantes sont référence ; localStorage prototype ≠ DB protégée.

## 5. Métier critique
- Sources originales immuables, hash sur octets, provenance ligne/objet, schémas/profils/transformations/tests versionnés. En-tête variable CSV/XLSX, comptes texte, montants D/C ou signé ou montant+sens. Ne pas inventer balance, supprimer silencieusement, ou déclarer dataset partiel valide.
- Montants exacts fixed point/décimal, jamais binary float pour calcul ; devises/échelles, arrondi explicite, dates strictes, golden independent.
- Rapprochement sur périmètres comparables, mouvements ≠ soldes ; absence référence ou écart documenté, candidats distincts des confirmés ; allocations sans double comptage.
- Risque/assertion/procédure/feuille/preuve/anomalie/rapport reliés. Auteur ne vise pas propre travail ; modification invalide visas dépendants sans détruire anciens ; fermé en lecture seule, réouverture motivée et autorisée.
- Anomalie statistique ≠ fraude ; couverture ≠ efficacité. Opinion et signature humaines. Rapport « projet » tant que non revu. Aucun seuil, provision, formule prudentielle ou norme supposée : source licite, juridiction/version, validation expert.
- Uniquement des fixtures fictives ; ne pas transférer données/secrets/pièces à LLM/service externe. IA hors chemin critique, jamais signataire.

## 6. Sécurité et stockage
Autorisation cabinet + mission + action + rôle, deny by default. IDs scoping, chemins contrôlés, parser borné, contrôle MIME/taille, timeout/cancel, injection/CSV formules neutralisées pour export tableur (valeurs exactes dans JSON/Parquet). SQLCipher/objets protégés, clés hors code, logs sans secrets. Auth Cloud / session locale selon ADR. Sauvegarde/restauration vérifiées, preuve hash, pas inviolabilité absolue. Outbox transactionnelle, replay idempotent, conflits explicites, aucun écrasement silencieux. Tester accès inter-cabinet/inter-mission et auto-visa. Données réelles/rétention/accès tiers uniquement après approbation.

## 7. Workflow d'ingénierie
1. Vérifier environnement, statut Git et AGENTS plus spécifique ; lire story et dépendances. Ne pas écraser modification utilisateur, force-push ou réécrire historique ; pas de secret/données réelles.
2. Plan limité, IDs, surfaces et modèle, critères. Clarifier blocage indispensable sinon hypothèse explicite/réversible.
3. Branche locale proposée feature/<story>-<slug> si dépôt existant/autorisé, commits atomiques « feat(F10): ... », migrations et fixtures seedées. Pas de push sans mandat.
4. Exécuter tests applicables, consigner commandes exactes/résultats, pas de faux succès. CI lint/build/test, contrats, secret scan et régression. Versionner dépendances.
5. Rapport PR : objectifs, IDs, fichiers, décisions, preuves/screenshot si dispo, tests et limites, migration/rollback, risques, demande de validation. Main stable, merge/release seulement si mandat/gate.
6. Mettre à jour backlog/ADR/CHANGELOG nouveau, jamais source historique. Tags SemVer proposés. Mock seul ≠ terminé.
Commandes candidates **après initialisation**, à vérifier avant exécution :
- Frontend : npm ci ; npm run lint ; npm run typecheck ; npm run test ; npm run build ; npx playwright test.
- Rust : cargo fmt --check ; cargo clippy --all-targets -- -D warnings ; cargo test.
- Python : environnement isolé, lockfile, python -m pytest, lint/typecheck défini POC.
- Cloud : ./mvnw verify si Maven wrapper retenu, Postgres test isolé.
- Desktop : commande Tauri définie M0 ; installer Windows propre sans Python séparé, offline.
Si commande indisponible, préciser et test de substitution. Ne pas masquer code retour. Fixture 100k/1M/5M, temps/RAM mesurés ; aucun chiffre inventé.

## 8. Gates
M0 POC local + sync deux postes ; go/no-go avant généralisation. M1–M6 wireframes validés à chaque lot, tests et preuves. M7 cas CAC complet fictif, pilote autorisé, validation PO et métier. M8–M10 packs + expert, régression Standard. C0 POC tôt ; C1–C5 indépendants release Standard. Done = critères prouvés, tests droits/erreurs, migrations/restauration, traces/source/version, doc/limites, approbation. Signaler perte/sécurité incohérente et arrêter action dangereuse.

## 9. Rapport de fin de tâche
- Milestone / IDs :
- Résultat observable et artefacts :
- Modifications / ADR :
- Vérifications exécutées (commande, statut, environnement) :
- Tests non exécutés / limites / risques :
- Migrations, sauvegarde, rollback :
- Validation métier requise :
- Prochaine action à autoriser :

## 10. Démarrage après validation du dossier
Vérifier dépôt GitHub privé réel et permissions ; initialiser README/AGENTS/docs/ADR/CI après mandat explicite sur dépôt cible. Aucun secret en chat. POC M0 uniquement fixtures fictives, sans Cloud externe ni coût. Ne pas créer ou modifier de dépôt sans instruction distincte.

# M2 — Lot 2 : intégration métier (v0.3.0-dev)
23 décembre 2026. Statut : développement et tests locaux réalisés ; recette indépendante et validation PO M2 encore requises. L'installateur M1 v0.2.0 demeure la seule livraison Windows. Aucun lancement GitHub Actions ni compilation Windows pour ce lot.

## Réalisation
| ID | Résultat |
|---|---|
| F01 / PG-003 | Registre collaborateurs, rôles d'affectation, activation/désactivation avec refus pour administrateur et collaborateurs affectés à une mission en cours. |
| F02 / PG-004 | Registre clients, notes permanentes et reprise d'une version antérieure en nouvelle version ; pièces PDF/PNG/JPEG de 5 Mio maximum, versions immuables, SHA-256, conservation de l'original chiffré, téléchargement explicite après contrôle d'intégrité. |
| F03 / PG-005, PG-007, WZ-002 | Création d'engagement en brouillon, dates, mandat, type, devise de juridiction, responsable et membres, contrôle des packs Standard au moteur et dans le formulaire. |
| F04 / PG-008 | Décision humaine motivée, indépendance et conflit ; refus de passage actif en présence d'un problème non résolu. |
| F09 / PG-012 | Jalons, responsable membre de mission, date, budget temps et terminaison ; planification bloquée tant que non acceptée. |
| X02/X04/X05 | Frontière de confiance Rust, SQLCipher, séparation de clé, migration transactionnelle, événements, refus des accès hors périmètre. |

Les six écrans validés, le tableau de bord et le journal sont intégrés au shell existant (clair, sombre, système, menu rétractable, encadrés uniformes). Les listes affichent 12 lignes par page, recherche clients/missions et filtre de statut. Le registre démarre vide ; les seules fixtures sont produites par les tests, aucune donnée de démonstration n'est injectée dans le produit. La vue web simple ne simule pas une base métier.

## ADR-M2-02 — raccordement local et pièces
- Point d'entrée Tauri `business_dispatch` reçoit un enum Rust désérialisé strictement (aucun chemin, clé, édition, acteur ou identité de session dans la requête). `LocalService` conserve la lease M1, l'autorité profil, la clé dérivée et le repository SQLCipher. Les droits sont contrôlés par le moteur. Le compte Windows reste la frontière de la session locale ; l'édition est Standard.
- Clé métier dérivée du secret M1 par HKDF : aucun secret nouveau dans le renderer. Fichier app-local fixe `business-v1.db`, distinct du profil M1. Profil absent si DB ou résidu de journal présent = refus. Coffre manquant si artefacts existants = refus, sans écrasement ni régénération.
- Migration v2 : ajout de BLOBs de documents dans la même base chiffrée pour conserver atomicité et preuve, empreintes, contrôle extension/signature, versions append-only et journal. Alternative reportée : stockage objet chiffré externe pour pièces volumineuses ; il faudra un protocole transactionnel et de sauvegarde. Pas de parser ni de rendu actif.
- Bornes choisies pour M2 : 2 000 clients/acteurs/missions par cabinet, 1 000 versions de pièces par client, 5 Mio par pièce, 200 événements récents. La pagination d'affichage n'est pas une pagination SQL. La volumétrie et les traitements différés seront dimensionnés aux jalons suivants.
- Les identités collaborateurs sont des métadonnées métier et non des comptes ; pas de visa indépendant authentifié. Aucun choix de rôle, d'édition ou de clé transmis par l'interface ne peut se substituer à l'autorité du profil.

## Vérifications réellement exécutées sur Linux
| Commande/essai | Résultat |
|---|---|
| `cargo test --locked --all-targets --manifest-path crates/business/Cargo.toml` | 11/11 tests : chiffrement/réouverture, refus mauvaise clé, DB claire et profil distinct, isolation, droits, doublons, dates/devise/packs, acceptation, planning, migration depuis vraie v1, pièces et historique, cycle collaborateur, contrat service. Messages HMAC attendus dans tests de mauvaise clé. |
| `cargo test --locked --manifest-path crates/foundation/Cargo.toml` | 7/7 tests, dont verrou multiprocessus et récupération après fermeture. |
| `cargo fmt` business et desktop | réussi. |
| `npm test` dans apps/desktop | 3/3. |
| `npm run build` dans apps/desktop | réussi : TypeScript et Vite. |
| `cargo build --locked --example integration_driver --manifest-path crates/business/Cargo.toml` | réussi. |
| `node apps/desktop/tests/m2-integration.cjs` | PASS, Chromium 1366×768, 0 erreur JS : onboarding, client, notes/reprise, pièces versionnées et original octet pour octet, équipe, packs verrouillés, refus puis acceptation, planning et terminaison, thème/menu, journal, réouverture après redémarrage du processus Rust. |

Le dernier test traverse React → transport Playwright de test → véritable Rust LocalService → véritable SQLCipher sur fichier temporaire, avec clé et profil fictifs. Ce n'est pas un mock du moteur ni un test de l'IPC natif Tauri ; le driver est un exemple de test isolé, non distribué et refuse les répertoires non vides non marqués. Il ne démontre pas le coffre Windows, la WebView2 ou l'installation NSIS. Le test de téléchargement couvre Chromium, non Windows. Les bibliothèques GTK/WebKit natives ne sont pas présentes dans l'environnement Linux ; pas de build Tauri attesté.

## Migration et limites avant exploitation
v1 → v2 transactionnelle après vérification profil, test sur véritable base v1 qui conserve ses lignes. Ne pas revenir à un ancien moteur v1 en ouvrant une base migrée v2 : utiliser une copie de sauvegarde antérieure vérifiée dans un environnement de test. Sauvegarde/restauration complète et récupération de clés non réalisées ; aucune base utilisateur réelle modifiée. L'empreinte vérifie les octets, pas l'innocuité du document : pas d'antivirus, pas de validation complète du format. Export explicite en clair ; l'utilisateur protège la destination. Le journal n'est pas inviolable. Pas d'authentification multi-utilisateur ni de licence Enterprise opérationnelle, ni de transfert N-1 intégral d'une mission (historique client et reprise de notes seulement). Aucun avis d'audit automatique. Les contrôles de documents et limites de volume devront être revus avant exploitation réelle. Les commandes natives sont séquentielles ; jobs asynchrones à traiter avec M3.

## Gate
Recette indépendante proposée à Dot : inspecter les changements, reproduire les 21 tests unitaires et le parcours Chromium/Rust, relire les frontières de confiance et les prérequis SQLCipher Windows. Retester spécifiquement coffre, démarrage concurrent, migration, WebView2 et téléchargement sur Windows à M4 ; aucune CI à déclencher maintenant. Attendre validation M2 avant M3 (Data Import Engine). Pas de données réelles.

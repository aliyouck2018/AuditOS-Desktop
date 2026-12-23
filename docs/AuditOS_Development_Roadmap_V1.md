# AuditOS — Development Roadmap V1
**Date : 23 décembre 2026 | Statut : proposition soumise à validation | Responsable produit : Alex Liyouck**

## 1. Mandat et état initial
Construire une application originale de commissariat aux comptes et d'audit financier pour l'Afrique francophone, d'abord SYSCOHADA, puis Banking et Insurance. Un monorepo, un noyau commun, des packs configurables. Standard = audit général ; Enterprise = Standard + packs sectoriels sous licence. Le mode Desktop autonome ou Cloud collaboratif est distinct de l'édition. Le déploiement institutionnel privé est une évolution, pas un prérequis commercial de Standard.

Les prototypes HTML, le Design System V2 et l'assistant d'import à sept étapes sont des preuves de conception, pas un backend opérationnel. L'assistant CSV a été testé au niveau JavaScript, pas intégralement rendu sur Chromium ; la persistance de production, XLSX, Windows, les performances et la sécurité restent à éprouver. Le catalogue historique recense 195 fonctions (40 MVP) et l'inventaire 78 pages (30 MVP). Les identifiants restent inchangés. La décision de lancer le codage autorise la préparation ; aucune date commerciale, certification, conformité ni dépôt existant n'est attesté ici.

### Références immuables
- AuditOS_Master_Reference_V1.md, §§4–5, 9–10 : workflow, architecture, POC et ADR.
- AuditOS_Catalogue_Fonctionnel_Etudes_de_Cas_V1.html : 195 fonctions et 8 cas.
- AuditOS_Mapping_UI_UX_Donnees_V1.html : champs, parcours, identifiants.
- AuditOS_UI_Screen_Inventory_V1.html : 30 pages MVP, 40 fonctions.
- AuditOS_UX_UI_Foundation_V2.md et AuditOS_Prototype_Interactif_V2.html : cinq routes et palettes.
- AuditOS_Data_Import_Mapping_V1.html, AuditOS_Onboarding_V1.html, AuditOS_Pack_Engine_UI_V1.html, AuditOS_Wireframe_Feuille_de_Travail_V1.html, AuditOS_Splash_Screen_V2.html : décisions/UI de travail ; les maquettes ne prouvent pas une implémentation.
- Documents compagnons : AuditOS_Product_Backlog_V1.md, AuditOS_Data_Model_V1.md et AGENTS.md.
En cas d'écart : journaliser la proposition, citer les IDs sources, faire arbitrer ; ne pas modifier les références.

## 2. Périmètre de livraison
| Lot | Édition / mode | Inclus | Hors périmètre initial |
|---|---|---|---|
| Socle | Toutes | Shell, stockage local protégé, workflow, pack/entitlements, import, risques/procédures, documents, audit trail | IA autonome, marketplace |
| Standard 1.0 | Desktop autonome | 40 fonctions source, dans leur variante minimale validée ; 30 routes ; mission de bout en bout | Portail client, circularisations avancées, qualité cabinet, tests avancés |
| Enterprise 1.0 | Desktop + serveur selon validation | Standard + premier sous-ensemble Banking, Insurance ; droits par pack, modèles spécifiques | ALM/stress, reporting prudentiel exhaustif, audit continu, IT audit, migration complète, Data Mart |
| Cloud | Mode collaboratif | POC précoce ; synchronisation, identités centralisées, droits, supervision, sauvegardes ; production après gates | SSO institutionnel complet et on-premise industrialisé à confirmer |
La connexion avec mot de passe est requise dans le mode Cloud, pas une création de compte distant imposée en Desktop. Desktop : acteur local identifié, contrôle de session et accès aux dossiers et clés ; définir le verrouillage local par ADR. Le catalogue initial distingue Solo/Professional/Enterprise ; la nouvelle nomenclature d'édition est une proposition d'harmonisation, pas un changement rétroactif du catalogue.

## 3. Milestones et critères de passage
Sprints de deux semaines proposés ; ordonnancement adaptable selon résultats. Fenêtres exprimées depuis T0 (date d'autorisation de démarrer), pas une promesse. Durées ne sont pas additives : chantier cloud, validation méthode et conception des écrans suivants se chevauchent.

| Gate / tag cible | Fenêtre indicative | Livrable | Critère mesurable de passage |
|---|---|---|---|
| M0 / v0.1.0 | S1–2 | POC Tauri + Rust + SQLCipher + Python sidecar, données golden, PDF | Build Windows propre, aucune dépendance Python externe, import/export hors ligne, benchmark 100k/1M/5M documenté, POC deux postes et ACK perdu, clés et restauration éprouvées ; ADR go/no-go |
| M1 / v0.2.0 | S3–4 | Splash, onboarding, shell, thème, profils, licence/Pack Engine | Premier lancement local sans compte distant, choix Cloud avant identité, thème et sidebar persistés, menus filtrés + commandes refusées côté moteur |
| M2 / v0.3.0 | S5–6 | Cabinet, clients, dossier permanent, mission, acceptation, planning | Création mission, réouverture depuis disque, indépendance documentée, refus accès hors mission, choix pack autorisé |
| M3 / v0.4.0 | S7–10 | Import Engine CSV/XLSX, GL/balance, rapprochements, tests analytiques | Sept étapes complètes ; source immuable ; erreurs bloquantes ; totaux indépendants exacts ; profils exportables ; rapprochement bancaire explicable ; pagination/annulation |
| M4 / v0.5.0 | S9–12 | Connaissance, matérialité, risques, contrôles, programmes | Modèles versionnés, décisions humaines, lien risque–assertion–procédure plusieurs-à-plusieurs ; couverture des risques à vérifier, calcul golden signé par méthodologue |
| M5 / v0.6.0 | S11–14 | Feuilles, échantillons, preuves, anomalies, revue | Tirage reproductible ; pièces intègres ; auteur ≠ approbateur ; correction et nouvelle soumission ; changement réouvre validations dépendantes |
| M6 / v0.7.0 | S13–16 | Synthèse, ajustements, projets PDF/DOCX, clôture et archive | Balance ajustée distincte, opinion humaine, documents rattachés aux versions et marqués projet, ZIP/manifeste vérifiable, reprise N+1 |
| M7 / v1.0.0-standard | M4–6 | Standard beta → pilote → release | 40 fonctions source tracées et validées dans leur variante MVP, 30 pages vérifiées, cas CAC complet restaurable, tests propres, aucun défaut critique ouvert, validation CAC et propriétaire |
| M8 / v1.1.0-banking-beta | M6–7 | Banking : crédits/garanties, dépôts, revenus, opérations, contrôles prioritaires | Jeu de référence synthétique, rapprochement portefeuille/GL, formules autorisées/versionnées et vérifiées par expert, exports et traces, droits pack |
| M9 / v1.2.0-insurance-beta | M7–9 | Insurance : contrats, primes, sinistres, provisions, réassurance, placements | Jeu de référence indépendant, rapprochement technique/GL, exceptions et données de périmètre, revue expert et rapports projet |
| M10 / v2.0.0-enterprise | M9–12 | Recette combinée Standard + Banking + Insurance | Régression Standard, sélection pack et isolation, performance sectorielle documentée, pilotes autorisés, validation de chaque lot, aucune prétention réglementaire non approuvée |
Le tag ci-dessus est une convention proposée (préversions SemVer et branche release à décider). Pas de release commerciale avant critères de sécurité, méthode, support et licence.

### Cloud : piste parallèle
| Gate | Dépendances | Vérification |
|---|---|---|
| C0 POC | M0 | Deux stores séparés, API locale de test, outbox + change log, replay idempotent et conflit conservé |
| C1 Identités / isolation | M1/M2, C0 | Authentification Cloud, révocation/expiration, tests inter-cabinet et rôle |
| C2 Sync objets + événements | M3, C1 | Reprise upload, hash final, ACK perdu, ordre causal, curseur, aucune DB SQLite copiée |
| C3 Collaboration réelle | M5, C2 | Deux postes, autorisations, approbation indépendante, conflit explicite, invalidation des visas |
| C4 Exploitation | M6, C3 | Restauration, mises à jour, rollback, métriques sans données sensibles, plan incident |
| C5 Pilote Cloud | M7/C4 | Validation sécurité et contrats de stockage, consentement/autorisation client ; hébergement et coût à approuver |
Une édition Enterprise peut fonctionner localement sans Cloud si le contrat produit le permet ; ne pas confondre pack et mode. Cloud collaboratif ne doit pas retarder Standard, mais C0 doit précéder la généralisation du modèle.

## 4. Architecture de référence à éprouver
React/TypeScript/Vite/Tailwind (tokens V2, Lucide), Tauri 2 + Rust pour interfaces système, sécurité, transactions et autorisations, SQLite/SQLCipher pour métadonnées et journal ; Python lancé à la demande avec Polars, fichiers Parquet protégés pour analytique, ReportLab/docxtpl/XlsxWriter pour sorties. Serveur optionnel Spring Boot/PostgreSQL/Flyway, HTTPS et stockage objet. IPC typé avec job_id, progression, cancellation, manifeste et accès restreint ; pas de chemins arbitraires ni de clés maîtresses dans le sidecar. Contrats versionnés partagés, pas de duplication silencieuse de logique métier.

Monorepo proposé : apps/desktop, apps/cloud-server, apps/cloud-portal, packages/ui, packages/contracts, packages/audit-core, packages/data-import, packages/document-engine, packages/pack-engine, python/analytics, python/reporting, packs/{standard,banking,insurance}, fixtures/, tests/, docs/, AGENTS.md. La disposition définitive doit suivre le POC (Rust crates et manifests Python/JS séparés au besoin).

## 5. Méthode et portes qualité
- Avant un lot : lire fiche mapping, inventorier routes, proposer wireframes des pages restantes, valider le lot avec Alex ; pas de renumérotation.
- Pendant : une story par changement cohérent, tests unitaires/d'intégration/contrats/E2E, migrations et fixture réplicable, PR courte, rapport d'écarts.
- Après : démonstration sur données fictives, résultat de tests réellement exécutés, artefacts et checksum, limitations, demande de validation. Ne pas assimiler un mock à une fonction opérationnelle.
- Cibles POC à mesurer : RAM/CPU/temps/disk/installateur sur Windows 4 et 8 Go si disponible ; 100k / 1M / 5M transactions ; cold/warm ; annulation propre ; seuils chiffrés à fixer après mesure. Aucun chiffre de performance annoncé sans preuve.
- Sécurité : test défaut deny, accès inter-cabinet, droits locaux même hors ligne, données protégées au repos, journal append-only avec contrôle d'intégrité et sauvegardes restaurables. Pas de prétention d'inviolabilité d'un poste compromis.
- Exactitude : montants décimaux/fixed point (jamais binary float pour le calcul comptable), dates, devises, rapprochement et échantillonnage vérifiés par référence indépendante ; fichiers bruts immuables.
- QA : Windows/WebView réel, 1366×768 et 1440×900, clavier, deux thèmes et sidebar totalement repliable. Pas de bande colorée latérale sur les encadrés.
- Qualité métier : validation des modèles, formules, seuils, normes/juridictions par CAC et spécialistes Banking/Insurance ; les versions des règles sont conservées, les anomalies ne sont pas effacées et l'opinion n'est jamais automatique.

## 6. Dépendances humaines et risques
| Risque | Mesure | Responsable de décision |
|---|---|---|
| Packaging Tauri/Python ou SQLCipher incompatible | POC ciblé, benchmark et ADR de repli | Tech + Alex |
| Sync tardive imposant refonte | C0 dès M0, identifiants stables et events versionnés | Tech |
| Confusion MVP vs 195 fonctionnalités | 40 source + variantes minimales ; scope lock | Alex |
| Catalogues sectoriels non fiables | Tout contenu original, sources licites, expert de domaine, approbation des règles | Méthodologue / CAC |
| Calculs incorrects | Golden datasets indépendants, précision, contrôles de périmètre | Tech + CAC |
| Données sensibles / pertes | Chiffrement, droits, restaurations et environnement synthétique | Tech + sécurité |
| Retard | Replanifier après M0 et chaque gate ; ne pas sacrifier revue/archives | Alex |
| Hébergement / coûts / licence | Aucune dépense ni déploiement externe sans accord | Alex |
L'estimation 4–6 mois Standard et 9–12 mois Enterprise suppose du temps dédié, des validations régulières et accès aux experts. Elle peut augmenter fortement si l'on travaille seul ou si le POC échoue.

## 7. Décisions à obtenir (ADR)
ADR-01 cible Windows/installateur ; ADR-02 Tauri/Rust/Python et IPC ; ADR-03 SQLCipher/gestion des clés ; ADR-04 représentation décimale et unités ; ADR-05 modèle isolation et rôles ; ADR-06 identité locale vs Cloud ; ADR-07 sync, ownership et conflits ; ADR-08 stockage et durée de vie objets ; ADR-09 licences/packs/déploiement ; ADR-10 gouvernance des règles et modèles ; ADR-11 format archive et reprise ; ADR-12 limites cibles de performance ; ADR-13 périmètre Banking/Insurance et critères d'expertise ; ADR-14 distribution et mises à jour.
Statut initial : proposés ; les choix de conception déjà exprimés sont à conserver, l'implémentation technique n'est pas encore approuvée.

## 8. Prochaine action proposée
Après validation des quatre documents et choix du dépôt privé : initialiser README, AGENTS.md, ADR, CI sans secrets ni services payants ; construire M0 exclusivement avec données fictives. Pas de publication ni de données clients ni de travail massif avant ce gate. Livrer un installateur ou, si Windows build indisponible, un build/test limité clairement identifié et un plan de vérification sur Windows.

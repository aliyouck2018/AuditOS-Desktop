# AuditOS — UX/UI Foundation V2
**22 décembre 2026 · POC de conception · Double thème · À valider avant extension**

## 1. Objet et périmètre

AuditOS est conçu comme un environnement de travail d'audit financier/CAC, local-first et orienté preuve. Ce POC vérifie les conventions de présentation, la navigation et les interactions structurantes avant la conception des 30 pages MVP. Il ne constitue ni un logiciel d'audit opérationnel ni une validation métier ou réglementaire. Il utilise exclusivement des données fictives (Cabinet Aster et sociétés illustratives), sans backend, appel réseau métier, authentification ou API payante.

Le référentiel le plus récent distingue 78 pages au total et 30 pages mobilisées par le MVP, ainsi que des modales, drawers, assistants et composants. Une page = une route ; les variantes et onglets ne sont pas comptés comme pages. Les cinq routes ci-dessous sont bien des pages MVP dans l'inventaire, pas cinq nouveaux modules autonomes. Les référentiels indiquent que les propositions UI ne sont pas formellement approuvées ; la demande autorise ce POC, pas la généralisation.

La V2 reprend strictement les cinq routes de la V1, en harmonisant les deux maquettes AuditOS fournies par le porteur du projet. Elle ne crée pas deux applications : chaque page conserve les mêmes actions et la même structure métier, indépendamment du thème.

## 2. Sources de conception (lecture seule)

| Référentiel | Apport retenu |
|---|---|
| [AuditOS_Catalogue_Fonctionnel_Etudes_de_Cas_V1.html](https://chatgpt.com/library?file_id=libfile_fde3_f-7525736ea6888191aa42ec0ac00fc34d_4fe84708ce288191a21a32ff3c38e9ac&account_id=personal) | 195 fonctions, cas F03, F07, F08 et F13 ; priorités source. |
| [AuditOS_Mapping_UI_UX_Donnees_V1.html](https://chatgpt.com/library?file_id=libfile_fde3_f-1f92a4c1073c8191942b9f3b75686b93_4fe84708ce288191a21a32ff3c38e9ac&account_id=personal) | Sections navigation, modèles d'interaction ; fiches F03 (l.163–221), F07/F08 (409–536), F13 (778–844). |
| [AuditOS_UI_Screen_Inventory_V1.html](https://chatgpt.com/library?file_id=libfile_fde3_f-36a38a0f2b4081918beec4159274d3f1_4fe84708ce288191a21a32ff3c38e9ac&account_id=personal) | Synthèse, routes et fiches PG-001 (l.268), PG-005 (405), PG-007 (469), PG-011 (615), PG-016 (787). Identifiants conservés. |
| [AuditOS_Master_Reference_V1.md](https://chatgpt.com/library?file_id=libfile_fde3_f-dcc3dc83b7cc81919d5dd725abc97b7b_4fe84708ce288191a21a32ff3c38e9ac&account_id=personal) | §4 : preuve/jugement humain ; §5 : Tauri/Rust/Python proposé, React+TypeScript+Vite+Tailwind ; §local-first et organisation du monorepo. |

Références visuelles V2 : maquette claire (navigation ardoise, accents indigo, surfaces blanches, tableaux denses) et maquette sombre (fond marine, panneaux sombres, étiquettes contrastées, accents bleus), toutes deux fournies par le porteur du projet. Les maquettes de questionnaires sont des références stylistiques, non un ajout au périmètre des cinq routes.

Aucun document de référence n'a été modifié. Les sources ont été consultées sur les sections pertinentes du POC, pas certifiées exhaustivement.

## 3. Application Shell

**Desktop-first** : cible de conception 1440 × 900 ; fonctionnement visé 1366 × 768 et navigation compacte sous 850 px. Au-delà du POC, tester les écrans sur Windows/WebView et avec des utilisateurs.

- Navigation gauche 244 px, repliable (66 px). Deux groupes : espace global et dossier de mission. Sélecteur de mission dans la sidebar ; les packs non inclus restent invisibles.
- Barre haute 60 px : fil d'Ariane, bascule soleil/lune, choix Clair/Sombre/Système, rôle simulé, aide. En contexte mission : entité, référence, exercice, devise, responsable, statut et onglets contextuels. L'espace mission n'est jamais confondu avec les vues cabinet.
- Zone de contenu : largeur fluide, marges 28 px, cartes et tableaux denses, défilement vertical. Tables à défilement horizontal si nécessaire.
- Barre d'état basse : stockage local de démonstration, données fictives, état hors ligne simulé. Aucun indicateur ne promet une vraie sync.
- Drawer droit (390 px) : détails et modifications rapides ; les champs sont conservés dans la mission sélectionnée.
- Modale centrée courte ; wizard deux étapes pour nouvelle mission ; détails de feuilles en split-view.
- Aide contextuelle déterministe, sans LLM. Le Copilot, les paramètres IA privés et les autres pages non retenues ne sont pas implémentés.
- Les profils Auditeur, Chef de mission et Lecture seule simulent la disponibilité des commandes. Un dossier clôturé ou une feuille soumise est non modifiable. Les droits devront être contrôlés par Rust/API en production, pas par l'UI seule.

### Arborescence de navigation
```mermaid
flowchart LR
  H["PG-001 Accueil"] --> L["PG-005 Registre"]
  L --> W["WZ-002 Création mission"]
  W --> L
  L --> M["PG-007 Accueil mission"]
  M --> R["PG-011 Risques/contrôles"]
  M --> P["PG-016 Feuilles"]
  R --> D["DR-002 Détail du risque (simplifié)"]
  D --> P
  P --> P2["Onglets documentation / preuves / conclusion"]
  P2 --> S["Soumission simulée — PG-019 hors POC"]
```
Routes source conservées ; préfixe # pour le fonctionnement autonome sans HTTP serveur. La mission active reste accessible depuis la navigation.

## 4. Design system proposé

Identité visuelle commune, deux palettes sémantiques. La V2 reprend l'ardoise et l'indigo de la première maquette, le bleu marine et le bleu vif de la seconde. La grille, les espacements, les interactions et l'iconographie restent communs ; pas de duplication des pages.

| Token CSS | Clair | Sombre | Usage |
|---|---|---|---|
| --nav | #202B3B | #08131F | Navigation persistante |
| --primary | #4C46B5 | #125BC6 | CTA |
| --accent | #4941AD | #8BB9FF | Focus, sélection |
| --text | #192436 | #E9EEF7 | Texte principal |
| --muted | #566477 | #A8B7CA | Métadonnées |
| --bg | #F6F7FA | #101821 | Fond de travail |
| --surface | #FFFFFF | #151E2A | Cartes et formulaires |
| --border | #E0E4EB | #293747 | Séparation |
| --red-text / --red-bg | #A12D2A / #FCE9E7 | #FFB4AF / #472A2E | Risque / erreur |
| --amber-text / --amber-bg | #895600 / #FFF0D6 | #FFCF75 / #3A2C18 | Attention, en revue |
| --green-text / --green-bg | #226641 / #E4F4E9 | #8DE4B3 / #173B30 | Succès / validé |
| --blue-text / --blue-bg | #2456A2 / #E8EFFD | #9FC7FF / #173451 | Info / en cours |

Les tokens complets sont définis dans src/styles.css (surfaces secondaires, bordures de champs, états survolés/actifs, graphiques, matrice, overlays, ombres). Le logo commun et les icônes Lucide sont déclinés avec les tokens du thème.

### Gestion du thème
- Clair en première ouverture pour correspondre à la maquette claire ; menu explicite Clair, Sombre, Système. La bascule rapide alterne les deux thèmes effectifs.
- Système : résolution via prefers-color-scheme, suivi des changements de préférence de l'OS en session.
- Préférence persistée séparément dans localStorage ; application via data-theme sur l'élément racine et color-scheme natif.
- Les routes, rôles, filtres, saisies non enregistrées, données et états métier ne sont pas remplacés lors de la bascule. Aucun réseau.

Typographie : Inter si disponible localement, sinon Segoe UI/Arial. Pas de téléchargement de police. Titres 29/19/16 px, corps 14 px, tableaux 13 px, métadonnées 11–12 px ; hiérarchie par taille, graisse et contraste. Espacement de base 4 px (8, 12, 16, 20, 24, 28). Rayons 6–9 px ; ombres légères. Icônes Lucide intégrées au bundle.

| Composant | Comportement |
|---|---|
| Bouton | Principal plein, secondaire bordé ; disabled visible, focus clavier. |
| Table / liste | En-tête, cellule principale et référence, filtre texte/statut, ligne cliquable, état vide. |
| Badge | Libellé textuel + point de statut, jamais couleur seule. |
| Indicateur | Valeur, unité, interprétation ; données de la mission ou agrégat. |
| Formulaire | Label permanent, champs requis *, message de validation, saisies longues en zone texte. |
| Wizard | Étapes et bouton retour ; conservation des saisies sur retour ; vérification dates et doublon. |
| Drawer | Détail contextuel, fermeture explicite, preuve/réponse. |
| Éditeur | Liste + onglets ; enregistrement explicite, dirty state, version, blocage soumission. |
| Matrice | Heatmap 3×3 avec valeur et axes, filtre par niveau et tableau textuel. |
| État système | Bandeau lecture seule et notice d'information, toast de résultat, confirmation reset. |

Accessibilité : labels, focus visible, boutons natifs et certains tableaux activables Entrée. À durcir : gestion focus modal (piège/restauration), raccourcis clavier, lecteurs d'écran, audit de contraste WCAG, densité réglable et virtualisation sur grandes populations. Les deux thèmes sont produits ; leur contraste et l’accessibilité doivent encore faire l’objet d’une recette exhaustive.

## 5. Contrats des cinq pages

| Page et route source | Traçabilité et rôle | Contenu / actions POC | Limites |
|---|---|---|---|
| PG-001 / | Support ; F02 F03 F24 S07 secondaires (inventaire) ; tous habilités | 4 KPI de portefeuille, distribution statuts, points d'attention, missions récentes ; reprise de dossier / création. | Pas de fiche client, notifications réelles ni Enterprise. |
| PG-005 /missions | F03 principal ; auditeur/chef/associé (source) ; lecture seule de test | Liste filtrée, statut/progression/phase ; WZ-002 simplifié : client, type, mandat, début/fin, devise, équipe, responsable, échéance ; création brouillon. | Client libre fictif, pas de registre client PG-004, affectations et droits réels absents, édition du mandat reportée. |
| PG-007 /m/:missionId | Support F03 F09 F12 F17 F18 N05 S07 secondaires ; équipe habilitée | En-tête dossier, phase, jalons, statut, risques liés et feuilles, liens vers PG-011 et PG-016. | Planning, programme, revue, opinion et autres liens hors POC ne sont pas actifs. Progression/jalons indicatifs. |
| PG-011 /m/:missionId/risques | F07/F08 principaux MVP ; N06 Enterprise non activé ; auditeur/chef | Risque, cycle, compte, assertion, cause, score impact/probabilité, contrôle, réponse ; création, drawer de détail, onglet contrôle interne, référence de preuve et conclusion. | 1 risque ↔ 1 diligence simplifié ; aucun questionnaire versionné complet, propriétaire/fréquence, catalogue contrôles, test réel, constat dédié ou N06. |
| PG-016 /m/:missionId/travaux | F13 principal ; auditeur/chef | Liste, création, objectif, méthode, population, échantillon, observation, référence de risque, preuve fictive, auteur, conclusion humaine ; brouillon, version, soumission simulée. | Ni journal immuable ni historique des versions complet ; pièces = métadonnées illustratives, pas fichiers ; revue PG-019 et finalisation PG-020 hors POC. |

### Règles de base
- F03 : client, dates, type/devise, responsable et équipe requis ; fin >= début, échéance >= fin, dédoublonnage par client/période/type/mandat. Nouveau dossier = brouillon/acceptation. Pas de décision d'indépendance automatique.
- F07 : score illustratif impact × probabilité (1–3), élevé >=6, modéré >=3, faible sinon ; à valider avec méthodologues. Le taux « couverture » signifie exclusivement présence d'une feuille liée, pas efficacité ou suffisance. Pas de jugement automatique.
- F08 : la conception et l'efficacité sont distinguées ; le statut Testé est inaccessible sans référence de preuve et conclusion. Un changement de ces données remet l'efficacité à tester.
- F13 : objectif et méthode requis à l'enregistrement ; conclusion et au moins un spécimen de preuve requis à la soumission. Une feuille en revue n'est plus éditable. L'auteur est fictif et la version est un compteur de simulation, non un audit trail. Le contrôle de liens est limité au dossier et au modèle 1:1.

## 6. États UX

| État | Démonstration / règle cible |
|---|---|
| Initial | Jeu de données local de cinq dossiers ; Atlas Distribution a cinq risques et trois feuilles. |
| Vide / filtre sans résultat | Message contextualisé ; nouveau dossier sans travaux ni risques. |
| Erreur de saisie | Validation des champs, dates, doublon, preuve/conclusion avant revue. |
| Brouillon | Création immédiate de mission et travaux ; sauvegarde explicite de l'éditeur. |
| Modifications non sauvegardées | Texte dans l'éditeur et confirmation de sortie via navigation interne ; avertissement de fermeture navigateur. |
| Lecture seule | Dossier clôturé, rôle Lecture seule, feuille en revue ; contrôles désactivés. |
| Hors ligne | Bundles locaux et localStorage ; état switch simulé seulement. |
| Conflit, chargement asynchrone, accès refusé backend | Pas d'implémentation réelle ; concevoir après validation du POC. |

## 7. Architecture technique du prototype

React + TypeScript + Vite + Tailwind CSS, icônes Lucide. Aucun serveur applicatif. Le build single-file intègre JS et CSS dans le fichier HTML. Le code source est éditable, les données seed sont dans src/data.ts, tokens et composants de présentation dans src/styles.css et src/main.tsx. La V2 utilise src/theme.ts pour le choix et la résolution du thème. Les données de démonstration utilisent localStorage sous une nouvelle clé dédiée (pas de migration des éventuelles saisies V1 ; séparation volontaire des deux démos) ; si le navigateur interdit le stockage fichier, la session reste interactive mais aucune persistance n'est garantie. Aucune donnée réelle ne doit être saisie.

Pour l'industrialisation : scinder App en Shell, composants UI, routes, modules métier et adaptateurs de repository. Interface de commandes et événements typés ; projet Tauri à valider, Rust pour règles et sécurité, SQLite/SQLCipher pour stockage, Python/Polars pour analytique, ReportLab pour rapports. Ne pas migrer localStorage tel quel ni confondre logique simulée et contrôle métier. Les droits, chiffrement, audit trail, révision et isolation doivent être assurés hors UI.

## 8. Recette et scénario de validation

1. Accueil : vérifier les KPI, ouvrir le registre, filtrer par statut ou client.
2. Créer une mission fictive avec wizard ; vérifier le brouillon et l'état vide, puis revenir à Atlas.
3. Atlas → synthèse → Risques ; inspecter R-01 et le contrôle associé ; ouvrir FT-01.
4. Dans FT-01, tenter de soumettre sans conclusion : refus attendu. Saisir une conclusion fictive en onglet Conclusion, enregistrer, soumettre, vérifier En revue et champs non modifiables.
5. Créer un risque sans réponse ; créer une feuille qui lui est liée et examiner le taux de rattachement.
6. Simuler Lecture seule : vérifier que l'ajout est désactivé ; tester dossier clôturé. Basculer hors ligne/sync simulée. Réinitialiser après essais.

7. Basculer rapidement entre clair et sombre ; contrôler les cinq pages, badges, inputs, drawer, modal, matrice et éditeur. Changer de thème pendant une saisie non enregistrée, puis recharger après sélection du thème.
8. Choisir Système, comparer avec l'OS, vérifier la préférence et la lisibilité.

**Recette V2** : compilation TypeScript/Vite réussie. Chrome, viewport desktop 1363 × 936 : accueil en clair et sombre, registre, accès mission puis risques, drawer et lien FT-01, éditeur en sombre puis clair avec saisie conservée, sauvegarde locale simulée, choix Système résolu en clair, préférence sombre conservée après rechargement, bascule rapide, ouverture du wizard, lecture seule et réinitialisation vérifiées. Les parcours V1 et leurs contrats sont conservés ; il ne s'agit pas d'une recette exhaustive de non-régression. À faire avant généralisation : audit WCAG, tests Windows/WebView, changement réel de préférence système, tests multi-rôles et cas limites, stockage file:// et performances.

## 9. Gate de validation utilisateur

Valider séparément :
- [ ] Direction artistique des deux modes (clair ardoise/indigo, sombre marine/bleu), densité, lisibilité.
- [ ] Shell et navigation globale/contextuelle.
- [ ] Registre et wizard.
- [ ] Synthèse de mission et ordre des phases.
- [ ] Risques/contrôles et représentation des niveaux.
- [ ] Feuille de travail, preuves, onglets, soumission.
- [ ] Modes lecture seule, statut hors ligne et aide.
- [ ] Arbitrages : couleur, densité, taille de police, modèle de relations plusieurs-à-plusieurs, droits par rôle, traitement des preuves et workflow de revue.

Après approbation explicite de la V2 : produire les wireframes des 25 autres pages MVP par lots. Aucun développement backend ou généralisation initié à cette étape.

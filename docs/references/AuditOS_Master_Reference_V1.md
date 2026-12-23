---
title: "AuditOS — Master Reference V1"
subtitle: "Référentiel maître produit, marché, architecture et reprise du projet"
date: "22 décembre 2026"
lang: fr-FR
---

# 1. Mode d'emploi et synthèse de décision

**Version :** V1 · 22 décembre 2026 · Document de cadrage, non spécification approuvée.  
**Projet :** AuditOS — logiciel professionnel d'audit financier et de commissariat aux comptes (CAC), priorité espace OHADA.  
**Objet :** rendre le projet portable vers une nouvelle conversation ChatGPT, Codex ou un autre agent, sans dépendance à l'historique du chat.

Ce fichier consolide l'étude de marché et le benchmark CAGESI réalisés le 21 décembre 2026, ainsi que les discussions sur le workflow, les technologies desktop et le cloud local-first. Il ne remplace pas les preuves et bibliographies des rapports sources. Aucune nouvelle étude de marché, validation métier, dépense, prise de contact ou implémentation n'a été effectuée pour cette consolidation.

## 1.1 Statuts et discipline de décision

| Code | Signification |
|---|---|
| **U** | Demande ou orientation explicitement exprimée par l'utilisateur ; ne vaut pas validation de tous les détails. |
| **F** | Fait documentaire observé dans les rapports sources, à la date indiquée. |
| **V** | Observation visuelle effective d'un écran (pas une validation du fonctionnement). |
| **T** | Opération décrite dans une transcription publique ; pas nécessairement visionnée. |
| **D** | Déclaration d'éditeur, profil ou communication commerciale non auditée. |
| **I** | Indice externe, à interpréter selon son périmètre. |
| **P** | Proposition de conception, priorité ou recommandation ; à approuver. |
| **H** | Hypothèse chiffrée ou objectif technique, non mesuré. |
| **O** | Décision ouverte ou information non vérifiée ; ne signifie pas absence. |

**Règle fondamentale :** aucune approbation explicite de l'intégralité du stack, du prix, du calendrier, du modèle juridique, du modèle d'hébergement ou de la conformité n'est documentée. Les choix détaillés ci-dessous sont des propositions, même quand une réponse précédente parlait de « stack retenu ». Le projet, le nom AuditOS, la recherche sur l'audit financier/CAC en Afrique francophone, l'intérêt pour une application desktop peu gourmande et l'exploration de Polars/ReportLab sont exprimés par l'utilisateur.

## 1.2 Vision à préserver

AuditOS viserait un dossier d'audit de bout en bout, orienté **preuve et jugement professionnel**, plutôt qu'une application de formulaires ou un chatbot. Les auditeurs prépareraient, exécuteraient et documenteraient leurs travaux même sans réseau ; les superviseurs pourraient réviser les travaux, et le cabinet conserverait un dossier portable et vérifiable.

- **OHADA native (P)** : SYSCOHADA révisé, démarche ISA, exigences CAC, modèles et paramètres juridictionnels validés par des professionnels.
- **Local-first (P)** : logiciel Windows autonome, données locales protégées, synchronisation différée optionnelle.
- **Data-driven (P)** : moteur déterministe et reproductible sur balance/grand livre ; automatisation des tests sans dépendance à un LLM.
- **Privacy-first (P)** : maîtrise des accès, résidence des données documentée, réversibilité, option dédié/on-premise.
- **AI-assisted (P)** : suggestions, rédaction et recherche contextualisée avec sources, revue et responsabilité humaine.
- **Positionnement (P)** : petits et moyens cabinets indépendants, en priorité Cameroun puis marchés OHADA documentés. Éviter le périmètre ERP, comptabilité de production, paie ou GRC généraliste au démarrage.

## 1.3 Règle de reprise

Le présent V1 réconcilie les propositions initiales web avec l'orientation plus récente desktop. Il n'est pas un PRD exhaustif (les 200–300 exigences détaillées évoquées n'ont pas été produites), un manuel normatif, un devis, ni le constat d'un produit déjà développé. Ne pas transformer une hypothèse en engagement. Avant une implémentation massive, valider la méthodologie avec des CAC et éprouver le local-first au moyen d'un POC.

# 2. Marché, contexte et opportunité

**Source principale : [M], pp. 2–6, 13–18, 21–23.** La recherche précédente était exclusivement documentaire et arrêtée au 21 décembre 2026. Aucun cabinet n'a été contacté.

## 2.1 Unité de marché et recensement

Le proxy B2B utilisé est le nombre de sociétés/structures inscrites aux ordres professionnels. Il ne correspond pas à des licences, des utilisateurs, un nombre de mandats, ni un total de véritables acheteurs. Les indépendants personnes physiques ne sont pas ajoutés pour éviter le double comptage. Les catégories et dates sont hétérogènes.

| État | Structures | Date / réserve |
|---|---:|---|
| Sénégal | 177 | Fin 2025, discours officiel |
| Côte d'Ivoire | 168 | Tableau 30/04/2026, section B |
| Bénin | 144 | Fin 2025, rapport moral |
| RDC | 134 | Annuaire consulté ; autre version 145 |
| Burkina Faso | 64 | Publication 2026, catégorie large |
| Cameroun | 57 | Tableau 2023 reproduit ; à actualiser |
| Togo | 50 | Matricules A2 distincts, 2025 |
| Mali | 41 | Chiffres de l'ordre, non datés |
| Congo | 29 | Tableau 08/04/2026 |
| Gabon | 23 | Sociétés, tableau 2025 |
| Niger | 22 | Publication 2026 |
| **Total documentaire** | **909** | 11 des 17 États ; non exhaustif |

Les six États non intégrés : Guinée (62 entrées brutes à dédupliquer), Tchad (tableau 2020 ancien), Centrafrique, Comores, Guinée-Bissau, Guinée équatoriale (totaux récents non établis). Le Maroc et le reste du Maghreb ne font pas partie de ce TAM OHADA. Les annuaires et annexes nominales figurent dans [M] ; environ 100 noms présentés, pas la liste exhaustive de 909. Actualiser et vérifier les registres avant toute prospection.

## 2.2 TAM, SAM, SOM — hypothèses, non prévisions

Les montants sont exprimés en FCFA comme unité de modélisation (notamment la RDC a une autre monnaie). Hors taxes et services ponctuels.

| Indicateur (H) | Hypothèse ou calcul |
|---|---|
| TAM documentaire | 909 × 420 000 / 720 000 / 1 200 000 FCFA/an = 381,8 / 654,5 / 1 090,8 M FCFA/an |
| SAM initial | Cameroun 57 + CI 168 + Sénégal 177 + Bénin 144 = 546 ; pertinence supposée 35–60 % = 191–328 structures |
| SAM à ARPA central | 191–328 × 720 000 = 137,5–236,2 M FCFA/an |
| SOM prudent à 36 mois | 10 cabinets × 420 000 = 4,2 M FCFA ARR |
| SOM central à 36 mois | 25 × 720 000 = 18 M FCFA ARR |
| SOM ambitieux à 36 mois | 50 × 1 200 000 = 60 M FCFA ARR |

ARPA = revenu annuel moyen par cabinet ; ARR = revenu récurrent annualisé. Aucun taux de conversion, churn, part de marché ou capacité d'achat validé. Le scénario central n'est pas un objectif contractuel. À 20 % d'adoption de l'ensemble documentaire et 720 k FCFA/an, la catégorie représenterait approximativement 131 M FCFA/an, non la part d'AuditOS.

## 2.3 Cible, tarification et validation commerciale

Proposition : cabinet indépendant de 3–20 collaborateurs, plusieurs mandats, responsable méthode et autonomie de choix logiciel. Cameroun pour les pilotes ; Côte d'Ivoire et Sénégal pour élargissement ; Bénin ensuite. Filtrer les cabinets purement comptables, les réseaux équipés d'outils imposés, les budgets et mandats réels.

| Offre commerciale explorée (H) | Prix mensuel discuté | Fonction envisagée |
|---|---:|---|
| Solo | 35 000 FCFA | Dossier autonome, 1–3 utilisateurs selon politique finale, export |
| Cabinet | 60 000–90 000 FCFA | 4–10 utilisateurs, collaboration, revue, portail |
| Pro / dédié | 150 000 FCFA et plus | Déploiement dédié, multi-bureau, SLA et devis |

**Distinction importante :** l'édition Solo technique est autonome sans collaboration ; le nombre de sièges et la politique commerciale Solo restent à trancher. Ne pas assimiler les anciennes offres proposées à des tarifs publics d'AuditOS. Onboarding, migration et formation éventuellement facturés séparément ; facturation annuelle et remise à tester.

Simulation de [M] : ARPA 60 k/mois, coûts variables 15 k/cabinet (infrastructure + support), contribution 45 k, coûts fixes 1,5 M/mois, point mort 34 cabinets. À 25 cabinets, contribution 1,125 M/mois ; ne couvre pas 1,5 M. Hors développement initial, impôts, acquisition, amortissements et financement.

Hypothèses de validation future : 10–15 entretiens avec CAC/chefs de mission, dont au moins 5 exprimant problème et budget plausibles ; 3–5 pilotes, dont 3 achevant une mission et acceptant un prix, sans défaut de sécurité critique. **Aucune autorisation de contact ou dépense n'est donnée par ce document.** Demander autorisation avant toute démarche externe.

# 3. Intelligence concurrentielle

**Sources : [M], pp. 7–15 et 21–22 ; [B], pp. 2–17, 20 ; [C], discussions.** Le tableau ci-dessous ne présume pas des parts de marché. D = revendication, F = existence documentaire, I = indice, O = inconnu.

| Offre | Éléments documentés ou déclarés | Prix et limites |
|---|---|---|
| HOLOS / MAAS Consulting (Yaoundé) | D : fondation 2016, Charles Akoa Akoa Ndjana, 18 personnes annoncées ; V2 web, ISA/CAC, SYSCOHADA, PCG/IFRS, planification, revue, rapports. Assistant Claude API annoncé sur site général. | Devis/non publié ; six cabinets annoncés, non corroborés ; stack, résidence, offline, effectif produit O. |
| Africa Audit Suite / CAGESI (Bamako) | D : profil 2022, 2–10 personnes ; Gaoussou Kanfana apparaît comme collaborateur, mandat social non établi. Web, ISA/OHADA, risques, cycles, revue, rapport, portail, sécurité revendiqués. | Devis ; 150+ cabinets/15 pays annoncés sur .com, non corroborés ; attribution juridique/identité des deux domaines et références à vérifier. |
| Auditis / Business Mind (Bamako) | D : dossiers CAC, tests, cycles ISA, ISA 530, EQR, signature, pilotage ; web et compte commun avec Comptis. | Prix indicatifs publiés : 60 k XOF/mois Starter 3 personnes/un produit ; 175 k Cabinet 9 personnes/deux produits ; 350 k Cabinet+ 20 personnes. Direction/date/effectif, utilisateurs externes et hébergement O. |
| EGOUEXPERT / Baker Tilly CI | D : logiciel lié à Yzas Baker Tilly CI, auteur Noël Koffi Yao ; organisation, risques, tests, rapports, suivi. | Prix et stack O ; I : rapport ARMP Burundi 2013 pour produit APPM marchés publics, pas le logiciel CAC. |
| Auditsoft Premier OHADA / Lefebvre Dalloz | F : documentation et installateur Windows 2026 ; produit depuis 1995 selon source ; D : démarche ISA et adaptation OHADA, outils de contrôle. | Abonnement, prix O ; partenariat CATANA et offre d'emploi Abidjan sont des indices, pas licences ni preuve de part de marché ; synchronisation/hébergement O. |
| Caseware (Canada / distribution Afrique) | D/F : activité depuis 1988, David Marquis CEO depuis jan. 2025 ; Audit Cloud web, localisation ISA-OHADA, portail et revue. Groupe revendique 23 000+ clients, 475 000+ utilisateurs, 130 pays (monde) ; Africa 25 000+ utilisateurs revendiqués. | Prix OHADA O ; certifications revendiquées, périmètre à vérifier ; renouvellement public Afrique du Sud non preuve de CAC francophone. |
| CERCIM | O : identité/produit non établi par recherche ciblée ; pas de lien juridique démontré avec CAGESI. | O : dirigeants, effectifs, clients, tarifs, architecture. |

Les six offres directes documentées sont HOLOS, AAS, Auditis, EGOUEXPERT, Auditsoft et Caseware. Le cas CERCIM reste une piste non résolue. Les sources publiques ne permettent pas de connaître leurs licences payantes, revenus, financements, rétention ou parts de marché OHADA. Pour HOLOS, les références générales MAAS ne sont pas automatiquement clientes du logiciel ; pour Auditis, le prix des niveaux supérieurs inclut d'autres métiers.

## 3.1 Benchmarks internationaux et substituts

| Solution / catégorie | Inspiration proposée, non parité exigée |
|---|---|
| Caseware Working Papers / Audit | Dossiers interconnectés, import, ajustements, reprise N-1 ; SmartSync comme analogue conceptuel à étudier, pas preuve d'identité architecturale à AuditOS ni d'offline OHADA. |
| RevisAudit / DreamAudit | Ergonomie francophone, méthodologie CAC, modèles, workflow et IA assistée selon documentation évoquée dans le chat. AD Associés au Maroc cite RévisAudit (indice hors OHADA). |
| Inflo | Data analytics, populations complètes, collaboration client, visualisation et gestion de la qualité. |
| TeamMate Analytics | Bibliothèque de tests, Benford, tirages, valeurs atypiques ; outil analytique, pas un dossier CAC complet. |
| CCH Audit Automation | Démarche méthodologique, questionnaires, risques, supervision. |
| Smart Hissab | Audit légal/contractuel marocain (CGNC), revue de grand livre, cycles et rapport ; pas équivalent OHADA. |
| Excel / Word et outils internes | Substituts ou pratiques à étudier ; aucun volume d'usage estimé. Import/export et migration progressive importants. |

Les fonctionnalités de ce sous-tableau sont une synthèse de discussions fondées sur documentation publique, sans essais authentifiés ni collecte exhaustive de manuels. Approfondir avant de produire un référentiel de 200–300 exigences. Ne pas copier d'interface, texte, modèles ou méthodologie propriétaires. Créer une expérience originale à partir des besoins professionnels.

## 3.2 CAGESI : chronologie et qualité des preuves

[B] recense 15 vidéos publiques représentant environ 7 h 12 ; huit titres explicitement AAS, deux génériques audit, cinq produits voisins. Quatre transcriptions publiques analysées ; une vidéo locale de 6:59 (MP4 640×360, 418,52 s) inspectée via 21 captures, dont 10 dans [B]. Le lecteur YouTube distant ne progressait pas : la preuve visuelle vient uniquement du MP4, pas de toutes les vidéos. Les timecodes sont des points d'accès, et les sous-titres automatiques comportent des erreurs.

| Date | Source et constat | Interprétation |
|---|---|---|
| 24/12/2025 | Deux vidéos titrées Africa Audit Suite | F : nom déjà public ; contenu non vérifié |
| 07/01/2026 | [Démo J](https://www.youtube.com/watch?v=0eOzQhzg6dY), 6:59 ; suffixe .bolt.host | V : écrans et indice Bolt ; sous-domaine exact illisible |
| 12/01/2026 | Démo installation/licence | F : titre ; pas preuve d'on-premise |
| 31/08/2026 | [IA intégrée A](https://www.youtube.com/watch?v=CZ1ay7CElfo), 1:08:13 ; domaine .app enregistré selon RDAP | T : opérations IA ; F : date du domaine, aucun lien causal établi |
| 20/11/2026 | [Planning P](https://www.youtube.com/watch?v=6q5LCaQujJ0), 19:03 ; [Exécution E](https://www.youtube.com/watch?v=FLdDuoQ1vQg), 2:28:34 | T : tâches, budget, imports, analyses, programmes, feuilles |
| 22/11/2026 | [Finalisation F](https://www.youtube.com/watch?v=zYqAfZtOUEU), 2:09:12 | T : échantillons, points d'audit, LCB-FT, opinion, archive, portail |
| 21/12/2026 | Site commercial et inspection passive précédente | Indices d'hébergement et de ressources Lovable ; React/TanStack inféré, pas preuve de migration intégrale ni backend. |

Hypothèse plausible : outils de développement assisté par IA utilisés. Le suffixe Bolt et les ressources associées à Lovable ne révèlent ni les développeurs, ni le modèle IA, ni la proportion de code généré, ni le coût, ni la sécurité du produit. Les versions août/novembre ne peuvent pas être attribuées automatiquement à Lovable. Aucun scan, contournement, compte ou dépense n'a été effectué.

## 3.3 Preuves fonctionnelles AAS sélectionnées

| Capacité | Évidence de janvier (V) | Évolution décrite (T) |
|---|---|---|
| Dossier, client et seuils | J 00:05, 01:35, 01:55 | A 03:52 ; E 10:00 |
| Connaissance entité | J 02:30–03:15 | P 01:38–02:44, sources documentaires |
| Questionnaires CI | J 03:40–03:55 | P 03:17–05:25, génération et ajout de questions |
| Risques | J 04:10 | A 19:11, note à 22:47 |
| Planning, lettre | J 04:35–05:50 | P 05:46–16:36, tâches, temps, PDF |
| Sondages | J 06:05–06:30 | F 1:49:34, portail/demandes |
| Import, intégrité, Benford | Non montré | E 00:22–34:45 ; A 25:30 |
| Revue analytique | Non montrée | E 36:00–1:11:54 |
| Rapprochement bancaire | Menu | A 39:07 ; E 1:34:15 |
| Programmes, feuilles, revue | Menu | E 1:37:10–1:44:26 ; A 50:05 |
| Échantillonnage, anomalies | Menu / compteur | F 04:55–13:41, 32:06–34:02 ; A 52:01 |
| LCB-FT / opinion / rapport | Menu opinion ; LCB-FT non vérifié | F 50:37–1:42:47 |
| Archivage | Non vérifié | F 1:44:17–1:47:56, SHA-256 cité |
| IA | Non vérifiée | A 11:49, 1:04:07 ; P 03:17 |

Ces constats justifient de considérer AAS comme un concurrent évolutif, non une simple maquette. L'exactitude des algorithmes, la sécurité, l'isolation des rôles, les pièces, les signatures, l'archivage et l'usage payant demeurent non vérifiés. La matrice intégrale et les captures sont dans [B], pp. 6–16. Il n'existe pas de preuve publique suffisante que les offres locales soient dépourvues de mode hors ligne.

# 4. Référentiel fonctionnel V1

## 4.1 Workflow métier cible

Accepter et maintenir la mission → planifier et évaluer les risques → collecter et réconcilier les données → exécuter les diligences → superviser et résoudre les points → finaliser l'opinion et les rapports → archiver et reprendre N+1.

Principe d'interconnexion : compte/assertion → risque → diligence → population/échantillon → pièce et feuille de travail → anomalie/ajustement → synthèse → jugement et rapport. Une modification significative doit signaler les documents dépendants à réviser, sans réécrire une conclusion humaine déjà visée. La balance originale est immuable ; les ajustements sont distincts et versionnés.

Les références ISA/OHADA proviennent de [M], p. 15 et bibliographie [18–18b]. Le règlement 01/CM/2017 sur l'harmonisation des pratiques prévoit un cadre ISA pour les audits concernés, complété par les exigences OHADA. **La version exacte des normes, diligences, dates et règles par juridiction doit être confirmée par les CAC et juristes compétents.** Ne pas prétendre à une certification ni à une conformité réglementaire sur la base de ce document. Distinguer ISQM 1/2 (qualité et revue qualité) des simples visas de mission ; éligibilité et modalités à valider.

## 4.2 Inventaire des 20 modules — priorités proposées

Convention harmonisée pour cette V1 : **MVP** = nécessaire au parcours autonome de démonstration/recette ; **V1+** = enrichissement après validation du socle ; **V2** = industrialisation qualité/cabinet. Les anciens labels P0/P1/P2 ne sont pas des décisions incompatibles : l'archivage minimal, les droits et la revue sont requis dès le MVP ; portail, circularisation complète, analyses avancées et qualité cabinet peuvent être enrichis ensuite.

| ID / module | Périmètre et critère d'acceptation synthétique | Lot |
|---|---|---|
| F01 Cabinet & utilisateurs | Rôles, équipes, habilitations par mission ; refus des actions non autorisées | MVP |
| F02 Clients & dossier permanent | Entités, RCCM/identifiants, structure, docs, historique ; reprise sélective N-1 | MVP |
| F03 Missions | Exercice, type, mandat, devise, équipe, statut et jalons | MVP |
| F04 Acceptation & maintien | Éthique, indépendance, conflits, lettre de mission, justification et approbation ; blocage si incomplet | MVP |
| F05 Connaissance de l'entité | Activité, gouvernance, environnement, processus, pièces et sources | MVP |
| F06 Matérialité | Base, taux justifié, seuil global/performance/tolérable, version et impact | MVP |
| F07 Risques & assertions | Évaluation et réponse, mapping aux comptes et procédures, contrôles de couverture | MVP |
| F08 Contrôle interne | Questionnaires versionnés, réponses et preuves, tests de procédures, conclusion humaine | MVP |
| F09 Planning & budget | Affectation et échéances ; saisie temps, coûts, honoraires, charge et écarts | MVP minimal / V1+ |
| F10 Import comptable | CSV/XLSX, mapping SYSCOHADA, validation, réconciliation, journal et original conservé | MVP |
| F11 Revue analytique | N/N-1, variations, ratios, seuils expliqués et anomalies | MVP |
| F12 Programmes de travail | Bibliothèque par cycle, adaptation aux risques, affectation, version | MVP |
| F13 Feuilles de travail | Tests, pièces, référence à la population, observations, conclusions, versions | MVP |
| F14 Échantillonnage | Tirage reproductible, population figée, sélection/écarts, méthode documentée | MVP simple / V1+ MUS, stratifié |
| F15 Circularisation | Demandes de confirmation, suivi, relances et justificatifs ; contrôle par auditeur | V1+ |
| F16 Data analytics | Tests déterministes, anomalies, paramètres et export ; bibliothèque extensible | MVP tests de base / V1+ avancé |
| F17 Supervision | Soumission, correction, visa indépendant, historique, interdiction auto-approbation | MVP |
| F18 Finalisation | Ajustements et anomalies non corrigées, synthèse, conclusion, rapport à valider | MVP |
| F19 Archivage | Verrouillage, journal, manifeste, export PDF/ZIP, restauration et reprise | MVP minimal / V1+ renforcé |
| F20 Qualité cabinet | Questions ISQM, revue qualité selon exigibilité, contrôle et indicateurs | V2 |

Transverses : portail client PBC (liste de pièces à obtenir) en V1+, notifications, paramètres locaux, modèles Word/PDF, assistance IA après sécurisation du socle ; LCB-FT (conformité séparée, données sensibles, décision humaine) à cadrer. Pas d'envoi de confirmation, de déclaration ou de rapport officiel automatique.

## 4.3 Règles métier non négociables proposées

1. Une mission ne change pas de phase sans contrôles de complétude adaptés et exceptions motivées.
2. L'auteur d'un travail ne peut pas viser son propre travail ; le superviseur peut demander correction mais doit conserver l'original.
3. Une preuve est référencée, datée, attribuée, versionnée et rattachée à la mission ; les résultats analytiques sont reproductibles.
4. Toute modification après revue réouvre les validations concernées. Une clôture doit rester contrôlable, y compris après synchronisation.
5. Opinion, décisions d'anomalies, rapport et signature demeurent la responsabilité de professionnels autorisés ; projet électronique distinct du rapport signé.
6. Modèles normatifs, calculs et paramètres sont versionnés par exercice/juridiction. Les dérogations documentées ne doivent pas masquer l'historique.
7. Le dossier complet reste exportable dans des formats ouverts, avec manifeste, source et dépendances.

## 4.4 Parcours de recette de référence (cas fictif)

- Créer une mission N à partir du dossier permanent ; documenter indépendance, risques et seuils.
- Importer une balance et un grand livre synthétiques ; faire apparaître une erreur de mapping ; corriger et rejouer en conservant les sources.
- Générer un programme lié aux risques, sélectionner un échantillon reproductible, joindre des justificatifs fictifs et créer une anomalie.
- Soumettre, refuser l'auto-validation, demander une correction puis viser par un second utilisateur.
- Réconcilier les ajustements à la balance ajustée, synthétiser anomalies corrigées/non corrigées, produire un projet de rapport argumenté.
- Clôturer/archiver, vérifier le manifeste, restaurer et produire un export structuré ; préparer une reprise N+1.
- Effectuer une partie hors connexion, simuler une coupure en synchronisation et un conflit concurrent, sans perdre les travaux.

# 5. Architecture desktop hybride (proposition de référence)

## 5.1 Évolution des propositions

Les premiers rapports proposaient React/Next.js + Spring Boot + PostgreSQL avec mode web dégradé. La discussion ultérieure a privilégié une application desktop autonome Tauri 2 (React/Vite) avec Rust et Python, puis un cloud facultatif. **V1 retient cette dernière comme architecture de référence à éprouver, pas comme choix définitivement approuvé.** Next.js peut rester une option pour le portail web. Electron, .NET/WPF, Avalonia, Qt et Flutter ont été évoqués ; aucun benchmark comparatif réel n'a été réalisé.

| Couche | Proposition / rôle |
|---|---|
| Desktop | Tauri 2 ; WebView du système ; Windows 64 bits en priorité |
| UI | React + TypeScript + Vite, Tailwind CSS, shadcn/ui (design original), TanStack Table/Virtual, ECharts |
| Natif | Rust : orchestration, opérations système, règles métier, stockage, sécurité et sync |
| Base locale | SQLite avec SQLCipher, migrations versionnées ; pas de synchronisation directe du fichier DB |
| Analyse | Python sidecar + Polars Lazy, DuckDB facultatif, SciPy si nécessaire ; exactitude décimale |
| Fichiers analytiques | Parquet, séparés du relationnel ; protection au repos et cache maîtrisé |
| Documents | ReportLab PDF, docxtpl DOCX, XlsxWriter XLSX, pypdf au besoin |
| Packaging | PyInstaller sidecar, NSIS/MSI à sélectionner, installation autonome du runtime ; Tauri capabilities restrictives |
| IPC | Processus externe lancé à la demande ; JSON sur stdin/stdout pour commandes, résultats limités et progression ; gros volumes via artefacts contrôlés |
| Serveur optionnel | Spring Boot / PostgreSQL / Flyway, stockage objet, HTTPS |

La cohabitation Rust/Python est une orientation proposée après l'intérêt explicite de l'utilisateur pour Polars et ReportLab. Rust reste responsable des frontières de confiance ; Python ne reçoit ni clés maîtresses ni accès arbitraire aux répertoires. PyO3 ou API FastAPI locale sont alternatives discutées, non préférées pour le POC. Éviter de lancer une JVM locale sur chaque poste. L'exécutable Python empaqueté devrait être signé/contrôlé et ne pas nécessiter d'installation Python séparée.

## 5.2 Flux desktop

```text
Interface React (tables virtualisées, vues et actions)
                    |
          commandes Tauri autorisées
                    |
Rust : règles locales | SQLCipher | journal | gestion fichiers
                    |
     IPC contrôlé : job_id, opération, paramètres, manifeste
                    |
Python sur demande : Polars / DuckDB / SciPy / ReportLab
                    |
Artefacts protégés : résultats / Parquet / PDF / DOCX / XLSX
                    |
         Rust valide, persiste et référence
```

Contrats d'opérations versionnés : type de job, id/projet/mission, paramètres, version moteur, état/progression, erreurs structurées, hash et taille des artefacts. Le sidecar ne doit jamais accepter une commande arbitraire ou une chaîne Python provenant de l'UI. Utiliser un répertoire de travail isolé, droits minimaux, quotas, annulation, timeouts et nettoyage ; limiter les données en clair et les logs. Valider chemins et en-têtes d'artefacts côté Rust. Aucun service HTTP local n'est nécessaire dans le design à tester.

## 5.3 Objectifs de performance (non mesurés)

| Indicateur | Cible ou estimation discutée (H) |
|---|---|
| Système | Windows 10/11 64 bits ; vérifier versions supportées et dépendances WebView2 |
| RAM machine | 4 Go minimum cible, 8 Go recommandés |
| RAM au repos | 80–180 Mo estimés ; objectif inférieur à 200 Mo |
| RAM normale | 150–350 Mo estimés ; ordre de grandeur cible 200–400 Mo |
| RAM analyse lourde | 400–1 500 Mo ou plus, variable ; risque critique sur 4 Go |
| Démarrage | Moins de 3 s, objectif à mesurer à froid et à chaud |
| Installateur Rust seul | 10–30 Mo estimés ; objectif initial < 50 Mo hors dépendances |
| Installateur hybride | 80–200 Mo estimés, hors dépendances système et données ; non vérifié |
| Grand livre | 100 k et 1 M lignes, puis stress 5 M ; mesurer temps/RAM/disque |
| Réseau | Zéro requis pour les fonctions métier Solo prévues |

Le volume d'installation hybride implique une concession par rapport au premier objectif « < 50 Mo ». Mesurer le processus complet, WebView, sidecar et éventuels enfants ; éviter de promettre une RAM ou un temps précis avant tests sur PC modestes. Mode économique : une tâche lourde à la fois, limiter threads, pagination/virtualisation, calculs Lazy/streaming quand supportés et partitionnement si nécessaire.

# 6. Moteur analytique et documentaire

## 6.1 Ingestion et gestion des données

Pipeline cible : fichier source → contrôle du format et métadonnées → mapping approuvé → normalisation (devise et décimales, date, journal, compte, pièce, débit/crédit, libellé, tiers) → validation structurelle, contrôles et réconciliation → dataset figé et versionné → exécution de tests → résultat et feuille de travail.

- Conserver le fichier source, l'empreinte, l'auteur de l'import, les paramètres et la version du mapping ; distinguer original, normalisé et ajusté.
- Ne pas convertir implicitement les montants en flottants binaires. Définir une convention de décimales ou d'entiers en unité minimale, arrondi et précision par devise ; traiter multi-devises et signes explicitement.
- L'équilibre débit/crédit est un contrôle arithmétique, pas une preuve d'exhaustivité, de réalité ou de conformité. Journaliser lignes rejetées, erreurs, anomalies et corrections du mapping ; éviter les imports silencieusement tronqués.
- Pour les grands livres : Parquet protégé, colonnes utiles et traitement par lots ; fichiers de 1 M ou 5 M lignes en CSV/Parquet plutôt qu'une feuille XLSX unique. Polars et DuckDB ne doivent pas dupliquer systématiquement les données en mémoire.
- React affiche uniquement agrégats et pages nécessaires. Trace complète : dataset/empreinte, version de test, paramètres, date, résultat, lien à la procédure et revue.

## 6.2 Bibliothèque de tests — proposition, à valider méthodologiquement

| Cycle / test | Entrées et résultat attendu |
|---|---|
| Intégrité et réconciliation | Totaux de contrôle à la source, débit/crédit, soldes par compte, période et équilibre ; différences chiffrées |
| Journaux et doublons | Clés exactes et règles paramétrées, écritures déséquilibrées, ruptures de séquence, dates hors exercice |
| Ventes et achats | Doublons factures, avoirs atypiques, cut-off, paiements multiples/fractionnés ; exceptions motivées |
| Trésorerie | GL et relevés ; rapprochements déterministes, écarts et cas non rapprochés |
| Personnel | Doublons éventuels de salariés et de comptes bancaires ; accès restreint, fausses alertes possibles |
| Immobilisations | Recalcul amortissements, acquisitions/cessions atypiques ; règles et bases versionnées |
| Stocks | Quantités négatives, rotation lente, dépréciations ; dépend des données disponibles |
| Créances & dettes | Balance âgée et provisions, retards ; échéances vérifiées |
| Fiscalité | Contrôles de cohérence TVA ; paramètres nationaux validés et versions |
| Analytique | Variations N/N-1, ratios, stratification et valeurs aberrantes |
| Statistique | Benford lorsque applicable, simple aléatoire, systématique, MUS et attributs selon méthodologie |

Ces tests constituent des indicateurs et des procédures d'aide, pas des accusations de fraude ni des conclusions d'audit autonomes. Un test reproductible a une population figée, des critères d'inclusion/exclusion, paramètres, version de l'algorithme et résultats contrôlés. Un tirage aléatoire inclut graine/algorithme, taille et méthode justifiées, échantillon et traitement des exceptions. Pour MUS et extrapolation, obtenir une validation CAC/statistique plutôt que d'inventer des formules.

## 6.3 Génération documentaire

| Document | Outils candidats |
|---|---|
| Lettre de mission, affirmation, circularisation | docxtpl + ReportLab |
| Notes de préparation, planification, revue analytique | ReportLab |
| Feuille de travail, résultats de tests, synthèse d'anomalies | ReportLab + XlsxWriter |
| Rapport général et rapport spécial CAC | docxtpl / ReportLab, projets à valider |
| États SYSCOHADA et tableaux de correspondance | ReportLab / XlsxWriter, méthode confirmée |
| Dossier consolidé, archive et inventaire | ReportLab / pypdf / ZIP + manifeste |

Modèles versionnés par cabinet/juridiction et exercice, personnalisation de logo/en-tête, champs typés, données sources et paramètres identifiables. Un projet généré ne doit pas être présenté comme signé. Conserver le document final et ses versions ; validation humaine obligatoire. Droits de reproduction des textes et modèles à vérifier avant leur distribution.

# 7. Architecture cloud local-first

## 7.1 Trois éditions, un noyau local

| Édition technique (P) | Fonctionnement |
|---|---|
| AuditOS Solo | Desktop autonome, stockage et sauvegarde locaux, pas de serveur obligatoire. |
| AuditOS Cloud | Desktop + serveur central distant. Copies locales limitées aux missions autorisées, sync différée, supervision centralisée ; portail web/client optionnel. |
| AuditOS On-premise / Cabinet | Même serveur installé sur infrastructure du cabinet. Sync LAN et option réseau privé/VPN pour accès externe. |

Les termes « Cabinet » technique et commercial ont varié au cours des échanges ; figer ultérieurement les noms, droits et sièges. Un VPN est une option réseau, pas le mécanisme local-first. SaaS classique concentre les calculs côté serveur et exige souvent une connexion ; AuditOS exécuterait les tâches sur le poste et synchroniserait données structurées et artefacts. Le cloud ne doit pas conditionner l'exécution du métier local déjà autorisé.

```text
POSTE A : auditeur                POSTE B : superviseur
React/Tauri/Rust + Python          React/Tauri/Rust + Python
SQLCipher + objets locaux          SQLCipher + objets locaux
Outbox / curseur de sync           Outbox / curseur de sync
          |                                  |
          +-------- HTTPS chiffré -----------+
                             |
          Caddy / reverse proxy / authentification
                             |
                 API Spring Boot modulaire
  identité | habilitations | missions | sync | revue | archive
             |                              |
       PostgreSQL + Flyway          stockage objet S3 compatible
       journal et changements        Parquet / pièces / rapports
             |                              |
              sauvegardes et restauration vérifiées
                             |
                 portail web facultatif (ultérieur)
```

Server : monolithe modulaire Spring Boot/Java, Spring Security, PostgreSQL, Flyway, Caddy, stockage objet S3/MinIO ou équivalent, Docker Compose, métriques/logs sans données métier sensibles, OpenTelemetry si pertinent. Pas de Kafka, Kubernetes ni microservices au départ. Vérifier licences, maintenance et support des composants avant engagement.

Responsabilités : le poste assure UX, travaux, imports, analyses et rapports locaux ; le serveur contrôle accès, versions, transitions critiques, signatures/validations centralisées, distribution des événements, objets, backups et administration. Le serveur ne doit pas faire confiance à la seule validation locale ou à des identifiants fournis par l'UI. Si le portail web doit exécuter Polars/ReportLab, prévoir des workers séparés avec les mêmes contrats et versions, pas un prérequis pour l'offre desktop.

## 7.2 Données et modèle relationnel

Entités proposées : CABINET, USER, DEVICE, MEMBERSHIP/ROLE, CLIENT, ENGAGEMENT, TASK, MATERIALITY, RISK, ASSERTION, PROCEDURE, WORKING_PAPER, DATASET, SAMPLE, EVIDENCE, FINDING, ADJUSTMENT, REVIEW, REPORT, ARCHIVE, DOCUMENT, TEMPLATE, AUDIT_EVENT, SYNC_EVENT. Un client appartient au cabinet ; une mission concerne un client/exercice. Risques, procédures et pièces sont liés avec tables d'association. Les identifiants UUID sont créables hors connexion, avec cabinet_id et mission_id selon périmètre, version, auteur, état, dates, et tombstone pour suppressions autorisées.

Exemple schématique (non migration de production) :

```sql
CREATE TABLE working_papers (
  id TEXT PRIMARY KEY,
  cabinet_id TEXT NOT NULL,
  mission_id TEXT NOT NULL,
  title TEXT NOT NULL,
  conclusion TEXT,
  status TEXT NOT NULL,
  version INTEGER NOT NULL,
  created_by TEXT NOT NULL,
  updated_by TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  deleted_at TEXT
);
CREATE TABLE sync_outbox (
  event_id TEXT PRIMARY KEY,
  entity_type TEXT NOT NULL,
  entity_id TEXT NOT NULL,
  operation TEXT NOT NULL,
  base_version INTEGER,
  payload TEXT NOT NULL,
  created_at TEXT NOT NULL,
  sync_status TEXT NOT NULL,
  retry_count INTEGER DEFAULT 0
);
```

Les vraies migrations doivent ajouter contraintes, clés étrangères cohérentes, tenant scoping, index, schémas typés, authorisation et transitions. Le temps local n'est pas une autorité absolue : conserver date d'événement client et date/ordre d'acceptation serveur distincts. Les versions serveur ne sont pas des compteurs librement choisis par un poste.

## 7.3 Synchronisation : protocole proposé

**Transactional Outbox + Change Log + Optimistic Locking**. Le modèle de données doit prévoir la sync dès le début, et son POC doit précéder la réalisation des 20 modules. Pas de réplication du fichier SQLite par OneDrive, Dropbox ou VPN. Pas de Last Write Wins sur conclusions, montants ou preuves.

1. Bootstrap : le poste authentifié obtient missions et données autorisées, version de schéma, paramètres, droit offline et curseur.
2. Modification offline : persister modification locale et outbox dans une transaction atomique ; enregistrer UUID d'événement, entité et version de base, payload, dépendances, auteur/appareil, état.
3. Push par lot, après reconnexion : utiliser authentification, idempotency key/event_id, retries bornés et backoff. Serveur vérifie cabinet, mission, rôle, droit courant, version de base, cohérence, transitions et références.
4. Serveur : transaction avec version incrémentée, log de changement et accusé durable. Une requête rejouée reçoit le même résultat sans modification supplémentaire ; détecter un UUID réutilisé avec payload différent.
5. Pull : lire les changements autorisés depuis un curseur opaque ordonné côté serveur ; appliquer transactionnellement localement ; ne confirmer le curseur qu'après persistance. Les changements de droits nécessitent une réconciliation et un nouveau bootstrap si requis.
6. Conflit : si version de base obsolète ou action interdite, conserver brouillon et motif, suspendre les dépendances, proposer résolution par autorité métier ; jamais de perte silencieuse.
7. Afficher états « local », « en attente », « confirmé serveur », « conflit », « refusé » ; les validations finales sont provisoires tant qu'elles ne sont pas confirmées.

Exemple de contrat initial à spécifier formellement :

```json
{
  "event_id": "uuid",
  "entity_type": "WORKING_PAPER",
  "entity_id": "uuid",
  "operation": "UPDATE",
  "base_version": 4,
  "payload": {"conclusion": "Projet modifié"},
  "device_id": "uuid",
  "schema_version": 1
}
```

Ce n'est pas un schéma définitif. L'identité et le tenant doivent être établis par le serveur à partir des droits authentifiés. Les données canoniques, les brouillons locaux, les erreurs de synchronisation et l'audit trail sont distincts. Prévoir compatibilité ascendante des contrats, migrations de DB, réinitialisation d'un poste sans perte de brouillons et opérations de reprise.

## 7.4 Conflit concret et séquence de revue

Exemple : deux collaborateurs disposent d'une feuille V4, provision 10 M FCFA. A saisit 12 M hors ligne ; B saisit 15 M. A synchronise, le serveur confirme V5 = 12 M. B envoie une modification de base V4 : conflit, pas écrasement. Le chef de mission choisit ou rédige une V6 motivée ; les deux propositions et le motif sont conservés. Une feuille soumise à revue peut être verrouillée logiquement, mais un poste déconnecté peut détenir un brouillon ancien : le serveur reste autorité de l'état collaboratif.

```text
Auditeur local      Rust / outbox       Serveur             Superviseur
  Modifier V4  -->  persister V4+draft
  (offline)         en file durable
  Reconnexion  -->  PUSH base V4  -->   vérifier / commit V5
                    <-- ACK V5  <--
                    PULL curseur -->    changer log  -->    récupérer V5
  Soumettre    -->  PUSH revue    -->   règles + statut -->  revue
                    PULL correction <-  demande revue  <--  corriger / viser
```

En cas de crash après commit mais avant ACK, rejouer l'événement idempotent. En cas de parent manquant, suspendre la dépendance. Pour éviter des cycles de sync et des doublons, séparer modifications locales des changements reçus. Tester l'ordre et la convergence sur deux postes et les mêmes données de référence.

## 7.5 Transfert des documents et datasets

| Donnée | Mode proposé |
|---|---|
| Clients, risques, questionnaires, tâches, feuilles, conclusions | JSON différentiel/versionné, lots d'événements |
| Balance et grand livre | Artefact Parquet versionné, source conservée, transfert binaire |
| Pièces, documents, rapports | Objet binaire, référence dans métadonnées |
| Résultats analytiques | JSON agrégé ou objet Parquet selon taille |

Flux : hash de l'artefact validé → autorisation d'upload liée au dossier → transfert chiffré avec reprise → validation de hash/taille au serveur → publication des métadonnées → téléchargement à la demande par poste autorisé. Autorisation toujours vérifiée avant de répondre « déjà présent » ; déduplication limitée à un périmètre de confiance pour éviter de révéler l'existence de fichiers inter-cabinets. Prévoir gestion des uploads orphelins, manifestes/versions, quotas, retries, cache et invalidation. Ne jamais exposer la base PostgreSQL ou les buckets directement aux postes.

## 7.6 API cible (proposition)

| Opération | Endpoint indicatif |
|---|---|
| Authentifier / renouveler accès | POST /api/auth/login, mécanisme final à spécifier |
| Missions accessibles | GET /api/missions/assigned |
| Initialiser le poste | GET /api/sync/bootstrap |
| Push événements | POST /api/sync/push |
| Pull changements | GET /api/sync/pull (curseur) |
| Résoudre conflit | POST /api/sync/conflicts/resolve |
| Upload / téléchargement | POST /api/files/upload, GET /api/files/download |
| Statut | GET /api/sync/status |

Les noms ne sont pas figés. Produire contrats JSON Schema/OpenAPI, erreurs, autorisations, idempotence, limites et versions avant développement. Préférer un dispositif d'authentification standard évalué (p. ex. OIDC) plutôt que d'inventer une authentification : décision ouverte.

# 8. Sécurité, confidentialité et gouvernance

Les dossiers d'audit sont hautement sensibles. Ce chapitre contient des **exigences de conception proposées**, pas une attestation de sécurité ou un avis juridique. À faire examiner avant production. Le fonctionnement cloud facultatif n'est pas synonyme de sécurité automatique.

| Domaine | Exigence proposée / validation nécessaire |
|---|---|
| Accès | Authentification initiale forte, MFA, rôles et objet/mission ; accès client limité aux demandes ; contrôles côté serveur et desktop |
| Autorisation offline | Enregistrement du poste, autorisation signée de durée limitée, périmètre des dossiers, renouvellement ; exemple 7 jours, réglage à décider |
| Chiffrement local | SQLCipher, objets et Parquet protégés séparément ; clefs via mécanismes OS (DPAPI/Credential Manager sous Windows à étudier) |
| Clés | Génération aléatoire, rotation, sauvegarde/recovery, séparation par cabinet ; clés non codées en dur ; stratégies de récupération à valider |
| Transit | HTTPS/TLS, certificat validé ; VPN facultatif et accès strictement limité |
| Synchronisation | Vérification des droits actuels, versions et états ; refus journalisé ; aucune identité/autorisation tenant dictée par l'UI |
| Fichiers | Validation formats, limites et analyse de contenu ; pièce originale conservée, hash, métadonnées, protection des fichiers temporaires et exports |
| Audit trail | Journal append-only protégé, auteur/date/versions/motif ; preuve d'intégrité vérifiable ; hash seul ne garantit pas l'immutabilité |
| Clôture | Verrou logique, contrôles de couverture et visas, réouverture contrôlée ; en mode collaboratif confirmation serveur avant statut définitif |
| Sauvegarde | Chiffrement, versions, restauration testée, RPO/RTO à définir ; Solo exige sauvegarde et restauration autonomes |
| Publication et mises à jour | Signature des binaires/updates, contrôle d'intégrité des packages et sidecar, dépendances épinglées/inventoriées, procédure rollback |
| Observabilité | Logs minimisés, pas de données comptables ni secrets dans les traces ; accès opérateurs et support contrôlés |
| Réversibilité | Export compréhensible hors logiciel ; sauvegarde/restore, politique de rétention et destruction par juridiction à vérifier |
| Résidence / hébergement | Région, prestataires, sous-traitants, contrat, transferts, responsabilité, récupération en cas de résiliation ; cloud et on-premise à auditer |

Un collaborateur déconnecté ne peut pas recevoir une révocation instantanée. Une durée d'autorisation limitée, stockage chiffré et contrôles de poste réduisent ce risque mais ne garantissent pas la suppression d'une copie déjà exportée ni la protection d'un poste compromis/déverrouillé. Décider politique de réauthentification, purge locale, chiffrement de disque, contrôle de fichiers temporaires et usage des appareils. Le POC doit inclure droits expirés, retrait d'une mission et perte de poste (simulation).

## 8.1 Intelligence artificielle

L'IA est une fonction optionnelle, séparée du moteur financier déterministe. Premiers usages : suggestions de questionnaires/procédures, synthèses de pièces, rédaction de projets, explication des résultats, recherche contextualisée. RAG documentaire ou modèle local à étudier. Les sorties doivent être identifiées comme suggestions, sourcées lorsque possible, éditables et visées ; jamais d'opinion automatique ni signature, ni envoi d'un grand livre à un service tiers sans politique et autorisation adaptées.

Décisions ouvertes : fournisseur, modèle, coûts, latence, offline/local vs API, rétention, politique d'entraînement, résidence et contrat, masquage, autorisations de récupération et test des hallucinations. L'utilisateur n'a pas autorisé de dépense API. Un modèle local lourd n'est pas compatible par défaut avec la cible 4 Go.

## 8.2 Modèles cloud et coûts indicatifs

| Modèle (P) | Compromis |
|---|---|
| Multi-tenant mutualisé | API et DB partagées, isolation logique forte et tests inter-tenant ; coût moindre, blast radius supérieur |
| API mutualisée, bases séparées | Isolation des DB plus forte, exploitation/migrations par cabinet ; stockage et API restent à cloisonner |
| Single-tenant | Instance/application, base et stockage dédiés au cabinet ; charge d'exploitation supérieure ; déploiement on-premise facilité |

Recommandation explorée : dédié pour premiers cabinets sensibles, puis offre mutualisée si économie et sécurité validées. Le choix final dépend de résidence, SLA, compétences d'exploitation et prix. On-premise ne signifie pas « sans risque » : maintenance, sauvegarde, accès administrateur et restauration restent nécessaires.

Hypothèse de serveur pour 5–15 collaborateurs : 2–4 vCPU, 4–8 Go RAM, 100–200 Go stockage, Ubuntu Server, Docker Compose. Ancienne estimation 10–30 €/mois hors sauvegarde, **pas un devis ni un prix contemporain vérifié**. Exemple discuté 15 € serveur + 5 € backup ≈ 13 119 FCFA/cabinet/mois avec parité indicative 655,957 FCFA/€. Pour 10 cabinets à 85 000 FCFA/mois, CA 850 000 et infrastructure seule ≈ 131 191 FCFA, solde ≈ 718 809 avant tous autres coûts. Ne pas confondre avec la marge contributive de [M] (15 k FCFA coût variable incluant support). Les prix VPS, localisation, licences S3, backup, egress et croissance du stockage sont à vérifier au moment de décider. Ne pas acheter ni souscrire.

# 9. Organisation du projet et stratégie de développement

## 9.1 Monorepo envisagé

```text
auditos/
  apps/
    desktop/                 # React/Vite + src-tauri (Rust)
    web/                     # portail futur
    client-portal/           # éventuel découpage
  packages/
    ui/  design-system/      # composants et identité propres
    contracts/               # JSON Schema/OpenAPI, versions
  engines/python/
    ingestion/  analytics/  sampling/  reconciliation/
    reporting/  tests/
  server/spring-boot/
    identity/  cabinets/  engagements/  synchronization/
    documents/  supervision/  audit-trail/
  database/
    sqlite/  postgresql/     # migrations
  templates/
    ohada/  questionnaires/  reports/  letters/
  infrastructure/
    docker/  caddy/  backup/
  tests/
    integration/  synchronization/  security/  performance/
  docs/
    adr/  methodologie/  requirements/  decisions/
```

Cette structure réconcilie les arbres proposés précédemment ; le repo n'est pas attesté. Le dossier desktop contient src-tauri, pas une duplication à la racine. Contrats versionnés comme seule source partagée de formats, pas copie manuelle de modèles divergents. Règles critiques implémentées/contrôlées côté serveur et local avec jeux de tests communs ; choisir une stratégie de partage/test avant de dupliquer de la logique dans Rust et Java. Python analytique réutilisable côté serveur si nécessaire.

## 9.2 Roadmap technique, sans engagement de délai

La première étude évoquait M0–M2 cadrage, M2–M4 noyau, M4–M6 qualité, M6–M9 industrialisation. Cette estimation antérieure concernait une approche web et reste non validée. La priorité récente est de dé-risquer la synchronisation avant de développer tous les modules. Les sprints ci-dessous sont des étapes, pas des unités de temps fixées.

| Étape | Livrable / condition de passage |
|---|---|
| S0 — cadrage & POC local | Modèle mission minimal, Tauri/Rust/SQLCipher, packaging sidecar Python, Polars et ReportLab ; mesures Windows sur données fictives |
| S1 — sync minimale | Deux postes ou deux instances isolées, Spring Boot/PostgreSQL, outbox, push/pull, versions, deux droits de mission ; reprise après ACK perdu |
| S2 — résilience & sécurité | Coupures, conflit V4/V5, refus inter-tenant, retrait/expiration accès, migrations, sauvegarde et restauration ; aucune perte silencieuse |
| S3 — objets | Parquet/PDF/pièces chiffrées, manifestes, transferts interrompus et reprise, cache et quotas |
| S4 — gestion de mission | F01–F06, rôles, dossier permanent, acceptation et matérialité, validation par CAC |
| S5 — MVP bout en bout | F07–F19 minimal : risques, import, tests, échantillons, pièces, revue, finalisation et archive ; recette sur cas fictif puis pilotes autorisés |
| S6 — V1+ | Portail PBC, budget complet, circularisation, tests avancés et modèles, sync et support industrialisés |
| S7 — V2 | Qualité cabinet ISQM, localisation juridictionnelle, éventuel cloud/web enrichi ; IA après politiques et tests |

Les étapes peuvent se chevaucher en conception, mais les risques majeurs (sync, confidentialité, précision comptable, validation méthode) sont des portes de décision. L'ordre final dépend du POC et du choix Solo vs collaboration. L'IA n'est pas le chemin critique du MVP de preuve.

## 9.3 Protocole de POC prioritaire

POC limité : écran original simple, une mission fictive, un jeu SYSCOHADA synthétique (100 k, 1 M puis 5 M lignes), quelques pièces fictives, dix tests d'audit déterministes, échantillon simple reproductible, PDF professionnel et un endpoint push/pull. Aucun fichier client réel. Deux environnements distincts, une cible Windows 4 Go/8 Go si disponible et un serveur local de test (pas de VPS acheté).

| Test | Critère proposé (à confirmer) |
|---|---|
| Installation et offline | Installation autonome sur Windows propre ; traitement et rapport sans réseau ni Python installé séparément |
| Performance | Profil temps froid/chaud, RAM pic de tous les processus, CPU/disque/temps par volume et taille installateur ; résultats enregistrés, pas de chiffres inventés |
| Exactitude | Jeu golden : sommes, doublons, anomalies injectées, arrondis et échantillon comparés à une référence indépendante |
| Import invalide | Rapport d'erreurs explicite, pas de dataset silencieusement partiel, sources intactes |
| Outbox | Coupure avant/après commit, répétition et crash ; aucun événement dupliqué, aucun brouillon perdu |
| Conflit | V4/V5 concurrente ; proposition refusée conservée, résolution motivée |
| Réconciliation | Deux postes convergent sur changements autorisés, vérification des dépendances cascade vers revue |
| Contrôle accès | Refus d'accès inter-cabinet/inter-mission et d'auto-visa ; expiration hors ligne et révocation à reconnexion |
| Objets | Upload interrompu/repris, empreinte validée, aucun objet accessible à un tiers |
| Restauration | Export et sauvegarde restaurés, manifeste de pièces et liens vérifiés |
| Documents | Projet PDF et DOCX produits avec données référencées et mentions « projet » ; contrôles de mise en page |
| Distribution | Version et empreinte du sidecar, update/rollback évalué ; documenter limites de poste et dépendances |

Livrables futurs : sources, installateur, jeu synthétique reproductible, scripts de benchmark, résultats bruts, rapports, schémas/contrats, ADR, liste d'échecs et recommandation go/no-go. **Aucun POC n'a été exécuté dans la présente consolidation.** Ne pas prétendre à un succès de performance ou à une application existante.

# 10. Registre des décisions (ADR préliminaires)

Un ADR est un enregistrement de décision architecturale. Les seules validations explicites concernent l'objet de l'étude et la production du présent document ; le reste est exprimé comme intérêt ou proposition. Les ADR proposés deviennent « Accepté » uniquement après confirmation explicite ou décision autorisée documentée.

| ID | Sujet / orientation | État V1 / suite |
|---|---|---|
| U01 | Projet nommé AuditOS, audit financier et CAC Afrique francophone/OHADA | U — exprimé dans les demandes |
| U02 | Investiguer CAGESI et autres éditeurs sur preuves publiques ; aucune sollicitation/dépense | U — contrainte des recherches réalisées ; demander autorisation pour outrepasser |
| U03 | Explorer desktop peu gourmand, Polars et ReportLab, architecture cloud local-first | U — intérêt explicite ; pas validation définitive |
| ADR-01 | Desktop Windows local-first + Tauri/React/Rust | P — POC vs WPF/Electron ou alternative |
| ADR-02 | Python sidecar à la demande (Polars/ReportLab), IPC sans HTTP | P — tests packaging, performances, isolation |
| ADR-03 | SQLite/SQLCipher + objets protégés, Parquet | P — gestion des clés/cache/backup et licences |
| ADR-04 | Spring Boot/PostgreSQL/Flyway, stockage objet | P — POC sync et déploiement |
| ADR-05 | Outbox + change log + optimistic locking, pas Last Write Wins | P — conflits, idempotence, contrats et convergence |
| ADR-06 | Séparer données transactionnelles et gros artefacts | P — transferts, empreintes, cache, budgets disque |
| ADR-07 | Single-tenant initial optionnel, mutualisation ultérieure ; on-premise | P — modèle à décider après sécurité/coûts |
| ADR-08 | Revue humaine, moteur déterministe, IA optionnelle | P — confirmer règles, responsabilité et politique IA |
| ADR-09 | Monolithe modulaire avant microservices | P — documenter frontières, éviter complexité prématurée |
| ADR-10 | Risques synchronisation, métier, sécurité testés avant modules massifs | P — définir seuils POC et décision de passage |
| ADR-11 | Formats ouverts, archives, reprise N-1, réversibilité | P — tests d'export/restauration et exigences locales |

# 11. Questions ouvertes et prochaines décisions

| Priorité | Question à résoudre | Livrable attendu |
|---|---|---|
| Critique | Qui fournit et valide le contenu métier CAC (méthodes, questionnaires, rapports, calculs, risques et exceptions) ? | Comité/experts autorisés ; référentiel et droits de reproduction |
| Critique | Quel périmètre exact du POC et du MVP (Solo seulement ou Cloud minimal dès la recette) ? | Scénario fictif accepté, critères de sortie et exclusions |
| Critique | Quels formats de balances/grands livres seront supportés et quelles règles décimales/devises ? | Corpus synthétique et mapping validé |
| Critique | Quelles données peuvent être hors ligne, durée et révocation, reprise d'appareil, sauvegarde de clés ? | Modèle de menace, politiques d'accès, test de perte/récupération |
| Critique | Comment faire respecter la revue/signature/clôture et éviter divergence des règles Rust/Java ? | Machine d'états, contrats et suites golden |
| Haute | Quel modèle d'hébergement, localisation des données, sous-traitants et licences ? | Choix single-tenant/multi-tenant/on-premise, coût, SLA et DPA |
| Haute | Quel logiciel et outillage de distribution Windows, signature des binaires, mises à jour offline ? | ADR et benchmark vérifié |
| Haute | Quelles exigences ISA/OHADA et nationales/sectorielles, conservation, protection des données et LCB-FT ? | Avis professionnels/juridictionnels ; paramétrage validé |
| Haute | Quels tests de synchronisation, conflit et charge font foi ? | Contrats, protocole et seuils d'acceptation |
| Haute | Quels prix, licence perpétuelle ou abonnement, sièges, formation et support ? | Validation commerciale et simulation actualisée |
| Moyenne | Quels modèles IA en local ou en API, avec quelles garanties et coûts ? | Politique optionnelle, évaluation et approbation |
| Moyenne | Quelle identité visuelle et expériences FR/EN, accessibilité, portail et rapports personnalisés ? | Design system original, prototypes de parcours |
| Moyenne | Quelles preuves concurrentielles manquent (clients, architecture, tarifs, docs complètes) ? | Diligence documentaire ciblée et distinctions de preuve |

Le premier travail utile est de faire valider le cadrage du POC et obtenir un référentiel métier réduit (périmètre du cas fictif, résultats attendus) avant génération de code. Le budget, les personnes, l'échéance et la disponibilité d'une VM ou d'un PC Windows ne sont pas documentés. Aucune connexion à GitHub, hébergeur ou compte externe ne doit être présumée.

# 12. Sources et limites de consolidation

Sources primaires du projet — conserver les deux rapports avec ce V1 :

- **[M] Étude de marché, 23 pages, 21/12/2026 :** [AuditOS_Etude_Marche_Afrique_Francophone_2026.pdf](https://chatgpt.com/library?file_id=libfile_fde3_f-d97678e731288191a0fdb0304c6fa0ed_4fe84708ce288191a21a32ff3c38e9ac&account_id=personal). Pp. 4–6 recensement et TAM ; 7–14 profils et matrice ; 15–18 réglementation et stratégie ; 19–20 annexe de cabinets ; 21–23 bibliographie complète.
- **[B] Benchmark CAGESI, 20 pages, 21/12/2026 :** [AuditOS_Benchmark_Fonctionnel_CAGESI_2026.pdf](https://chatgpt.com/library?file_id=libfile_fde3_f-6f8852d8ee748191baddc68779102280_4fe84708ce288191a21a32ff3c38e9ac&account_id=personal). Pp. 3–5 catalogue/trajectoire ; 6–10 captures ; 11–14 transcriptions ; 15–17 comparaison et preuves manquantes ; 18–20 recommandations et liens.
- **[C] Discussions AuditOS :** messages sur les logiciels internationaux, le workflow en 20 modules, desktop Tauri/Rust, hybridation Python/Polars/ReportLab, cloud local-first, sync, sécurité et reprise du contexte. Synthèse consolidée au 22/12/2026. Pas de validation formelle de stack.

Sélection de liens documentaires déjà cités dans les échanges et rapports (non réinterrogés pour V1) :

- [HOLOS](https://maasconsulting.com.cm/produits/holos) · [Africa Audit Suite](https://africaauditsuite.app/) · [CAGESI YouTube](https://www.youtube.com/@CagesiCabinet/videos) · [RDAP .app](https://pubapi.registry.google/rdap/domain/africaauditsuite.app).
- [Auditis](https://auditis.businessmindml.com/) · [EGOUEXPERT](https://bakertilly.cm/services/productions-logiciels.html) · [Auditsoft OHADA](https://www.ohada.com/actualite/6670/logiciel-audit-legal-ohada.html) · [Caseware Audit Cloud](https://www.caseware.fr/auditfrance-cloud/).
- [Caseware Working Papers](https://www.caseware.com/products/working-papers/) · [RevisAudit](https://www.revisaudit.fr/) · [Inflo](https://inflo.com/) · [TeamMate Analytics](https://www.wolterskluwer.com/en/solutions/teammate/teammate-analytics/features) · [CCH Audit Automation](https://www.wolterskluwer.com/en-gb/solutions/cch-central/cch-audit-automation).
- [Règlement OHADA 01/CM/2017 (source du rapport)](https://www.ohada.com/actualite/3567/reglement-n-01-cm-2017-portant-harmonisation-des-pratiques-des-professionnels-de-la-comptabilite-et-de-laudit-dans-les-pays-membres-de-lohada.html).
- [Documentation Lovable](https://docs.lovable.dev/introduction/faq).

Ce document consolide sans répéter une recherche actuelle. Il ne doit pas être cité comme preuve indépendante supplémentaire de [M] ou [B]. Ne pas extrapoler les revendications, dates, architectures ou montants à de nouvelles périodes sans vérification. Les rapports sources restent inchangés. Les objectifs de performance, prix, roadmap et critères proposés sont indicatifs. Le découpage prioritaire des 20 modules, les contrats de sync et la sélection des ADR sont une harmonisation proposée, non une approbation utilisateur.

# 13. Prompt de reprise (ChatGPT ou Codex)

Tu reprends AuditOS, projet original de logiciel d'audit financier et de commissariat aux comptes pour l'Afrique francophone, priorité OHADA et Cameroun. Lis **AuditOS_Master_Reference_V1.md** intégralement avant d'agir. Si disponibles, consulte aussi **AuditOS_Etude_Marche_Afrique_Francophone_2026.pdf** et **AuditOS_Benchmark_Fonctionnel_CAGESI_2026.pdf** pour les preuves et sources. Le PDF Master est la version de lecture ; le Markdown Master est la base de contexte opérationnelle.

Distingue explicitement U (demandes exprimées), F/V/T/D/I (preuves de niveaux différents), P (propositions), H (hypothèses) et O (questions ouvertes). Aucune validation définitive du stack, des performances, des prix, du calendrier, de la conformité ou du modèle d'hébergement ne doit être inférée. Ne pas inventer de données, sources, clients, résultats de tests, états du dépôt ou décisions passées.

Architecture proposée à éprouver : desktop Windows local-first avec Tauri 2, React/TypeScript/Vite, Rust, SQLite/SQLCipher et stockage d'objets protégés ; Python sidecar à la demande pour Polars, éventuellement DuckDB/SciPy, ReportLab, docxtpl et XlsxWriter ; Parquet pour datasets. Serveur optionnel Spring Boot/PostgreSQL/Flyway/stockage objet, HTTPS, synchronisation Transactional Outbox + Change Log + Optimistic Locking, conflits explicites et événements idempotents, pas de copie de SQLite entre postes. Cible Solo autonome, Cloud collaboratif et déploiement on-premise possible ; choix encore à tester.

Le noyau fonctionnel est le dossier de mission CAC : indépendance, connaissance de l'entité, matérialité, risques/assertions, import/réconciliation des données, tests et échantillons reproductibles, feuilles et pièces, observations/ajustements, revue indépendante, synthèse, opinion humaine, rapports et archivage exportable. Les calculs sont déterministes ; l'IA optionnelle n'est jamais signataire ni source autonome d'opinion. Les modèles et règles métier nécessitent validation CAC et juridique.

Commence par :

1. Résumer l'état du projet, les documents réellement disponibles et les décisions ouvertes les plus critiques. Vérifier l'environnement et les fichiers réellement présents si l'on demande une implémentation ; ne pas présumer d'un dépôt.
2. Proposer un plan d'action borné répondant à ma demande actuelle. Si je demande le POC, utiliser exclusivement des données fictives, commencer par le parcours minimal et la synchronisation de deux postes, établir les critères d'acceptation et des tests vérifiables avant les 20 modules.
3. Maintenir un registre ADR et un journal des décisions ; signaler explicitement les modifications au Master. Toute évolution significative doit être soumise à validation ou clairement identifiée en tant que proposition.
4. Si des vérifications officielles/actuelles sont nécessaires (documents, SDK, normes, prix), rechercher les sources publiques, les dater et signaler les limites.
5. Aucun contact, aucun accès authentifié à un concurrent, aucun scan, aucune dépense, aucun déploiement externe ou utilisation de données clients réelles sans autorisation distincte. Ne pas copier d'interfaces ou contenus propriétaires.

Ne lance pas un développement massif automatiquement. Attends la demande précise du nouveau chat ; aide-moi à décider ou à construire l'étape suivante avec des livrables vérifiables et des limites honnêtes.

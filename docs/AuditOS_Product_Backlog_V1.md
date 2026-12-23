# AuditOS — Product Backlog V1
**23 décembre 2026 | Proposition de plan de réalisation | Responsable produit : Alex Liyouck**

## 1. Mode d'emploi
Ce backlog préserve les identifiants des 40 fonctions MVP du catalogue/mapping (29 socle, 11 analytics), et les 30 pages MVP de l'inventaire. Une fonction donne lieu à une story de niveau épique, éventuellement découpable en stories enfants sans renuméroter la source. Les variantes minimales restent soumises à validation par Alex et expert métier. Statut initial de toutes les stories : **À faire** ; les prototypes sont des références, pas du code production validé. Priorité P0 = gate technique/sécurité ; P1 = MVP Standard ; P2 = sectoriel/Cloud ultérieur. Toute story a un acteur, besoin, preuve d'acceptation et dépendance. Les IDs BL-* sont nouveaux ; F/A/G/S/X/B/R/I restent sources.

Références : Catalogue fonctionnel et études de cas V1, Mapping UI/UX V1, UI Screen Inventory V1, Master Reference V1, UX/UI Foundation V2, Data Import Mapping V1 ; Roadmap et Data Model compagnons V1. Pas de nouvelles fonctionnalités déguisées en source approuvée.

## 2. Stories techniques (hors comptage des 40)
| ID | Gate | Story / acteur | Critères d'acceptation | Dépendances |
|---|---|---|---|---|
| BL-T01 P0 | M0 | Dev : boot et build Windows autonome | Démarrage en environnement propre, offline, version et empreinte artefact ; échec explicite si sidecar indisponible | — |
| BL-T02 P0 | M0 | Dev : IPC contrôlé Rust/Python | Contrat versionné, job_id, progression, annulation, timeout, erreur, sandbox accès fichier ; aucun secret loggé | T01 |
| BL-T03 P0 | M0 | Dev : exactitude et séries synthétiques | Générateur déterministe 100k, 1M, 5M ; sommes indépendantes, RAM/CPU/temps enregistrés sans inventer | T02 |
| BL-T04 P0 | M0 | Dev : POC sync deux postes | Outbox transactionnelle, replay ACK perdu, conflit concurrent conservé, aucun écrasement silencieux | T01 |
| BL-T05 P0 | M0/M1 | Dev : migrations et CI | BDD neuve et upgrade testés ; lint/build/test, secret scan ; rollback ou restauration documentée | T01 |
| BL-T06 P1 | M1 | Auditeur : lancement et onboarding | Logo/splash définitif validé, données cabinet, choix mode AVANT création administrateur Cloud ; local sans identifiant/mot de passe distant | T01 |
| BL-T07 P1 | M1 | Auditeur : UI cohérente | Thèmes V2 Clair/Sombre/Système ; dropdown, sidebar cachée/rétablie persistante, aucun liseré latéral de couleur, clavier et 1366×768 | T06 |
| BL-T08 P0 | M1/M2 | Admin : droits de pack | Standard seulement SYSCOHADA ; Enterprise choisit pack à création de mission, modèle/dashboard spécifique ; tentative commande interdite refusée même sans UI | T05, X02 |
| BL-T09 P1 | M7 | PO : recette intégrale | Cas CAS01 fictif de la création à archive/restauration et reprise N+1 ; rapport et validation humaine | 40 stories |
| BL-T10 P0 | M7/M10 | QA : distribution | Tests Windows réels, checksums, mises à jour/rollback, backup, aucune vulnérabilité critique ouverte | T01, T05 |

## 3. Les 40 stories MVP — par ordre de réalisation
La colonne « critère » est le test métier minimum mesurable ; tester aussi refus, erreurs, redémarrage, deux thèmes et droits. PG identifie la surface principale ou de validation, non la seule surface contributrice. F23 est distinct de F18. La bibliothèque des modèles via PG-009/PG-016/PG-026 est minimale ; la page /modeles (non MVP historique) reste V1+ sauf arbitrage explicite.

| ID source | Gate | En tant que… je veux… | Critère d'acceptation (Given/When/Then condensé) | Pages | Dépendance |
|---|---|---|---|---|---|
| S01 | M0/M1 | Auditeur : travailler en Desktop autonome | Réseau coupé, ouvrir mission, saisir, relancer ; données intactes, aucun besoin de serveur | PG-074 | T01 |
| X04 | M0/M1 | Admin : protéger fichiers et secrets | Copie DB/objets protégée illisible sans clé ; secret absent logs/UI ; verrouillage et procédure récupération testés | PG-076 | T01 |
| X05 | M0/M1 | Superviseur : suivre intégrité | Mutation et preuve produisent événement attribué ; altération de manifeste détectée, pas d'édition historique par UI | PG-077 | X04 |
| X09 | M0/M1 | Admin : sauvegarder/restaurer | Restaurer archive sur dossier isolé ; comparer empreintes, références et version de schéma | PG-078 | X04 |
| X01 | M1 | Admin : authentifier l'acteur | Desktop session locale identifiée et verrou ; Cloud connexion/authentification ; session expirée refusée. SSO institutionnel complet reporté à arbitrage | PG-002,075 | T06 |
| X02 | M1/M2 | Admin : limiter cabinet/mission/rôle | Changement forcé d'ID hors périmètre retourne refus moteur/API ; rôle en lecture seule ne peut écrire | PG-075 | X01 |
| X07 | M1/M3 | Auditeur : contrôler fichiers/exports | Fichier invalide ou trop volumineux refusé proprement ; chemin traversal bloqué ; export autorisé journalisé et cellules CSV sûres | PG-076,013,026 | X02 |
| F01 | M1/M2 | Admin : configurer cabinet/équipe | Cabinet et acteurs persistés ; affectation/désactivation ; impossible désactiver dernier admin actif | PG-003 | X02 |
| F02 | M2 | Auditeur : référencer clients | Créer client et dossier permanent, ajouter pièce versionnée, récupérer N-1, filtrer sans fuite autre cabinet | PG-004 | F01 |
| F03 | M2 | Chef : créer mission | Exercice, mandat, entité, devise, pack et équipe valides ; doublon refusé ; retour liste et réouverture | PG-005,007 | F02,T08 |
| F04 | M2 | Associé : accepter ou maintenir | Checklist indépendance, conflit et motif renseignés ; blocage entrée phase active sans décision autorisée | PG-008 | F03,X02 |
| F09 | M2 | Chef : planifier | Jalons, responsables, échéances visibles ; MVP budget minimal estimé, saisie temps/coûts détaillés V1+ | PG-012 | F03 |
| A01 | M3 | Auditeur : importer fichiers | CSV BOM/quotes/encodage, XLSX feuille choisie ; en-tête ligne 3 détectable et modifiable ; source hash préservé | PG-013 | X07 |
| A02 | M3 | Auditeur : normaliser données | Mapping requis, champs uniques, montant D/C ou signé, comptes texte, décimales exactes ; correction/exclusion motivée et revalidation | PG-013 | A01 |
| F10 | M3 | Auditeur : intégrer GL/balance | Assistant sept étapes, profils compatibles réutilisables, contrôles et rapprochement avec justification ; commit atomique version et exports | PG-013,030 | A01,A02,A05 |
| A03 | M3 | Auditeur : explorer population | Filtre/tri/pagination, agrégats exacts sur jeu golden, drill-down source et export conforme au filtre ; pas chargement intégral UI | PG-028 | A02 |
| A04 | M3 | Auditeur : vérifier intégrité | Détecter invalides, champs requis, double sens, mouvements incohérents ; comparer exceptions injectées, aucune suppression silencieuse | PG-029 | A02 |
| A05 | M3 | Auditeur : rapprocher balance/GL | Mouvements par compte/période comparables ; écarts D/C et net exacts ; balance absente = non rapproché ; distinguer ouverture/mouvements/clôture | PG-030 | A02 |
| A06 | M3 | Auditeur : identifier doublons | Exact & candidats proches, paramètres documentés et seuils ; cas vrais/faux positifs ; conserver décisions et valeurs originales | PG-029 | A02 |
| A07 | M3 | Auditeur : détecter ruptures de séquence | Regrouper journal/série/période, lister trous et doublons ; justifier ruptures légitimes | PG-029 | A02 |
| A08 | M3 | Auditeur : analyser dates/cut-off | Dates invalides, hors période/atypiques, critères explicites ; sélectionner cas golden et conserver provenance | PG-029 | A02 |
| A10 | M3 | Auditeur : analyser Benford | Fréquences et méthode documentées, éligibilité/exclusions explicites ; ne pas présenter anomalie statistique comme fraude | PG-029 | A02 |
| A14 | M3 | Auditeur : rapprocher relevé/GL | Montants exacts et fenêtre dates configurée ; candidats/confirmés distincts ; un-à-plusieurs/plusieurs-à-un avec contrôle des sommes ; opérations non appariées conservées | PG-030 | A02,A05 |
| A22 | M3 | Auditeur : rejouer un test | Population immuable, version règle, paramètres et hash ; résultat reproductible ou écart de version explicite | PG-027,029 | A03 |
| F16 | M3 | Auditeur : utiliser analytics intégrés | Lancer job depuis mission, suivre/annuler ; rattacher anomalies et résultat à feuille ; aucun faux résultat en cas d'échec | PG-027,029 | A22 |
| F11 | M3/M4 | Auditeur : revue analytique | N et N-1 comparables, variations absolues/relatives, dénominateur zéro géré, seuil motivé et commentaire | PG-014 | F10,A03 |
| G01 | M4 | Méthodologue : versionner référentiel SYSCOHADA | Source licite, date/édition, juridiction, version et approbation ; plan disponible sans réseau | PG-061 | X05 |
| G02 | M4 | Méthodologue : proposer méthode CAC | Bibliothèque versionnée, procédures originales, citation/source et licence ; contenu non approuvé marqué projet, pas de certification | PG-061 | X05 |
| F05 | M4 | Auditeur : connaître entité | Renseigner activités/processus/gouvernance, joindre preuve ; états incomplets visibles | PG-009 | F03 |
| F06 | M4 | Chef : fixer matérialité | Base, taux, justification et version ; calcul exact vérifié ; changement signale travaux dépendants ; pas de seuil normatif présumé | PG-010 | F05,F10 |
| F07 | M4 | Auditeur : documenter risques/assertions | Créer risques, lier comptes/assertions et procédures M:N ; score paramétré, validation humaine ; couverture ≠ suffisance | PG-011 | F05,F06,G02 |
| F08 | M4 | Auditeur : évaluer contrôle interne | Questionnaire versionné, réponse et preuve, conception/efficacité distinctes ; « testé » impossible sans conclusion | PG-011 | F07 |
| F12 | M4 | Chef : générer un programme | Instancier procédures du pack/version, adapter/justifier, assigner et signaler risque sans réponse | PG-015 | F07,F08,G02 |
| F13 | M5 | Auditeur : documenter feuille | Objectif/méthode/population, liens risques/procédures, preuves et conclusion ; version sauvegardée, soumission impossible sans dossier minimal | PG-016 | F12,X05 |
| F14 | M5 | Auditeur : sélectionner échantillon | Population figée, seed, méthode et paramètres ; même tirage reproduit ; exclusions justifiées | PG-017 | A22,F13 |
| F17 | M5 | Superviseur : revoir indépendamment | Auteur distinct du réviseur ; retour motivé, nouvelle version, visa lié à version et réouverture si changement | PG-019 | F13,X02 |
| X06 | M5/M6 | Associé : verrouiller mission | Clôture interdit édition, réouverture autorisée et motivée ; révise les visas dépendants ; aucun auto-visa | PG-019,021 | F17 |
| F18 | M6 | Associé : finaliser | Ajustements distincts de balance source, anomalie corrigée/non corrigée, synthèse et opinion saisie par professionnel, validation explicite | PG-020 | F17,F06,F10 |
| F23 | M6 | Auditeur : produire projets de rapports | Template approuvé/versionné, champs obligatoires, PDF/DOCX lisibles, mention projet, références et auteur ; pas d'envoi/signature automatique | PG-026 | F18,G02 |
| F19 | M6 | Associé : archiver et reprendre | Clôture avec contrôles, manifeste/ZIP vérifiable et export ouvert, restauration et reprise sélective N+1 sans modifier N | PG-021 | X06,X09,F23 |

## 4. Les 30 pages de référence (contrôle de couverture)
Routes extraites de l'inventaire ; préfixe contextuel /m/:missionId abrégé en « M/ » dans le tableau. Les modales/drawers/wizards ne sont pas des pages supplémentaires. Le wizard import est hébergé par PG-013. PG-002 affiche configuration locale/choix espace sans imposer de compte Cloud en Desktop.
| ID | Route | Gate |
|---|---|---|
| PG-001 | / | M1 |
| PG-002 | /connexion | M1 |
| PG-003 | /admin/equipe | M1/M2 |
| PG-004 | /clients | M2 |
| PG-005 | /missions | M2 |
| PG-007 | /m/:missionId | M2 |
| PG-008 | M/acceptation | M2 |
| PG-009 | M/entite | M4 |
| PG-010 | M/materialite | M4 |
| PG-011 | M/risques | M4 |
| PG-012 | M/planning | M2 |
| PG-013 | M/donnees | M3 |
| PG-014 | M/revue-analytique | M3/M4 |
| PG-015 | M/programme | M4 |
| PG-016 | M/travaux | M5 |
| PG-017 | M/echantillons | M5 |
| PG-019 | M/revue | M5 |
| PG-020 | M/finalisation | M6 |
| PG-021 | M/archives | M6 |
| PG-026 | M/rapports | M6 |
| PG-027 | M/analytics | M3 |
| PG-028 | M/donnees/:datasetId/explorer | M3 |
| PG-029 | M/analytics/comptable | M3 |
| PG-030 | M/analytics/rapprochements | M3 |
| PG-061 | /referentiels | M4 |
| PG-074 | /admin/deploiement | M0/M1 |
| PG-075 | /admin/securite/acces | M1 |
| PG-076 | /admin/securite/politiques | M1 |
| PG-077 | /admin/securite/journal | M1 |
| PG-078 | /admin/securite/sauvegarde | M1 |
Sources : inventaire agrège 6 modales, 8 drawers, 9 assistants et 27 composants MVP ; leurs sous-stories seront ajoutées au moment du wireframe de leur lot, sans dupliquer les IDs.

## 5. Enterprise : epics sectoriels P2 (proposés, non exhaustifs)
Ne pas faire passer l'ensemble des 86 fonctions sectorielles au MVP. Chaque epic doit être reliée au détail Bxx/Ixx du catalogue et validée avant implémentation ; les routes sont issues de l'arborescence existante. Les formules et seuils réglementaires ne sont pas fournis dans ce backlog.
| Epic | Gate | Story | Acceptation minimale |
|---|---|---|---|
| BL-B01 | M8 | Charger B données crédits, garanties, échéanciers | Schémas versionnés, mapping par format, références client/contrat, erreurs et exclusions tracées |
| BL-B02 | M8 | Crédits/garanties et impayés | Balance test golden, échéancier comparé aux encaissements, garanties expirées, rapprochement GL ; approbation expert |
| BL-B03 | M8 | Dépôts, revenus, engagements | Périmètre date/devise et produits, totaux GL indépendants, écarts par compte/dossier |
| BL-B04 | M8 | Opérations/rapprochements bancaires | Transactions et correspondances inspectables, contrôles d'intégrité reproductibles, lien feuille |
| BL-B05 | M8 | Agences et contrôle conformité | Catalogue original validé, échantillons et preuves, aucune conclusion conformité automatique |
| BL-B06 | M8 | Dashboard et rapports Banking | KPI définis/versionnés, drill-down, pack sélectionné au niveau mission et test RBAC |
| BL-I01 | M9 | Charger contrats, primes, sinistres, réassurance | Schémas et identifiants de référence documentés, import multi-sources et intégrité |
| BL-I02 | M9 | Contrats/primes/distribution | Exhaustivité, cut-off, primes impayées, rapprochement GL et tests indépendants |
| BL-I03 | M9 | Sinistres/recours | Dossiers, règlements, doublons et anomalies expliqués, rapprochement technique |
| BL-I04 | M9 | Provisions et réassurance | Formules approuvées/versionnées, comparaison états et écarts, expertise actuarielle si nécessaire |
| BL-I05 | M9 | Placements/solvabilité | Données, valorisations et contrôles de périmètre ; ratios uniquement validés par expert |
| BL-I06 | M9 | Dashboard et rapports Insurance | KPI/version, drill-down, procédures spécifiques et projets de rapports |
| BL-E01 | M10 | Associer Standard/Banking/Insurance | Mission pack figé/versionné, édition et autorisations vérifiées côté moteur, régression Standard ; pilote professionnel |
Prudentiel/ALM, stress, réglementaire approfondi, IT audit, migration, audit continu, audit interne et connecteurs directs relèvent de lots futurs ; décomposer après arbitrage. Aucun questionnaire, modèle ou contenu propriétaire concurrent repris sans autorisation.

## 6. Cloud (P0 POC, P2 industrialisation)
| ID | Gate | Story | Acceptation |
|---|---|---|---|
| BL-C01 | C0 | Répliquer événements | ACK perdu et répétition ne dupliquent rien ; rollback transactionnel, conflit V4/V5 |
| BL-C02 | C1 | Authentifier et isoler cabinets | Droits par rôle + mission, révocation et expiration contrôlées, refus cross-tenant |
| BL-C03 | C2 | Transférer pièces/Parquet | Transfert interrompu/repris, hash final, aucun accès non autorisé |
| BL-C04 | C3 | Collaborer et arbitrer conflits | Deux collaborateurs isolés, versions et approbation indépendante, résolution motivée |
| BL-C05 | C4 | Exploiter et restaurer | Sauvegarde, restauration, journal, mise à jour/rollback, test coupure |
| BL-C06 | C5 | Piloter Cloud | Sécurité et hébergement approuvés ; aucune donnée réelle en test sans autorisation distincte |

## 7. Definition of Ready / Done
Ready : source et ID, acteur, résultat, périmètre et dépendances, champs et règles validés, wireframe approuvé si UI, jeu fictif et test d'acceptation ; décisions normatives explicites.
Done : build/lint/test réellement exécutés ; tests happy path, erreur, refus, crash/reprise si pertinent ; migration et export compatibles ; preuve/source/version auditables ; assistance/accessibilité, thèmes et sidebar testés ; notes/limites ; revue PR + PO ; validation méthodologique si calcul/rapport. Pas de story déclarée terminée simplement parce qu'un écran s'affiche. Aucun défaut critique ouvert. Toute exception est enregistrée, datée, motivée et approuvée.

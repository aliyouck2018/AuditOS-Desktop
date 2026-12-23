# AuditOS — Methodology Foundation V1
**M4.0 | Standard SYSCOHADA | 1.0.0-rc.1 | 23 décembre 2026 | candidat à la validation métier**

## 1. Objectif et périmètre
Construire un référentiel original, réutilisable, versionné et transportable avant l'intégration M4 de l'évaluation des risques et de la planification. Audit financier général des entités relevant du SYSCOHADA ; ni programme réglementaire exhaustif, ni manuel certifié, ni substitut à l'appréciation de l'auditeur.

Traçabilité roadmap : G01/G02 (gouvernance des packs/référentiels), F05/F06/F07/F08/F12 (risques, contrôle interne, planification, questionnaires), F11 (analyses, future comparaison N/N-1), F13 (travaux d'audit M5). Mapping UI/UX et roadmap historique inchangés. Ce lot ne crée aucune mission, migration SQLCipher, endpoint IPC ni droit utilisateur.

| Sous-lot | Livrable | État |
|---|---|---|
| M4.0.1 | Registre de sources et règles d'usage | candidat |
| M4.0.2 | Modèle logique et identifiants | candidat |
| M4.0.3 | Huit catalogues français | généré |
| M4.0.4 | Relations M:N et intégrité | contrôles structurels réussis |
| M4.0.5 | Mapping indicatif de préfixes SYSCOHADA | à revoir par expert |
| M4.0.6 | Capacités M3 et tests futurs | catalogue, sans intégration |
| M4.0.7 | Explorateur HTML local et exports | réalisé |
| M4.0.8 | Revue indépendante et validation PO/métier | **en attente** |

## 2. Contenu exact
17 cycles ; 12 assertions (six transactions/informations et six soldes/informations) ; 255 risques dont 44 globaux au niveau des états financiers et 211 au niveau assertion ; 306 contrôles (255 primaires, 51 complémentaires) ; 561 questions ; 510 procédures ; 48 tests (12 fiches reliées aux capacités M3 et 36 conceptions non implémentées) ; 68 feuilles de travail. Les questions sont construites à partir des contrôles et de preuves concrètes ; les procédures de contrôle reprennent une structure conditionnelle commune pour ne pas imposer une stratégie de recours aux contrôles.

Chaque risque bénéficie d'au moins un contrôle attendu, deux procédures proposées et une feuille de travail. Les assertions sont reliées seulement aux risques à ce niveau, jamais forcées pour les risques globaux. Les contrôles complémentaires sont des suggestions ; aucune procédure spécifique de fonctionnement distincte n'est fournie pour chacun d'eux : si recours prévu, documenter le test adapté. Aucun score, seuil, conclusion, statut d'anomalie ou opinion prédéterminé. Aucun résultat fictif présenté comme réel.

## 3. Origine, normes et applicabilité
Les textes sont rédigés pour AuditOS. sources.json référence les documents consultés ou repérés, leur usage et limites. Manuel IAASB 2026 et ISA 315 révisée 2019 : repères conceptuels ; références ISA par cycle thématiques, non renvois précis à un paragraphe vérifié. Manuel 2025 : comparaison temporelle. ISA 240 et ISA 570 révisées applicables aux périodes débutant le 15 décembre 2026 ou après, selon adoption locale et application anticipée pertinente ; les projets ISA 330/500/520 ne sont pas définitifs. AUDCIF et règlement OHADA d'harmonisation : repères régionaux. Vérifier juridiction, mission, début d'exercice et exigences locales avant adoption. Taux fiscaux, seuils et conditions fiscales/sociales non codés. IFAC PME et COSO : orientation seulement. PackAUDIT : benchmark public ; aucun contenu propriétaire reproduit ; pas de guide ONECCA accessible utilisé. Aucun droit de redistribution des documents externes présumé ; liens uniquement.

## 4. Contrat de données proposé
Canonique : manifest.json + huit tables JSON (tableaux d'objets). schema_version=1, pack_id=STD, pack_version=1.0.0-rc.1, review_status=candidate_unreviewed. ID chaîne stable initiale. Préserver identité, attribuer les nouveaux ID sans réutilisation, ne pas renuméroter ni modifier une version distribuée. Le générateur de cette RC utilise les positions initiales : ne jamais réordonner ni insérer au milieu des fichiers PSV pour une prochaine version ; passer aux identifiants explicites lors de la gestion éditoriale future. cycle_id désigne domaine principal ; liens inter-cycles si justifiés. FK internes au pack. Clé versionnée future en mission : (pack_id, pack_version, entity_id).

| Table | Champs métier / relations |
|---|---|
| cycles | id, title, scope, isa_topics, source_ids |
| assertions | id, title, scope, definition, source_ids |
| risks | id, cycle_id, title, scope, assertion_ids[], account_prefixes[], isa_topics[], source_ids[], assessment |
| controls | id, cycle_id, title, risk_ids[], expected_evidence, kind |
| questions | id, cycle_id, title, control_ids[], response_options[], evidence, requires_comment |
| procedures | id, cycle_id, title, risk_ids[], control_ids[], kind, expected_evidence, method, condition |
| tests | id, cycle_id, title, risk_ids[], status, engine_action nullable, inputs, logic, limitation, engine_rule nullable, source_ids[], interpretation |
| workpapers | id, cycle_id, title, risk_ids[], procedure_ids[], specific_fields[], common_fields[], status |

relations.json / relations.csv : from_id, relation, to_id. Générées depuis les FK canoniques, pas seconde source maître. Pour account_prefix, to_id est un préfixe textuel, non ID de catalogue. Rapprochement indicatif. Codes à un chiffre = classes, deux chiffres = familles ; contrôler le plan effectivement utilisé, les mappings et le référentiel officiel. Classe 9 : usage à vérifier (engagements/analytique). CSV UTF-8 BOM, point-virgule, listes JSON et guillemets. Sources dans manifest, consultables par parcours UI. 

## 5. Intégration future M4 à valider (non réalisée)
- Importer un pack approuvé dans une transaction : version, empreintes, schéma, droits et intégrité. Rejeter relations orphelines et doublons. Un pack ne modifie pas les missions existantes.
- Séparer catalogue immuable et copie de mission versionnée ; préserver source et adaptations du cabinet, motif, auteur, horodatage. Rôles préparateur/réviseur distincts, contrôle Rust du domaine, scoping cabinet/mission/licence. Aucune auto-validation.
- Création de mission : filtrer selon pack autorisé, choisir cycles d'après connaissance de l'entité, confirmer comptes réels après import, évaluer risques inhérents et contrôles, sélectionner les réponses et documenter la stratégie. Les fiches ne sont pas obligatoires ; ajout de risques spécifiques dans la mission sans modification du pack publié.
- Après M3 : conserver dataset/version/empreinte, méthode, périmètre, paramètres, ID du traitement et résultats immuables. Les résultats sont des indicateurs/preuves à apprécier, pas des tests automatiquement validés. Les 36 modèles futurs ne sont pas exécutables. Comparaison N/N-1 à développer et à appliquer sur populations comparables.
- M5 : lier procédures, feuilles, preuves et anomalies ; revue et invalidation des visas lors d'un changement pertinent.
- Enterprise : Banking et Insurance avec manifests distincts, référentiels sectoriels applicables et revue spécialiste. Aucune norme prudentielle ou taux supposé.

## 6. Construction
Dans methodology/standard-v1, exécuter python build.py (bibliothèque standard Python). Générer depuis fichiers PSV, sources.json et explorer.html. Le script vérifie comptes, liens, couverture et séparation des états. Exports dans generated/. Régénérer dans deux répertoires et comparer octets / SHA-256. Explorateur autonome local : recherche, cycle, type, pagination, fiches liées, exports filtrés, thèmes clair/sombre/système, menu repliable. Ni internet ni transfert de données requis. Sources externes ouvertes uniquement sur action utilisateur.

## 7. Revue avant M4.1
1. Revue professionnelle du corpus et des références précises ; notamment normes révisées, obligations nationales, pertinence assertions, correspondances de comptes, lacunes et chevauchements.
2. Échantillon proposé à Dot : cinq risques au moins par cycle GOU/SI/CLT/VEN/STK/TRE/FIS/PRO/CON et risques globaux ; vérifier réponse, pièce, contrôle secondaire, liens transversaux. Vérification exhaustive des FK et capacités M3 contre code et comportement.
3. Examiner les 48 tests, limites des 12 capacités et entrées manquantes pour les 36 modèles. Indicateur non équivalent à preuve définitive.
4. Validation PO et expert habilité, corrections versionnées, publication candidate suivante ou 1.0 approuvée ; ensuite seulement M4.1.

## 8. Décision d'architecture candidate
Données séparées, générateur sans dépendance et exports interopérables, plutôt que contenu codé en dur dans React/Rust. Avantages : auditabilité, hors ligne, séparation version/mission, extensibilité ; inconvénients : gouvernance éditoriale et validation humaine, registre sources à maintenir, migrations futures. Une RC ne doit pas être injectée silencieusement dans une mission. Le dossier methodology est provisoire ; intégration approuvée sous packs/standard envisageable selon AGENTS.md, via décision documentée. Aucune modification des fichiers de référence, schéma ou composants de production. CI ni compilation Windows déclenchées.

## 9. Recette technique exécutée
- Python : python -m unittest test_catalogue -v — 6/6 (intégrité, doublon ID, FK orpheline, assertion globale interdite, fausse capacité moteur, couverture manquante).
- Génération répétée : python build.py puis python build.py /tmp/auditos-m4-repeat ; diff -qr des répertoires de sortie sans différence.
- Playwright/Chromium headless Linux, viewport 1366 × 768, fichier local sans serveur : 8 compteurs, filtre cycle, recherche, ouverture de fiches, relations bidirectionnelles, navigation arrière, téléchargements CSV/JSON, état vide, pagination, 12/36 capacités, repli/restauration menu avec persistance, thème clair/sombre/système ; zéro erreur JavaScript. Le script est fourni (Playwright et navigateur disponibles dans l'environnement de test, non nécessaires à l'usage).
- L'interface a été inspectée en clair/sombre. Les thèmes reprennent les couleurs UX/UI V2 ; le logo vectoriel du projet est intégré. 
- Les tests couvrent la structure et le prototype, pas la validité professionnelle des textes, ni l'intégration M4, ni la recette native Windows.

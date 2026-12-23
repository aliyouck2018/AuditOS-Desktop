# M3.8 — Stabilisation du Data Import Engine

23 décembre 2026 — AuditOS Desktop · F10, A01–A08, A10, A14, A22, F16 partiel, PG-013/027/029/030.
Base auditée par Dot : dcc6882252986e9c3c2f4125f8357198693bd936.
Mandat PO : terminer les lots restants M3, y compris M3.8, sans nouvelle compilation Windows.
**Livraison de développement pour réaudit ; pas de validation définitive M3 ni de GO production.**

## 1. Six observations de Dot

| Défaut reproduit | Correctif | Preuve |
|---|---|---|
| P1 — rapprochement avec sa propre source | Refus d'un CSV de même SHA-256 même renommé ; pour XLSX, identité SHA + feuille physique (chemin de relation), pas nom libre ; deux feuilles distinctes admises | m38_same_source_and_empty_population_refused, m38_same_xlsx_different_sheet_and_alias |
| P1 — soldes absents assimilés à zéro | Ouverture/clôture absentes conservées comme absentes ; pont non évalué lorsque données incomplètes, pas de concordance de soldes fictive | m38_missing_balance_is_not_zero |
| P1 — expansion des chaînes XLSX | Limites ZIP 64 Mio, partie XML 8 Mio, nombre de nœuds, matérialisation cumulée 32 Mio (charge estimée incluant slots et métadonnées), colonnes/cellules bornées, refus contrôlé | m38_xlsx_shared_expansion_refused ; préserve fichier/feuilles valides |
| P2 — annotation sur mauvais traitement | Brouillon isolé/réinitialisé par traitement et dataset | scénario Chromium M3.8 |
| P2 — population vide | Refus explicite ANALYSIS_EMPTY_POPULATION au lieu d'un succès sans observation | m38_same_source_and_empty_population_refused |
| P2 — libellés de sens français minuscules | Normalisation des variantes D/C, débit/crédit, casse et accents précomposés/décomposés | m38_unicode_directions |

L'atténuation XLSX est un garde-fou borné, non un parseur SAX complet : le DOM d'une partie XML reste construit sous plafond ; le plafond de 32 Mio représente les cellules retenues et non une garantie RSS totale. Les XLSX volumineux doivent être exportés en CSV. L'objectif de lecture XLSX entièrement progressive reste ouvert.

## 2. Critères fonctionnels et techniques ajoutés

- Assistant sept étapes : le rapprochement GL/balance est prévisualisable à l'étape 6, avec mapping séparé, référence d'origine, périmètre et totaux ; commit transactionnel conjoint GL + référence + résultat si sélectionné. Le GL seul reste possible avec justification du report. La comparaison est recalculée au commit, plutôt que de faire confiance à l'aperçu. Le résultat est immuable et rejouable.
- Profil de mapping : export JSON portable versionné auditos.mapping.v1, réimport avec contrôle des en-têtes et validation moteur avant engagement. Profils sans données d'écritures. Export CSV normalisé par pages, compte filtré, neutralisation des formules tableur ; original conservé et récupérable séparément avec SHA-256.
- CSV GL : ingestion par blocs 512 Kio en staging SQLCipher, plafond 512 Mio / 5 millions de lignes, enregistrement par lots ; source originale immuable conservée en blocs chiffrés avec empreinte SHA-256 globale ; provenance physique, montants entiers exacts, agrégats i128. Taille record max 1 Mio, cellule 131 072 octets, 128 colonnes. Commit atomique : données, version, référence éventuelle, hash, provenance et événements ; pas de dataset publié en cas de rejet. Nettoyage staging abandonné au redémarrage ; pas de reprise persistante d'un upload interrompu.
- Tâches Rust : contrôle coopératif de progression, annulation et délai max 30 minutes avant finalisation ; barrière de commit empêche les courses entre annulation et validation. Rejet et rollback testés pendant insertion. Tauri : worker bloquant déporté, registre par ID, commandes status/cancel, indicateur et bouton UI. Progression en compteurs de travail, pourcentage de transfert seulement. Recette native nécessaire.
- Rapprochements et analytics : calculs GL par flux SQL, population canonique hashée, agrégation et échantillons bornés plutôt que matérialisation de millions d'écritures. Si cardinalité analytique dépasse le budget estimé, erreur explicite ; jamais de résultat tronqué présenté complet. Nouvelle règle calcul v2 ; anciens résultats v1 conservés et consultables, replay v1 non disponible. Pas de réécriture des preuves antérieures.
- Migration SQLCipher 5 : ajout du staging/stockage source par chunks et immuabilité ; conserve les imports BLOB v3/v4 et la capacité de lecture historique.

## 3. Vérifications

Linux, fixtures synthétiques exclusivement ; pas de compilation Windows / GitHub Actions. Résultats de l'exécution de recette du 23 décembre :
- Tests Rust business : 36/36, zéro échec, 2 benchmarks ignorés par défaut (exécutable debug compilé lors du développement M3.8, réexécuté). Tests Foundation : 7/7, zéro échec. Nouveau test de sendabilité du service ; cela ne valide pas l'IPC Tauri.
- Frontend : npm --prefix apps/desktop run test, 3/3 ; npm --prefix apps/desktop run build : réussi. Avertissement Vite sur directives use client de lucide-react. La recette utilise les dépendances locales disponibles.
- Chromium → adaptateur de test → LocalService Rust → SQLCipher : recette M3.8 réexécutée avec succès (pilote Rust issu du développement précédant le dernier ajout d’export normalisé), notamment profil portable, précommit et isolation brouillon ; zéro erreur JavaScript. Ne valide ni IPC Tauri natif ni WebView2.
- Python/Polars : 9/9 réexécutés lors de la recette finale ; outil indépendant, pas inclus dans le chemin d'import Rust livré.

Reproduction depuis ce dépôt :
```sh
cargo test --locked --manifest-path crates/foundation/Cargo.toml
cargo test --locked --manifest-path crates/business/Cargo.toml
npm --prefix apps/desktop ci
npm --prefix apps/desktop run test
npm --prefix apps/desktop run build
# Chromium : README, avec AUDITOS_TEST_M3=1.
# Oracle indépendant : pip install -r python/analytics/requirements-m3.txt
python -m unittest discover -s tests -p 'test_m3*.py' -v
# Moteur réel, répéter avec 100000, 1000000, 5000000
AUDITOS_BENCH_ROWS=5000000 cargo test --locked --manifest-path crates/business/Cargo.toml tests::m38_stream_benchmark -- --ignored --exact --nocapture
```

## 4. Benchmark intégration CSV → SQLCipher → analytics

Fixture répétitive deux comptes, équilibrée, valeurs exactes ; génération et transferts par blocs dans le test Rust, analyse, commit chiffré et analytics v2. Contrôles du nombre d'écritures, agrégat exact, lecture paginée, SHA d'origine, compte de groupes de doublons. Temps Linux/debug ponctuels, non prédiction de Windows ni de populations à haute diversité. RSS max observé par échantillonnage Linux du processus entier, pas garantie de consommation maximale. Les tests peuvent se chevaucher avec d'autres recettes ; pas un banc de performance isolé.

| Lignes | Transfert | Analyse | Commit | Analytics | Total test | Pic RSS échantillonné | Statut |
|---:|---:|---:|---:|---:|---:|---:|---|
| 100 000 | 0,200 s | 1,324 s | 5,201 s | 1,683 s | 8,74 s | 48 704 Kio | PASS |
| 1 000 000 | 1,182 s | 10,019 s | 59,735 s | 13,658 s | 86,47 s | 48 644 Kio | PASS |
| 5 000 000 | 6,380 s | 51,825 s | 260,728 s | 69,719 s | 398,48 s | 49 232 Kio | PASS |

Les trois tests sont passés, avec exactitude des agrégats et population. Le temps total inclut notamment la vérification de l’original et de la pagination, non comptées dans les quatre sous-mesures. Le stockage SQLite chiffré, ses index et journaux demandent du disque : le fichier métier temporaire du test 5M a été observé à environ 2,3 Gio avant la fin du traitement. Prévoir de l’espace libre pour le staging, les transactions et les sauvegardes ; une faible RSS ne signifie pas un faible espace disque.

## 5. Écarts résiduels et gate

- Pas de parsing XLSX intégralement progressif, ni de capacité 5M pour XLSX ; références balance et banque plafonnées à 16 Mio, rapprochement bancaire au périmètre 5 000 opérations de chaque côté. N:N automatique non livré ; comptabilisation d'un candidat distincte de confirmation.
- Registre d'anomalies : compteurs et extraits, pas registre serveur exhaustif de chaque anomalie avec résolution manuelle/exclusions. Corrections doivent être effectuées sur une nouvelle source traçable ; pas de suppression silencieuse. Ruptures de séquences heuristiques, doublons de références non conclusifs. N/N-1 (F11 partagé M3/M4) non livré. Export normalisé/original par pages côté moteur, assemblage Blob côté navigateur encore potentiellement gourmand.
- Les jobs sont coopératifs, pas une orchestration persistante avec reprise du job après crash. SQLCipher préserve les commits déjà finalisés. La recette de concurrence Tauri native, packaging Windows, trace de progression sur poste utilisateur et tests haute diversité restent à faire.
- Migration v5 ascendante : sauvegarde cohérente profil + base avant migration ; rollback en restaurant l'ensemble antérieur, jamais ouverture de la base v5 par ancien moteur. Références historiques non modifiées.
- Demander à Dot un réaudit du commit M3.8, y compris les cas P1/P2, annulation transactionnelle, profils, précommit, migrations et volumétrie. Ne pas déclarer M3 validé tant que les limites restantes n'ont pas été arbitrées. M4 reste conditionné au GO PO et au calendrier Windows convenu M1/M4/M6/M7.

# M3 — Lot 1 (A01/A02/A04, début F10) : moteur CSV autonome
23 décembre 2026. Autorisation PO : faire le correctif M2 puis passer M3. Ce lot n'est pas la recette finale M3. AuditOS v0.3.0 reste le code desktop ; v0.4.0 cible M3 complet. Aucun nouveau build Windows ni CI.

## Implémenté
- Moteur Python isolé, bibliothèque standard (pas de dépendance additionnelle). Stream d'entrée de confiance, copie temporaire et empreinte SHA-256 sur octets d'origine, lecture CSV stricte. CSV UTF-8/BOM ou CP1252 explicitement choisi ; séparateurs point-virgule, virgule, tabulation, pipe ; lignes logiques d'en-tête 1 à 50. Respect du quoting et des champs multilignes, provenance par n° d'enregistrement et ligne physique de fin.
- Mapping positionnel (y compris noms de colonnes dupliqués), colonnes distinctes : compte, date, débit, crédit, libellé facultatif. Compte conservé en texte (zéros initiaux). Format de date et séparateur décimal explicites, échelle 0/2/3 ; débits/crédits entiers en unité mineure Python sans float, pas d'arrondi implicite. Hors période, date impossible, montant ambigu/négatif, double sens, zéro, précision excessive et largeur incorrecte signalés. Les erreurs bloquent ; les compteurs ne masquent pas les lignes invalides.
- Prévisualisation limitée à 25 lignes, exemples d'anomalies à 100 + compteurs exhaustifs, annulation coopérative ; file size 1 Gio, 5M lignes, 256 colonnes, 1 Mio caractères par record. Totaux exacts sur lignes valides, statut bloqué si erreurs/déséquilibre/vide. Si équilibré et sans erreur, statut `validated_unreconciled` : jamais un rapprochement GL/balance ni une autorisation de commit.
- 8 tests de fixtures : header ligne 3, BOM, champs multilignes, empreinte, compte texte, montants exacts, 6 anomalies injectées, déséquilibre, encodage, mapping invalide, annulation, bornes d'aperçu. `python -m unittest discover -s tests -p test_m3_import_engine.py -v` : 8/8.

## Benchmark réellement exécuté — Linux, Python 3.12.16
Source synthétique équilibrée, 2 comptes, montant 12345, lignes très étroites ; hash, copie temporaire, parsing, transformations et agrégats débit/crédit ; PAS l'intégration SQLCipher ni XLSX ni Polars. Pic RSS processus (ru_maxrss Linux en KiB), cumulatif.
| Lignes | Octets | Durée | RSS KiB | Résultat |
|---:|---:|---:|---:|---|
| 100 000 | 2 300 025 | 1,353 s | 14 464 | 0 erreur, totaux 617 250 000 / 617 250 000 |
| 1 000 000 | 23 000 025 | 13,258 s | 14 844 | 0 erreur, totaux 6 172 500 000 / 6 172 500 000 |
Reproduction : `python -m python.analytics.benchmark_import --rows 100000 1000000`. 5M à requalifier avec données plus réalistes et stockage chiffré.

## Limites et lots suivants
L'actuel core est test-only, non raccordé à Tauri ; copie temporaire privée NON chiffrée (fixtures seulement), pas de conservation de la source/ligne à long terme. Aucune donnée réelle. Ne pas utiliser comme import production. Pour l'intégration, Rust doit autoriser mission/pack, fournir staging chiffré, contrat de job et provenance immuable ; jamais de chemins arbitraires ni clé maîtresse au sidecar. Les profils réutilisables, export, modèle SQLCipher, journaux transformations et registres détaillés ne sont pas encore développés. Il reste :
1. A01/A02 : XLSX feuille sélectionnée, extraction des décimales exactes sans float, détection d'en-tête, formats montant signé et montant + sens, profils mapping + corrections explicites.
2. F10/A03/A04 : pipeline des sept étapes du wireframe existant, stockage original chiffré et hash, versions dataset atomiques, exploration SQL paginée, registre anomalies exhaustif et transformations traçables, jobs progress/cancel/timeout.
3. A05/A14 : rapprochements GL/balance sur périmètre comparable, rapprochement bancaire sans double comptage, candidats distincts des confirmés.
4. A06/A07/A08/A10/A22/F16 : tests analytiques, versions/paramètres/empreintes, Polars sur types numériques exacts, benchmark 100k/1M/5M et contrôles indépendants. Recette frontend/native à distinguer.
La conception de ces étapes doit reprendre AuditOS_Data_Import_Mapping_V1 (sept étapes et styles validés). Gate M3 après code, tests et recette complète ; pas de compilation Windows avant M4.

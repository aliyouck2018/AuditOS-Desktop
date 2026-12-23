# M3.9 — Clôture ciblée après contre-audit M3.8

23 décembre 2026 · AuditOS Desktop · F10, A06–A08, A10, A22, PG-013, PG-027/029/030.
Base auditée : `155aff2b546e7b9805c9d9792103ec69d5c53c76`.
Dot a validé les six corrections M3.8 et reproduit trois nouveaux points ; ce lot ne redéfinit pas le périmètre M3. **Livraison pour courte revalidation indépendante, pas de décision de GO prise à la place du PO.**

## 1. P1 : populations diversifiées

**ADR-M3-03 — Agrégations ordonnées sur le stockage chiffré existant.** Les maps en mémoire et la limite artificielle de groupes `ANALYSIS_GROUP_LIMIT` ont été remplacées par trois tables de travail principales SQLCipher `WITHOUT ROWID` : clés exactes + ligne, groupes compte/montants/jour avec bornes de ligne, journal/année + référence numérique. Les tables sont créées vides puis alimentées par lignes, dans une transaction destinée exclusivement au rollback. Le SQLCipher existant chiffre les pages de travail ; ni fichier de données clair, ni SQLite TEMP par défaut, ni API externe. Les parcours ordonnés par clés primaires ne nécessitent pas de tri de tous les groupes en mémoire. Suppression par rollback sur succès ; RAII rollback en cas d'erreur ou annulation. La sauvegarde du résultat et de l'événement intervient dans sa transaction distincte, avec barrière d'annulation.

- Tous les groupes sont décomptés, sans plafond discriminant sur leur cardinalité ; la limite historique des **exemples** (20 000 findings par famille, 50 identifiants par groupe exact) reste explicite. Les comptes complets ne sont pas assimilés aux extraits. La mémoire dépend encore des extraits JSON bornés et du cache SQLCipher ; le disque nécessaire croît avec la population.
- Valeurs D/C et totaux toujours entiers exacts (i128 pour sommes). Les références numériques u64, y compris au-delà de i64, sont comparées via clés décimales 20 caractères. Les références identiques multiligne restent dédupliquées pour la détection de trous. Sémantique historique des paires proches / séquences / cut-off / Benford conservée. Nouveaux traitements v3, relecture/replay des v2 avec ancien mode de provenance CSV ; v1 reste consultable sans replay.
- Rejet explicite d'une population vide maintenu. Le hash canonique couvre la population entière et les identifiants de provenance enregistrés. La transaction peut échouer faute d'espace disque, sans publication partielle. L'IPC natif reste à recetter M4.

## 2. P1 : provenance réelle CSV

- Même adaptateur de lecture pour CSV classique et en flux. Comptage de ligne physique depuis 1, CRLF compté une fois (même à cheval sur 512 Kio), LF/CR traités, sauts de ligne à l'intérieur des champs entre guillemets comptés, lignes blanches ignorées comme enregistrements mais comptées comme lignes. BOM UTF-8 géré au niveau de l'entrée. Chaque enregistrement CSV a désormais aussi son ordinal logique depuis 1, en comptant les enregistrements non vides, en-tête et préambule inclus.
- `sourceRow` est le **début physique** de l'enregistrement ; `sourceRecord` est son ordinal logique. L'en-tête se sélectionne maintenant sur le numéro physique ; la provenance est conservée au mapping, journal d'anomalies, aperçu, stockage, exploration, export CSV et analyses (références physiques). Pour XLSX, `sourceRow` est la ligne de feuille et `sourceRecord` est absent.
- Migration SQLCipher **v5 → v6** : nouvelle colonne optionnelle `source_record`, rapports nouvel import `gl-native-v2`. Les anciennes écritures, originaux, preuves et identifiants ne sont jamais réécrits. Un CSV historique v1 est identifié comme `legacy_record` dans la liste/exploration/export/analyses ; ses anciennes références ne sont pas présentées comme lignes physiques garanties. La colonne est NULL pour les anciens imports et pour XLSX ; l'application ne reconstruit pas a posteriori une provenance historique. La règle v2 des rapprochements rejoués utilise les anciens numéros pour préserver les empreintes. Profil portable inchangé : les en-têtes compatibles sont vérifiés et le format courant est utilisé.

## 3. P2 : staging après navigation

- Une référence d'ownership dans l'assistant est assignée dès réception de l'ID de staging, pas uniquement après la fin du transfert. À la sortie de la route / changement de mission, annulation du transfert, attente de la promesse en cours et suppression du staging par son identifiant, y compris si le transfert a terminé entre-temps.
- Le nouvel assistant attend l'opération de nettoyage précédente. Si nettoyage impossible, la mission concernée présente le staging non finalisé et permet son annulation explicite, sans redémarrage. Pas de suppression automatique d'un staging inconnu, ni d'un dataset validé. Scope cabinet/mission et ID ; suppression idempotente (si commit a déjà consommé le staging, aucun effet).
- Un traitement de commit déjà lancé peut se finaliser si la barrière de commit est franchie ; la sortie d'écran n'annule pas rétroactivement un dataset validé. Nettoyage au redémarrage conservé. Pas de reprise persistante au milieu d'un upload.

## 4. Vérifications effectuées

Linux, SQLCipher et OpenSSL embarqués du lockfile, fixtures exclusivement fictives.

| Suite | Résultat |
|---|---:|
| Rust Foundation | 7/7 |
| Rust Business | 42/42 (3 benchmarks ignorés par défaut) |
| Frontend | 3/3 |
| Python/Polars | 9/9 |
| TypeScript/Vite | Réussite |
| Chromium 1366 × 768 → adaptateur de test → Rust LocalService → SQLCipher | Réussite |

61 tests réussis, hors benchmarks. Nouveaux tests : population diversifiée 100k et replay, provenance CRLF/LF/CR + en-tête physique après blancs sur les deux chemins, frontière CRLF entre chunks, staging scoped et nettoyage répété, annulation analytics en cours avec vérification absence de tables de travail et de résultat partiel, migration v5 avec identifiants historiques/empreinte et replay v2. Test E2E : gros CSV transféré, quitter vers Planning, revenir, nouveau transfert réussi sans redémarrage, annulation ; régression M2/M3.8 et persistance après redémarrage. Aucune erreur JavaScript. L'adaptateur test ne valide pas IPC Tauri/WebView2.

Commandes reproductibles (racine) :
```sh
cargo test --locked --manifest-path crates/foundation/Cargo.toml
cargo test --locked --manifest-path crates/business/Cargo.toml
npm --prefix apps/desktop run test
npm --prefix apps/desktop run build
# Chromium : README, AUDITOS_TEST_M3=1
python -m unittest discover -s tests -p 'test_m3*.py' -v
AUDITOS_BENCH_ROWS=100000 cargo test --locked --manifest-path crates/business/Cargo.toml tests::m39_diverse_benchmark -- --ignored --exact --nocapture
AUDITOS_BENCH_ROWS=1000000 cargo test --locked --manifest-path crates/business/Cargo.toml tests::m39_diverse_benchmark -- --ignored --exact --nocapture
```

## 5. Benchmarks discriminants

Deux comptes, chaque écriture a un libellé distinct ; références numériques différentes par journal, deux dates, montants exacts équilibrés. Production de la fixture en blocs, transfert, analyse, commit SQLCipher, analytics et replay avec hash identique. Vérification indépendante des totaux attendus, zéro groupe exact dupliqué, n-2 ruptures de séquence (pas de troncature des compteurs), n lignes cut-off, zéro paire proche. Les extraits sont bornés à 20 000 ; l'empreinte et les compteurs restent exhaustifs pour les règles définies.

| Écritures | Upload | Analyse import | Commit | Analytics | Temps total avec replay | Pic RAM processus |
|---:|---:|---:|---:|---:|---:|---:|
| 100 000 | 0,568 s | 2,906 s | 8,095 s | 6,554 s | 24,21 s | 152 000 Kio |

| 1 000 000 | 3,656 s | 19,523 s | 70,105 s | 64,252 s | 214,19 s | 152 004 Kio |

Linux/debug, RSS échantillonné et temps ponctuels incluant certains tests concurrents, pas un objectif contractuel ni Windows. La RAM supérieure à la fixture répétitive M3.8 inclut les résultats JSON bornés et le replay. Le test 5M du rapport M3.8 est historique et ne constitue pas un nouveau benchmark M3.9 diversifié. Prévoir de l'espace libre pour le stockage d'origine, l'index de travail et le journal.

## 6. Gate et limites

- Les trois observations du contre-audit sont adressées ; réaudit Dot recommandé. La validation métier, le parsing XLSX intégralement progressif, le rapprochement bancaire à très fort volume, le registre exhaustif des anomalies et la reprise persistante d'upload restent bornés ou prévus ultérieurement. N/N-1 partagé M3/M4. Pas de réouverture des décisions précédentes ; pas de généralisation du périmètre.
- Sauvegarde profil + base avant la migration v6, rollback par restauration cohérente de la version antérieure ; l'ancien moteur ne doit pas ouvrir la base v6. Toutes les références historiques sont inchangées.
- **Aucune compilation Windows, aucun déclenchement CI/Actions ; M4 seulement après revalidation Dot et décision PO.**

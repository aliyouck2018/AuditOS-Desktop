# AuditOS — Milestone 0 : rapport de validation technique
**23 décembre 2026 — 0.1.0-dev — données fictives — statut : GO conditionnel, gate ouvert**

## Résultats réellement exécutés
Linux x86_64, Python 3.12.16, Polars 2.2.0, SQLCipher 4.12.0 community, ReportLab 4.4.10, Rust 1.100.1, Node 24.24.0. RAM système ~9.7 Gio ; pas un ordinateur Windows d'auditeur.

| Contrôle | Résultat | Preuve |
|---|---|---|
| SQLCipher : création, fermeture, lecture | PASS | test_sqlcipher_wrong_key_and_restore |
| Clé incorrecte et ouverture SQLite ordinaire | PASS (refus attendu) | test-linux.log ; messages HMAC attendus |
| Export backup chiffré, restauration et lecture | PASS | test_sqlcipher_wrong_key_and_restore |
| Objet AES-GCM : récupération, altération détectée | PASS | test_evidence_authentication_and_hash |
| Transaction local + outbox, seconde opération non autorisée rollback | PASS | test_rollback_and_pending |
| Deux bases séparées, push, ACK perdu, replay et collision | PASS | test_two_poste_ack_loss_conflict_and_isolation |
| Deux versions concurrentes, conservation local/remote | PASS | même test ; résolution manuelle non implémentée |
| Accès inter-firm et acteur lecture seule refusés | PASS | même test ; serveur de test uniquement |
| Pull scoped et convergence deux postes, curseur de session | PASS | test_pull_convergence_and_scope |
| Polars golden 20k + grands volumes | PASS | test_polars_golden, benchmark-linux.json |
| Génération PDF fictif | PASS | fichier PDF généré ; signature header/taille vérifiées, pas recette visuelle |
| Rust core unitaire | PASS | 1 test refus exécutable absent |
| Rust → Python probe (vrai processus) | PASS | JSON schema_version=1, SQLCipher/Polars/ReportLab |
| TypeScript + React/Vite build | PASS | build dist ; réutilisation node_modules de prototype compatible ; clean npm ci non exécuté |
| Tauri natif / installateur Windows / UI WebView | NON TESTÉ | dépendances Linux GTK/WebKit absentes ; CI manuelle proposée |

### Benchmark réel Polars (mesure unique, sur données répétitives simples)
| Lignes | CSV → Parquet (s) | Agrégation + ID unique (s) | Groupement compte (s) | RSS pic MiB | Débit = crédit XAF |
|---:|---:|---:|---:|---:|---:|
| 100 000 | 0.0300 | 0.0218 | 0.0081 | 113.2 | 250 025 000 |
| 1 000 000 | 0.0585 | 0.0257 | 0.0068 | 304.1 | 2 500 250 000 |
| 5 000 000 | 0.1957 | 0.0748 | 0.0183 | 723.0 | 12 501 250 000 |

CSV 5M : 163 335 923 octets ; Parquet : 9 381 488 octets. Contrôle indépendant par formule arithmétique, sommes exactes, unicité des row_id, regroupement et filtre vérifiés. Le temps exclut génération CSV (0.2714 s pour 5M), validation complexe, chiffrement, UI, documents et rapprochement bancaire métier. RSS échantillonné toutes les 20ms, processus unique réutilisé, données sans variété réelle, un seul run ; chiffres non extrapolables à Windows ou aux grands livres réels. Pas de cas Excel 5M : limite par feuille ; XLSX non implémenté.
## Écarts au gate
1. Le POC DB utilise SQLCipher via binding Python Linux pour prouver le chiffrement ; production Rust/SQLCipher non validée. Clés générées pour tests et backup DB seul ; archive/backup objets complet et key recovery manquent.
2. Le bridge Rust probe uniquement, timeout et plafond sortie après lecture. Sidecar empaqueté, traitement jobs/annulation, contrôle des fichiers, Tauri native et build Windows non validés.
3. Simulation sync HTTP loopback avec serveur SQLite de test, deux acteurs/tokens mémoire, pas Spring Boot/Postgres, TLS, résolution, curseur persistant, auth réelle, transfert objets, migrations ou révocation à ce stade. Conflit local/remote est conservé ; pas d'écrasement silencieux.
4. CI workflow_dispatch non exécutée. Aucune consommation de minutes GitHub Actions engagée. Le code Tauri candidate est non compilé ; configuration bundle désactivée délibérément. Pas d'exe ni MSI.
5. Aucun test visuel navigateur/WebView (Chromium non disponible). PDF généré par ReportLab, contrôle structure minimal. Ne pas déclarer conformité/audit opérationnel.
## Décisions proposées
- ADR-01 : conserver Rust/Tauri/Python comme candidat ; vérifier compilation Windows, packaging autonome, dépendances et gestion clés avant M1.
- ADR-03 : SQLCipher validé comme technologie sur Linux, modèle de clés et binding Rust non tranchés.
- ADR-04 : entier XAF exact prouvé, décimales multi-devises/overflow à traiter.
- ADR-07 : développeur POC push/pull et conflits, architecture serveur finale à valider.
- ADR-12 : volumes 5M atteints sur cas simple ; refaire benchmark réaliste, répété, plus varié avec contrainte RAM, Windows 4/8 Go et UI.
## Critère de décision
GO pour continuer les travaux M0 manquants, NO-GO pour déclarer v0.1.0 release ou démarrer M1 sans feu vert. Prochaines actions : validation du dépôt et du rapport, lancement volontaire CI Windows, résolution de compilation et packaging sidecar/SQLCipher, installation sur Windows propre, test de restauration intégrale et décision architecture.

# AuditOS-Desktop — M0 Technical Preview (0.1.0-dev)
Dépôt privé neuf. Noyau de preuve technique original, données fictives uniquement. **M0 partiellement validé : GO conditionnel, ne pas lancer M1 avant validation Windows/packaging et arbitrages.** Aucune release installable ni application d'audit opérationnelle à ce stade.

## Architecture du POC
- apps/desktop : React/TypeScript/Tailwind, shell de diagnostic Light/Dark et sidebar repliable, configuration Tauri 2 candidate.
- crates/poc-core : bridge Rust vers une commande Python fixe ; probe testé sur Linux. Le chemin exécutable et racine de développement sont configurés par l'opérateur, pas passés par le frontend. Pas encore de sidecar empaqueté.
- poc/ : SQLCipher réel via binding Python Linux (adaptateur expérimental), AES-GCM pour objet synthétique, Polars, ReportLab, push/pull via serveur HTTP loopback et deux stores indépendants. Pas un backend Cloud sécurisé de production.
- tests/ : unittest ; docs/ : référence, backlog, modèle logique, logs et mesures ; .github/workflows/ : recette manuelle Linux/Windows.
- packs : futurs schémas/manifestes après M0, non implémentés.
Les documents de référence restent en lecture seule. Aucun accès aux vraies données ni service payant.

## Reproduire sur Linux (Python 3.12, Rust stable, Node 24)
Depuis la racine :
```sh
python -m venv .venv
. .venv/bin/activate
python -m pip install -r requirements-poc.txt
python -m unittest discover -s tests -v
python -m poc.benchmark --rows 100000 1000000 5000000 --output benchmark-local.json
cargo test --locked --manifest-path crates/poc-core/Cargo.toml
cargo run --locked --quiet --manifest-path crates/poc-core/Cargo.toml -- "$(command -v python)" "$PWD"
cd apps/desktop
npm ci
npm run build
npm run dev
```
Le mode web ne peut pas invoquer Tauri et l'affiche clairement. SQLCipher Python wheel épinglée Linux uniquement ; ne pas simuler par SQLite en prétendant chiffrer. La configuration Tauri fournie n'a pas été compilée ici faute de GTK/WebKit. Pour Windows, la CI manuelle réalise une vérification de compilation (pas un installateur) ; le binding SQLCipher natif Rust/sidecar empaqueté sont à tester. Le chemin de développement AUDITOS_PYTHON est nécessaire à la commande Tauri ; il n'est pas un mécanisme de configuration de production. La CI n'est pas déclenchée automatiquement afin de ne pas consommer le quota privé sans validation. Le code n'a pas encore de full Tauri Cargo.lock (résolution à valider).
## Résultats
Voir docs/M0_Validation_Report.md, docs/benchmark-linux.json, docs/test-linux.log et docs/references/INDEX.md.
## Sécurité
Ne jamais utiliser pour dossiers clients. Clés éphémères de fixtures, pas de coffre OS/gestion perte de clé ; serveur HTTP local de test avec jetons mémoire, pas TLS, pas de déploiement. La propriété SQLCipher et chiffrement des preuves sont prouvées séparément, pas l'intégration Rust de production. Le benchmark CSV/Parquet synthétique est temporaire et non chiffré. La suppression des fichiers temporaires ne garantit pas effacement forensique. Tests de synchronisation limités à push/pull, ACK/replay et conflits/discrimination scope ; résolution de conflits, persistance curseur, transferts objets et identité Cloud restent à faire.

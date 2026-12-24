# AuditOS M4.5.1 — socle sidecar (candidat)
Date : 24 décembre 2026. Base : 1c47be9ade74c413014fcba86a06c29e407062e5.
Statut : code initial et tests Python réalisés ; compilation Rust, packaging et recette Windows NON vérifiés. Ne pas annoncer GO final.

## Changements
- python/engine/main.py : protocole ping fermé et versionné.
- apps/desktop/src-tauri/src/sidecar.rs : lanceur natif fixe, réponse bornée, timeout, refus concurrence.
- main.rs : commande asynchrone engine_status sans argument ; aucune exposition générique du shell.
- scripts/build-engine-windows.ps1 : venv build-only, PyInstaller épinglé, tests et sonde du binaire produit.
- tauri.m45.conf.json : overlay de packaging opt-in ; le workflow M4 historique n'est pas changé.
- Aucun changement de schéma SQLCipher, lettres, catalogue, import ou règles d'audit. Aucun changement de version produit à ce lot.

## Vérifications exécutées (Linux, Python 3.12.16)
- Récupération du dépôt par API GitHub : 137 fichiers, SHA Git vérifiés individuellement, zéro divergence.
- python -m unittest discover -s tests -p test_m45_engine.py -v : 5/5 réussis (requêtes invalides et bornes, ping, sous-processus, codes de retour, arguments interdits).
- git diff --check : voir contrôle de livraison.
- Rust/cargo absents du runner local : tests Rust et compilation non effectués.
- PyInstaller absent, PowerShell/Windows non disponibles : script descriptif non exécuté ; dépendances transitives du build à verrouiller, licence et compatibilité PyInstaller à vérifier. Pas de mesure de taille du setup, aucun GitHub Actions lancé.

## Recette Windows (à exécuter après autorisation quota)
Sur machine ou runner de build Windows x64, Rust stable/MSVC et Node 24, Python 3.12 x64 :
1. Depuis le dépôt, lancer powershell -ExecutionPolicy Bypass -File scripts/build-engine-windows.ps1 ; vérifier résultat, taille et SHA256.
2. Depuis apps/desktop : npm ci ; npm test ; npm run tauri -- build --bundles nsis --config src-tauri/tauri.m45.conf.json.
3. Installer sur VM propre sans Python, couper réseau après installation, vérifier présence du sidecar adjacent, invoquer engine_status dans une recette native ; vérifier réponse protocol=1, ok=true, operations=[ping]. Retirer le sidecar en VM de test puis confirmer ENGINE_NOT_INSTALLED (et fonctionnement des modules Rust existants).
4. Tester binaire non valide, réponse invalide, timeout, concurrent, redémarrage ; relever poids et durée. Supervision de l'arbre de processus à consolider avant opérations métier.
5. Ne pas remplacer la base existante ; sauvegarder profil/base correspondants avant installation de test. Retour au build M4 possible en l'absence de migration.

## Gate
Le lot 1 ne résout pas le défaut PDF/aperçu et n'intègre pas encore ReportLab/Polars. Attendre revue et validation PO pour le lot 2 ; aucune fusion main, aucun lancement de workflow ni release sans autorisation.

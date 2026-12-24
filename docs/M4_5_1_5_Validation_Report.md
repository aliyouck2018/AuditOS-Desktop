# M4.5.1–M4.5.5 — intégration du moteur Python, candidat v0.5.1
24 décembre 2026 · base distante vérifiée : 1c47be9ade74c413014fcba86a06c29e407062e5.
Mandat PO : poursuivre les cinq lots sans gate intermédiaire ; M4.5.6 (recette Windows) distinct.
**Statut : implémentation candidate, NO-GO de diffusion jusqu'aux vérifications manquantes.**

## Périmètre et décisions (ADR M4.5)
| Lot | Code | Preuve / reste à faire |
|---|---|---|
| 1 | Rust lance un exécutable adjacent à la demande, JSON v1 sur stdin/stdout, pas de shell ou chemin fourni par l'UI ; limites, timeout, verrou, Job Object Windows | Tests protocole Python réalisés ; supervision arbre, concurrence, IPC Rust/Windows à vérifier |
| 2 | ReportLab, python-docx, PDFium ; polices DejaVu distribuées avec leur licence ; contenu métier existant | Test PDF A4 multipage, caractères, DOCX, rejeux des pixels ; le DOCX est éditable, non garanti identique au PDF |
| 3 | Aperçu du PDF produit, navigation/zoom, empreinte attendue obligatoire avant stockage ; export natif Windows avec dialogue et création sans écrasement | Test moteur PDF réussi ; vue réelle WebView2 et dialogue Windows non exécutés |
| 4 | Polars candidat, agrégation Int128 à partir des montants entiers canoniques, comparaison compte par compte Rust sur tranche autorisée de 20 000 lignes max. | Pas de bascule du moteur Rust M3 ; test Polars et mesures 100k/1M/5M non exécutés (dépendance et Rust absents). |
| 5 | Build PyInstaller x64, polices et bibliothèques, smoke du binaire (ping/PDF/DOCX/Polars), workflow manuel avec caches pip/npm/Cargo, candidat NSIS v0.5.1, taille et hash | Aucun build Windows réalisé, aucune mesure de setup ni durée. Ancien workflow M4 protégé contre un build 0.5.1 incomplet. |

Le système préserve Rust/SQLCipher : l'exécutable Python n'accède ni à la base ni à la clé ; seule la donnée autorisée et bornée traverse les pipes. Les documents sont générés en mémoire, puis chiffrés via la transaction existante. L'empreinte SHA-256 des octets PDF affichés doit être celle de la demande d'enregistrement. Le brouillon est invalidé à chaque nouvelle prévisualisation et consommé à la génération ; un échec exige un nouvel aperçu. Les lettres historiques sont conservées et restent exportables. Métadonnée renderer ajoutée aux nouveaux contenus JSON ; pas de migration SQL.
Le renderer legacy reste exclusivement disponible pour les tests Rust et l'ouverture de l'historique ; le chemin natif ne bascule pas silencieusement vers lui. Aucun service externe appelé. L'en-tête utilise nom/adresse/immatriculation du cabinet, pas de logo utilisateur (aucun actif disponible) ; police DOCX non embarquée dans Word. Caractères non pris en charge refusés plutôt que substitués. Certains scripts d'intégration historiques simulent l'IPC legacy et nécessiteront une adaptation pour l'aperçu réel.
Le Job Object est attaché juste après spawn : le comportement PyInstaller onefile et la course de création d'un descendant doivent être vérifiés sur Windows (arrêt et annulation). Pas de stockage permanent en clair par le moteur ; les exports choisis par l'utilisateur ne sont pas chiffrés, comme indiqué à l'écran.
Le moteur Polars ne constitue pas un import plus rapide ni un verdict sur un GL entier. Le script de benchmark compare seulement une agrégation CSV canonique avec Rust et une référence indépendante, mesure démarrage inclus + RSS échantillonné à 20 ms. Aucun gain de performance annoncé. L'activation Polars pour les analyses sur toute la population exige une recette représentative et un arbitrage ultérieur.

## Vérifications exécutées
Environnement Linux sandbox, Python 3.12.16, Node 24.24.0.
- `python -m unittest discover -s tests -p test_m45_engine.py -v` : 6 réussis, 1 ignoré (Polars absent). Le test multipage compare octet par octet les pixels PNG au raster PDFium, extrait le texte « Élodie Nŋa & fils <test> », vérifie le SHA-256, relit le DOCX et refuse caractères de contrôle et surcharge. Prévisualisation A4 simple fictive inspectée visuellement.
- `node --experimental-strip-types --test apps/desktop/tests/domain.test.mjs` : 3/3 (domaines historiques, pas test UI Tauri).
- `python -m compileall -q python/engine scripts/benchmark-m45.py scripts/smoke-engine.py` : succès.
- `git diff --check` : succès.
- `npm ci --offline --ignore-scripts --no-audit --no-fund` : échec ENOTCACHED, TypeScript complet/Vite non exécutés. Aucun cargo/rustc, PowerShell, PyInstaller ou Polars dans l'environnement ; pas de compilation Rust, vérification du FFI, exécution Windows ni mesures de performance. Test Rust de scope ajouté, à exécuter.
- Bibliothèques documentaires vérifiées localement : ReportLab 4.4.10, python-docx 1.2.0, pdfium 5.13.0. Pins directs versionnés ; verrou transitif reproductible et revue de licences des dépendances natives restent à réaliser avant diffusion. Le pin Polars 2.2.0 est repris des références existantes, à confirmer lors de l'installation CI.

## M4.5.6 — recette après revue / mandat de push et de quota
1. Sur GitHub Actions, lancer uniquement M4.5 Windows candidate (manual, after audit). Option benchmark = true seulement si le PO autorise la consommation de temps supplémentaire. Vérifier les logs, hash, taille du binaire et du setup. Si le runner détecte une dépendance indisponible ou une incompatibilité, aucun artefact de succès ne doit être produit.
2. Installer sur VM/poste Windows x64 propre (aucun Python préalable), hors connexion après installation. Vérifier sidecar adjacent, ping et absence de console parasite, refus si exe absent, annulation/timeout (y compris processus enfants), deuxième instance et redémarrage.
3. Sur un profil fictif : créer mission, accepter/refuser, tester tous les modèles compatibles, longues lettres, caractères Unicode, édition des champs après aperçu, mauvais hash, accès inter-mission, erreurs de moteur. Vérifier SHA-256 avant/après et réouverture des PDF/DOCX ; annuler l'export, refus de fichier préexistant, dossier interdit et chemin accentué ; test visu clair/sombre avec sidebar repliée ; contrôle absence de données client en clair dans répertoires temporaires après usage.
4. Contrôle Polars sur GL synthétiques importés, dates/comptes/échelles, refus d'un autre dossier, millésime et chiffres à la limite, parité exacte, benchmark 100k/1M/5M hors données réelles. Mesurer poids et temps d'installation, cold/warm cache CI. Faire l'audit indépendant des régressions M0–M4.
5. Sauvegarder profil et base avant test d'une mise à niveau ; aucune migration nouvelle. Retour au setup M4 sur copie de test si besoin (le renderer historique pourra exporter les octets stockés, sans refaire les lettres).
6. GO de diffusion uniquement après preuve Windows, validation métier et décision PO. M5 non démarré.

Aucun push, merge, tag, workflow ou dépense déclenché dans cette session.

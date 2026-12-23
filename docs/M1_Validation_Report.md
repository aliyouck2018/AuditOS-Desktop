# M1 — Application Shell (0.2.0-dev)
## Livré
- React/TypeScript/Tailwind : splash et logo retenus, onboarding du cabinet, mode de stockage, confirmation locale, shell avec sidebar repliable, thèmes Light/Dark/Système, tableau de bord initial et réglages. Pas de bandes latérales décoratives.
- Mode local : configuration cabinet chiffrée AES-256-GCM et enregistrée dans un fichier authentifié ; clé native Windows prévue dans Credential Manager. Le mécanisme refuse un fichier altéré, une mauvaise clé et un écrasement à l'initialisation. L'aperçu web ne persiste pas la configuration et ne reçoit pas la clé.
- Standard activé par défaut. Banking/Insurance refusés par le moteur Standard ; règles Enterprise testées par fixtures, pas de licence Enterprise délivrée. Le choix du pack à la création de mission est réservé à M2.
- Modes Cloud et serveur privé visibles mais indisponibles ; aucun mot de passe collecté. Le profil local identifie l'opérateur sans l'authentifier.
- Les modules M2–M7 non développés sont explicitement désactivés.
## Recette locale
- 4 tests Rust du socle réussis en environnement Linux.
- 3 tests TypeScript/Node réussis.
- Compilation frontend Vite/TypeScript réussie.
- Test GUI automatisé non effectué : téléchargement Chromium bloqué dans l'environnement local.
## Réserves et recette Windows
- Workflow Windows manuel ajouté : compilation native Tauri + installateur NSIS, tests du socle et vérification TypeScript. Il faut exécuter ce workflow pour obtenir l'EXE ; aucune exécution Windows n'est attestée par ce rapport.
- Sur une machine Windows, vérifier installation/désinstallation, splash, configuration, relance, verrouillage des packs, thèmes, repli du menu, et création/lecture de la configuration via Credential Manager. L'installateur n'est pas signé.
- L'intégration SQLCipher des données métier est prévue pour M2 ; l'empaquetage du sidecar Python et les fonctions analytiques restent à valider avant M3. M1 n'exécute aucune fonction Python.
- Aucune donnée client réelle : ce jalon n'est pas un logiciel d'audit opérationnel ; les procédures et rapports restent à développer. Pas de récupération de clé, ni d'authentification locale multi-utilisateur.
Le passage à M2 exige la validation du porteur du projet. Les références existantes demeurent inchangées.

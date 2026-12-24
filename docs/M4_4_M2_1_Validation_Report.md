# AuditOS — M4.4 et M2.1 : stabilisation et lettres de mission

Base auditée : `78f627a646040aee1219244a0d5fdca2c7bfffd7`. Lot correctif demandé par le PO après le NO-GO Dot. Version applicative inchangée : 0.5.0 (prévisualisation développeur). IDs : F04/PG-008, F11/PG-014, F23 (socle documents uniquement), G01/G02, X02/X05/X07. Les références et le planning M5–M7 restent inchangés.

## M4.4 — corrections du contre-audit

| Point | Correction | Preuve attendue |
| --- | --- | --- |
| P1 comparabilité | Règle unique candidats + exécution : même décalage annuel des deux bornes et fin N-1 strictement antérieure au début N. Même jour = chevauchement. | `m44_comparison_excludes_overlap_and_touching_days` |
| P2 saisie | Verrou synchrone anti-double soumission, champset désactivé pendant sauvegarde/preview, sélecteurs et actions concurrentes bloqués, saisie conservée après échec. Si modification commitée mais lecture ensuite en erreur, message explicite, sans effacement. | `.recette-m4/m44-m21.cjs` (retard synthétique et erreur injectée seulement pour le test UI, moteur réel pour les succès) |
| P2 version | Liaison immuable m4_binding comme autorité ; version effective du pack et de la méthodologie lue de la liaison, champ historique synchronisé lors du bind et de la migration. Sans liaison, libellé « non épinglé ». | `m44_binding_versions_match_in_snapshot_and_after_reopen`, `m21_v8_migration_preserves_existing_decision` |
| P3 progression | Checkpoints incrémentaux de 4096 puis reliquat pour chacune des deux lectures. Insertion des agrégats : contrôle annulation seulement. Compteur affiché = lignes GL lues. | `m44_comparison_progress_is_exact_across_chunks_and_periods` : 8 200 + 4 100 = 12 300 |

Règle de comparaison v2. Les comparatifs historiques ne sont pas supprimés ni modifiés. Les comparatifs historiques dont les périodes se chevauchent reçoivent un avertissement à la lecture et doivent être refaits ; ils ne deviennent pas des comparatifs fiables rétroactivement. Le décalage annuel exact reste la règle métier précédente (pas de normalisation des exercices atypiques).

## M2.1 — génération de lettres types

Depuis **Mission → Acceptation et maintien → Lettres types de mission** : enregistrer une décision humaine, choisir un modèle autorisé, date, destinataire et précisions ; prévisualiser le texte puis enregistrer le projet. PDF et DOCX se téléchargent depuis l'historique. Le Word est modifiable en dehors d'AuditOS ; une modification externe ne remplace pas l'original enregistré.

| Modèle original candidat | Disponibilité |
| --- | --- |
| Lettre de confirmation d'acceptation | Acceptée |
| Lettre de mission CAC | Acceptée + CAC |
| Lettre de mission audit contractuel | Acceptée + contractuelle |
| Lettre de non-acceptation | Refusée |
| Note interne de décision | Décision enregistrée |
| Déclaration interne d'indépendance à compléter | Décision enregistrée |
| Demande initiale de documents | Acceptée |
| Lettre de lancement et calendrier | Acceptée |
| Communication de planification à la gouvernance | Acceptée |
| Demande de confirmation des interlocuteurs et accès | Acceptée |

Les modèles sont originaux, candidats versionnés `1.0.0-rc.1`, et ne reproduisent aucun document ONECCA/CNCC propriétaire. Revue par un professionnel du pays et adaptation au mandat obligatoires. Aucun envoi, signature, opinion, certification ni génération de rapport final. Aucune divulgation automatique du motif interne dans les lettres externes. Les informations de décision sont incluses uniquement dans la note interne. Chaque document est marqué PROJET NON SIGNÉ. Les modèles pack Banking/Insurance spécifiques, modèles administrables, entêtes/logo personnalisés, signature, intégration des pièces externes modifiées et rapports définitifs restent hors de ce lot.

### ADR M2.1 — moteur local

Pour éviter le poids et l'absence d'un sidecar Python intégré à l'installateur actuel, le moteur Rust utilise les dépendances versionnées déjà présentes (zip/encoding_rs/SHA256). DOCX OOXML minimal, PDF 1.4 texte multipage et xref, polices PDF de base. Pas de ReportLab/docxtpl ajouté à ce stade ; le choix du moteur M6 reste ouvert. Les PDF couvrent WinAnsi (français/latin occidental) ; les caractères non représentables sont refusés avant enregistrement, jamais remplacés silencieusement. PDF simple sans police embarquée ni PDF/A ; DOCX sans mise en page sophistiquée. Les deux formats portent le même contenu source. Aucun réseau, API, exécutable tiers ou fichier temporaire pour générer.

Le moteur résout client, cabinet, mandat, période et responsable depuis la base, filtre les modèles par état/type côté Rust, puis stocke les deux fichiers, empreintes, texte source, version modèle, version décision, auteur et date dans une transaction SQLCipher. ID de mission/lettre vérifié pour chaque lecture. Limite 100 projets par mission ; aucune modification/suppression des originaux via SQL. Événement de génération. Les téléchargements sont des copies volontairement hors coffre : protéger leur destination.

### Migration et retour arrière

Migration 009 additive en transaction : nouvelle table mission_letter et synchronisation des versions de liaisons existantes. Sauvegarder base et profil correspondant avant mise à niveau. Le binaire v8 ne doit pas ouvrir une base v9 ; revenir à une sauvegarde v8 vérifiée plutôt que modifier user_version. Les fichiers de référence historiques ne sont pas édités.

### Recette

Linux, Rust stable 1.100.1, SQLCipher 4.21 (OpenSSL système via OPENSSL_NO_VENDOR=1), Node/Vite. Tests réexécutés sur code modifié :
- `OPENSSL_NO_VENDOR=1 cargo test --locked --manifest-path crates/business/Cargo.toml` : 53 réussis, 3 benchmarks ignorés, zéro échec.
- `cargo test --locked --manifest-path crates/foundation/Cargo.toml` : 7 réussis, zéro échec.
- `cd apps/desktop && npm ci && npm run build && npm test` : build TypeScript/Vite réussi, 3 tests réussis ; avertissements bundler lucide-react déjà présents.
- `OPENSSL_NO_VENDOR=1 cargo build --locked --manifest-path crates/business/Cargo.toml --example integration_driver` : réussi.
- Test d'intégration Chromium ↔ driver JSON ↔ Rust/SQLCipher : voir résultat final ci-dessous.

Reproduction intégration : installer Playwright et Chromium dans environnement de recette, démarrer `npm run preview -- --port 4174` depuis apps/desktop, puis `CHROMIUM_PATH=/chemin/chrome node .recette-m4/m44-m21.cjs` depuis racine. Option `AUDITOS_LETTER_FIXTURES` : répertoire préexistant pour export de deux documents strictement fictifs. Aucun fichier client réel.

Pas de compilation Windows, pas de GitHub Actions, pas de dépense. Test natif Tauri/WebView2 et ouverture Word Microsoft restent à la recette Windows. Aucun audit métier des textes, aucun benchmark supplémentaire M3, aucune validation Dot anticipée. Demander relecture indépendante des six surfaces (4 M4, moteur lettres, UI/stockage), puis seulement sur GO déclencher l'installateur M4.

**Résultat intégration : PASS.** Chromium 151 headless, profil fictif, moteur SQLCipher réel via driver JSON : erreur de sauvegarde injectée et saisie conservée, champs de connaissance/périmètre/liaison/questionnaire bloqués pendant réponse retardée, parcours M4 complet, comparatif et réexamen, génération de lettre et téléchargement PDF/DOCX dont SHA-256 identiques aux originaux, persistance après redémarrage, zéro erreur JavaScript. Le navigateur système absent et un sélecteur ambigu du script de recette ont nécessité un navigateur de test et une correction du sélecteur avant le passage réussi (pas de changement des résultats moteur). 
Contrôle indépendant des formats : `pdfinfo` ouvre le PDF 1.4 A4 (1 page de l'exemple) ; `pdftotext -layout` restitue les accents, le texte, les références et le marquage projet ; `python-docx` ouvre le DOCX (15 paragraphes) et l'archive ZIP n'a aucune erreur. Les outils de contrôle ne font pas partie du produit. Installation Windows et rendu Microsoft Word non testés.

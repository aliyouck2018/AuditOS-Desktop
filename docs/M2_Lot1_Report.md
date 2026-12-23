# M2 — Lot 1 : moteur métier et wireframes (23 décembre 2026)
Statut : développement lancé ; lot technique testé localement ; écrans métier à valider puis à raccorder. M1 (application 0.2.0) reste la dernière version Windows livrée. Aucun workflow CI déclenché, aucune compilation Windows.

## Périmètre et traçabilité
- BL-T05 / X04 : migration SQLCipher v1 transactionnelle, clés séparées HKDF-SHA256, vérification explicite du moteur SQLCipher et lecture authentifiée ; fichier SQLite clair, mauvaise clé et schéma inconnu refusés sans réinitialisation.
- X02 / BL-T08 : identités et portées cabinet/mission ; Standard refuse Banking et Insurance au moteur. Collaborateurs = affectations, jamais des sessions de connexion.
- F01 / PG-003 : cabinet et acteur local initialisés depuis le profil M1, collaborateurs de référence persistés ; pas d'authentification indépendante, désactivation reportée.
- F02 / PG-004 : registre clients, code unique, dossier permanent de notes versionné et versions conservées ; dépôt des pièces et reprise N-1 non développés.
- F03 / PG-005, PG-007, WZ-002 : références et doublons client/type/mandat/période, dates strictes, devise selon juridiction, membre et responsable valides, pack/version brouillon figés ; création en brouillon.
- F04 / PG-008 : décision humaine documentée, indépendance et conflit explicites ; impossible d'activer un dossier avec un problème non résolu. En mode local le propriétaire enregistre la décision ; ce n'est ni une revue indépendante authentifiée ni une certification légale.
- F09 / PG-012 : jalon avec responsable membre, échéance et budget temps en minutes ; création uniquement sur mission active, terminaison explicite.
- X05 : événements d'action, acteur, date et cible dans la même transaction ; triggers SQL empêchent mise à jour/suppression par commandes ordinaires. Non présenté comme registre inviolable ni comme manifeste cryptographique.

## Décisions techniques (ADR-M2-01, proposition exécutée dans le lot)
Rust business crate distincte de foundation. SQLCipher embarqué via rusqlite 0.44.0 et OpenSSL vendored ; versions résolues dans Cargo.lock. Test Linux réel, chaîne native Windows à vérifier à M4. Pas de backend ni Python requis pour ces métadonnées.
Fichier métier distinct du profil M1, migration v1 par création initiale transactionnelle. Pas de modification du fichier M1, pas de migration destructive. La fonction derive_key sépare la clé métier du secret M1 par contexte HKDF ; l'adaptateur Tauri futur doit obtenir la clé M1 du coffre uniquement sous le verrou M1, dériver la clé dans Rust, ouvrir le chemin app-local fixe, refuser une base existante si le profil ou le coffre manque et ne jamais accepter d'identité, de clé ni de chemin depuis l'interface.
La crate n'est pas encore appelée par Tauri. L'interface et l'EXE installés M1 ne changent donc pas. Le stockage métier n'est pas encore disponible à partir de l'application native. Les tests utilisent uniquement des clés et profils fictifs de test.
Pour une base existante incomprise ou invalide : refus sans migration forcée ; sauvegarde/restauration et récupération des clés font partie des réserves avant exploitation réelle. Pas de service Cloud, pas de sécurité multi-utilisateurs attestée. Les versions de packs et méthodes sont des brouillons techniques, non approuvés par un expert.

## Tests réellement exécutés
- Rust 1.100.1 Linux, `cargo test --locked --manifest-path crates/business/Cargo.toml` : 7/7. Test de création/réouverture chiffrée, mauvaise clé et vérification octet pour octet après refus, base claire refusée, séparation clé et profil, notes versionnées, doublon transactionnel, dates/devise/packs, contrôle de passage, planning, refus lecture seule et hors mission/cabinet.
- `cargo fmt --manifest-path crates/business/Cargo.toml` : réussi.
- `cargo test --locked --manifest-path crates/foundation/Cargo.toml` : 7/7 (y compris test multiprocessus et helper du correctif M1).
- Maquette HTML autonome : Chromium headless 1366 × 768, scénario Playwright : recherche, création client, version de dossier, collaborateur, acceptation bloquée puis validée, jalon terminé, clair/sombre, sidebar, nouvelle mission et deux packs sectoriels verrouillés. Aucun événement pageerror. Données de maquette en mémoire ; les tests UI ne testent pas la base SQLCipher.

## Maquette proposée pour validation PO
[AuditOS_M2_Wireframes_V1.html](https://chatgpt.com/library?file_id=libfile_fde3_f-391e3abf1228819196be5dd35f39fe39_4fe84708ce288191a21a32ff3c38e9ac&account_id=personal)
PG-003 / PG-004 / PG-008 / PG-012 : nouvelles vues à valider ; PG-005 et PG-007 reprises en contexte pour le parcours. Données fictives, aucun appel réseau métier, thème/sidebar persistés uniquement comme préférences navigateur. Les notes testées ne sont pas des pièces jointes ; les rôles illustrés ne donnent aucun compte.
## Gate suivante
Après validation des wireframes, raccorder les commandes natives avec identité/chemin/clé de confiance, intégrer pages React, compléter les fonctionnalités F01/F02 (dont désactivation et pièces protégées/reprise), limiter/paginer les lectures, tester reprise et isolation, documenter les réserves et soumettre la recette M2 au PO/Dot. Pas de passage M3 sans validation M2 ; prochaine compilation Windows uniquement M4.

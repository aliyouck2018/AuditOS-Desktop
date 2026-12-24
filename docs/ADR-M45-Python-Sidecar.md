# ADR M4.5 — moteur Python local, lot 1
Date : 24 décembre 2026 — candidat, recette Windows et gate PO requis.
Base de référence : 1c47be9ade74c413014fcba86a06c29e407062e5.
Liens : ADR-02, ADR-03, ADR-14 ; F04/PG-008, F11/PG-014, F23 (documents), G01/G02, X02/X05/X07 ; roadmap M0 et M4.4/M2.1.
La version applicative reste 0.5.0 à ce gate. 0.5.1 est proposée pour M4.5 complet.

## Décision et alternatives
Adopter un processus Python local à la demande, distribué avec Tauri par un binaire PyInstaller sur Windows x64. Option de repli : garder le moteur Rust existant ; ne pas modifier les lettres historiques ni recalculer les GL déjà validés. Le runtime système Python et un serveur HTTP loopback ont été écartés pour éviter une dépendance poste et une surface réseau. Le premier lot ne remplace aucune fonctionnalité existante.
Le sidecar n'est pas un bac à sable OS : il s'exécute avec les droits du processus utilisateur ; son code doit être audité. L'intégrité/signature de l'installateur et le contrôle du binaire distribué restent à valider avant distribution commerciale.

## Contrat initial
- Une requête UTF-8 JSON transportée par stdin, EOF, une réponse JSON stdout, fin du processus.
- Seuls protocol=1 (entier strict) et operation=ping sont autorisés. Taille 4096 octets ; clés inconnues/dupliquées refusées.
- Aucun chemin, aucune donnée client, aucun secret, aucune clé SQLCipher, aucune commande arbitraire, aucun accès réseau implémenté.
- Rust détermine exclusivement le binaire adjacent à l'exécutable courant ; pas de PATH, shell ni exécutable fourni par le frontend.
- Réponse bornée, contrôle version/champs/identité/opérations, code retour, timeout cible 15 s, une seule sonde concurrente, stderr non transmis. Le frontend peut demander uniquement engine_status sans argument ; pas de droit shell général ajouté.
- Limite : la terminaison de tout arbre de processus PyInstaller n'est pas démontrée. Avant toute opération métier longue, superviser via Windows Job Object ou équivalent, gérer annulation, progression et budgets RAM/temps. Aucun traitement sensible basculé.
- Les futurs traitements acceptent des contrats typés et des données strictement nécessaires après autorisation Rust ; aucune connexion SQLCipher depuis le sidecar. Les sorties et erreurs seront contrôlées côté Rust avant stockage.

## Lots et critères
1. M4.5.1 : socle protocole, sonde, empaquetage Windows, recette runtime absent et présent.
2. M4.5.2 : ReportLab + python-docx, rendu A4, Unicode, pagination, données fictives ; validation du modèle visuel avant déploiement.
3. M4.5.3 : aperçu des mêmes octets PDF que ceux enregistrés, export natif avec confirmation de destination, confidentialité, tests WebView2. Versions historiques inchangées.
4. M4.5.4 : Polars, mesures exactes vs Rust sur 100k/1M/5M, pas de bascule sans résultats/validation ; montants exacts.
5. M4.5.5 : CI manuelle, caches, dépendances et licences, manifestes, build reproductible.
6. M4.5.6 : régression, sécurité, installateur sur Windows propre sans Python, usage hors ligne après installation, mesures réelles taille/temps/RAM, audit et gate utilisateur.

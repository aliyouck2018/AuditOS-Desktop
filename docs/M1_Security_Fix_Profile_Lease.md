# M1 — Correctif de sécurité : instance concurrente (23 décembre 2026)

## Périmètre et origine
Audit indépendant Dot du commit d51d63891d2465f46913b6553b88ef9f78514d3c.
Stories BL-T06, X04 et F01. Deux démarrages simultanés pouvaient lire
l'absence de secret, créer chacun une clé et remplacer la clé de l'autre dans
Credential Manager. Risque statiquement identifié, non reproduit sur Windows.

## Décision
Avant toute lecture ou création de clé, acquérir un verrou exclusif OS sur
le fichier voisin foundation-profile-v1.lock, dans le répertoire natif du
profil. Garder son descripteur dans l'état Tauri pendant toute utilisation du
profil. En cas de contention, la deuxième instance se termine proprement
avant d'accéder au coffre. En cas d'erreur d'E/S, ne jamais accéder au coffre
et renvoyer une erreur de profil. Sur Windows, le partage du descripteur
exclut la suppression tant qu'il est ouvert. Le fichier vide peut rester sur
disque, ce qui ne constitue pas un verrou périmé : l'OS libère le verrou
à la fermeture du descripteur ou du processus.
Vérifier également l'existence du fichier chiffré avec try_exists pour ne pas
traiter une erreur d'E/S comme une absence.

Alternative recommandée par Dot : plugin Tauri Single Instance. Le verrou de
fichier standard Rust, disponible depuis Rust 1.89, protège directement la
ressource concernée, sans dépendance nouvelle ni mise à jour du Cargo.lock.
Il n'active pas la fenêtre de la première instance ; cette amélioration UX
est différée. Il protège les processus utilisant ce correctif et le même
répertoire local, pas les anciens binaires qui ignorent ce verrou.
Référence : https://doc.rust-lang.org/stable/std/fs/struct.File.html#method.try_lock

## Vérifications
- Linux, rustc 1.100.1 : cargo test --locked --manifest-path crates/foundation/Cargo.toml :
  7/7 tests réussis (4 existants, 1 test multiprocessus, 1 test d'erreur et
  1 helper enfant). Le test multiprocessus démarre un véritable second
  processus, constate le refus, libère le verrou et constate que la
  réouverture est possible.
- Depuis Linux, cargo check --locked --target x86_64-pc-windows-msvc --tests
  --manifest-path crates/foundation/Cargo.toml : réussi. Contrôle du code
  cible, pas exécution Windows ni compilation Tauri complète.
- Le workflow Windows M1 existant exécute déjà cargo test sur cette crate ;
  les nouveaux tests seront donc exécutés sans workflow supplémentaire.
- Audit Dot : 3 tests TypeScript, build frontend et parcours Chromium réussis
  selon son rapport indépendant. Aucun changement frontend dans ce correctif.
- Aucun GitHub Actions déclenché pour ce correctif ; aucune installation
  Windows ni utilisation réelle du Credential Manager testée.

## Recette Windows restante (cabinet fictif, compte Windows de test)
1. Fermer toute ancienne instance avant essai/mise à jour.
2. Sur un profil de test neuf, lancer deux fois le même exécutable
   presque simultanément. Une seule instance doit poursuivre la configuration.
3. Configurer le cabinet. Fermer la première instance ; relancer.
   Le cabinet doit être retrouvé sans erreur d'authentification du profil.
4. Relancer une deuxième fois pendant que le cabinet est ouvert ; vérifier
   que la première instance reste utilisable.
5. Fermer de force l'instance dans ce profil de test, relancer et constater
   qu'un fichier .lock existant ne bloque pas la réouverture.
Ne pas supprimer de fichier ou de clé du profil réel. Aucun changement de
format chiffré et aucune migration ; le verrou est non secret.
M1 reste en attente de compilation native, de cette recette et du GO PO.

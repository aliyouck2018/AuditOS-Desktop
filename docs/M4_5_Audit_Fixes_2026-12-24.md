# M4.5 — correctifs après audit indépendant (24 décembre 2026)

Base auditée : GitHub 1c47be9ade74c413014fcba86a06c29e407062e5 + patch M4.5.1–5.
Statut du rapport transmis par le PO : NO-GO Windows temporaire, 87 tests réussis et moteur PyInstaller Linux fonctionnel après deux corrections isolées. Ces résultats sont ceux de l'audit indépendant, non ceux de cette session.

## Correctifs ciblés
- P1 polices : chemin absolu de python/engine/fonts pour --add-data.
- P1 modules : chemin absolu python/engine via --paths ; hidden imports reporting et analytics ; point d'entrée absolu.
- P3 progression Polars : checkpoint de 1 024 par lot achevé, puis du reliquat. Le compteur ne reçoit plus un total cumulatif. Test de régression avec 8 192 lignes (reproduction audit), 8 194 lignes et 1 ligne ; agrégation de référence injectée uniquement pour tester la progression sans exécutable.

## Vérifications de cette session
- Tests Python : 6 réussis, 1 ignoré (Polars absent).
- Tests unitaires frontend : 3/3.
- git diff --check : succès.
- Rust/cargo, PowerShell, PyInstaller et Polars non installés ici. Compilation du test Rust et packaging réels à refaire sur l'environnement d'audit.
- Aucun changement de schéma, de contrat IPC, de version produit ni de périmètre d'analyse.
- L'audit a mesuré une parité Rust/Polars sur 100k, 1M et 5M de lignes synthétiques ; le contrôle produit reste limité à 20k lignes par tranche, Rust reste le moteur d'import GL.
- Ne lancer aucun workflow avant revue ; M4.5.6 Windows demeure le gate de diffusion (installation sans Python, export natif, arrêt du sidecar, hors ligne).

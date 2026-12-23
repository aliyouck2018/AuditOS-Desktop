# AuditOS — Data Model V1
**23 décembre 2026 | Modèle logique proposé, à éprouver au POC | Pas de DDL de production**

## 1. Objet et conventions
Modèle unifié Standard, Banking, Insurance et modes Desktop/Cloud. Métadonnées relationnelles (SQLite/SQLCipher local, PostgreSQL serveur proposé), datasets analytiques immuables et versionnés (Parquet protégé), fichiers de preuve (objets protégés), journal des événements. Les noms de tables sont proposés, pas un schéma déjà implémenté. Sources : Master Reference §§4–5/9, Catalogue/Mapping V1, inventaire UI, Data Import Mapping V1 et Roadmap/Backlog compagnons. Aucune règle normative non validée.

- ID global opaque (UUID généré localement, choix ADR) pour une donnée synchronisable ; PK id. firm_id obligatoire pour toute entité privée, mission_id pour toute donnée de mission. FK composites (firm_id, mission_id, id) quand portée applicable ; rejeter liens inter-cabinet/inter-mission même avec ID valide. Références globales distinctes.
- Code et numéro de compte/identifiant métier = texte Unicode (zéros initiaux conservés), unicité contextualisée.
- Montants : **jamais float binaire** pour calcul comptable. Représentation proposée entier décimal à échelle explicite et bornes vérifiées (SQLite entier si sûr, PostgreSQL NUMERIC exact, Parquet Decimal128, transport chaîne décimale + scale/currency). Précision/échelle par schema_version, dépassement signalé, sommes exactes, arrondi versionné ; devises non additionnées sans conversion sourcée/justifiée. NULL inconnu ≠ zéro.
- Dates métier ISO YYYY-MM-DD, timestamps UTC ISO 8601, fuseau de présentation distinct, exercice borné ; taux/quantités/coefficients décimaux exacts si calcul financier.
- Champs transactionnels communs : id, firm_id, created_at/by, updated_at/by, rev (optimistic locking), archived_at éventuel. Les versions/événements scellés sont immuables, projections régénérables ; rev seul n'est pas un audit trail.
- Secrets, clés, tokens Cloud hors exports, logs, datasets et Git. Stockage sécurisé OS et récupération à valider par ADR. Acteur local identifiable sans compte distant.
- États bornés et gardés par Rust/API, pas uniquement UI. Suppression physique interdite pour preuve intégrée/version visée/audit event ; rétention/purge autorisée et traçable.
Dans les tableaux : PK=id implicite, FK nom_id→table, champs communs omis, UQ=unicité contextualisée. Les migrations devront matérialiser les contraintes.

## 2. Relations structurantes
| Parent | Relation | Enfant |
|---|---|---|
| firm | 1:N | actor, client, device, licence |
| client | 1:N | permanent_file, mission |
| pack_version | 1:N | mission |
| mission | 1:N | mission_member, import_session, risk, workpaper, finding, report_version, archive_manifest |
| source_object | 1:N | import_session |
| dataset | 1:N | dataset_version |
| import_session | 1:N | transformation_run, dataset_version |
| dataset_version | M:N | analysis_run (population figée) |
| risk | M:N | assertion, account, control, procedure_instance |
| workpaper | 1:N | workpaper_version |
| workpaper_version | 1:N | evidence_link, review_action |
| mission | 1:N | opinion_decision, adjusted_balance_version |
| event | 1:0..1 | outbox_event, server_change_log |

## 3. Cabinet, identités, licences et missions (M0–M2)
| Table | Champs principaux supplémentaires | Clé / invariants |
|---|---|---|
| firm | legal_name, trading_name, jurisdiction, registration_no, tax_no, base_currency, address_json, contact_json, logo_object_id, status | Cabinet racine |
| actor | display_name, local_subject_id, cloud_subject_id nullable, email nullable, status | UQ identité firm ; email/password distant non requis en Desktop |
| role | code, label, permission_set_version | admin, associé, chef, auditeur, lecture |
| firm_role_assignment | actor_id, role_id, valid_from/until, status | UQ acteur/rôle actif ; dernier admin non désactivable |
| device | device_public_id, actor_id, key_ref, status, registered_at, revoked_at | Référence clé, révocation explicite |
| access_policy | policy_version, session_timeout, offline_expiry, rules_json, approved_at | défaut deny ; verrou local à confirmer |
| edition_entitlement | edition_code, capability_code, valid_from, expires_at, signed_license_ref, status | Standard/Enterprise distinct du mode, contrôle moteur |
| deployment_config | mode, endpoint_ref nullable, sync_status, policy_version | LOCAL/CLOUD/PRIVATE_SERVER proposé ; secrets hors table |
| user_preference | actor_id, theme, sidebar_collapsed, locale, density | UQ actor/device ou profil selon ADR |
| client | client_code, legal_name, identifier, jurisdiction, sector, status | UQ firm/client_code |
| permanent_file | client_id, version, valid_from, status, notes | UQ client/version ; pièces via liens |
| mission | client_id, mission_ref, mission_type, period_start/end, currency, pack_version_id, methodology_version_id, state, due_date, lead_actor_id, archive_id nullable | UQ firm/mission_ref ; doublon client/période/type/mandat contrôlé ; pack figé |
| mission_member | mission_id, actor_id, role_id, valid_from/until, state | UQ mission/actor/role ; accès par mission |
| mission_phase | phase_code, state, opened_at, closed_at, approved_by, gate_version | UQ mission/phase_code ; transition à gate |
| acceptance_decision | version, independence_status, conflict_status, risk_notes, decision, rationale, reviewer_actor_id, decided_at | Aucun automate d'acceptation |
| independence_declaration | actor_id, questionnaire_version_id, response_ref, declared_at, status | UQ mission/actor/version |
| planning_task | phase_code, assignee_id, due_date, status, estimated_minutes, actual_minutes nullable | MVP jalons/assignation ; temps/coûts avancés V1+ |

## 4. Référentiels, packs et méthode (M1/M4)
| Table | Champs | Invariants |
|---|---|---|
| pack | code (STANDARD_SYSCOHADA, BANKING, INSURANCE), label, status | Global ; UQ code |
| pack_version | pack_id, semver, manifest_hash, schema_version, effective_from, approval_status | Immutable publiée, mission garde version |
| pack_capability | pack_version_id, feature_code, route_id, template_code, schema_code | UQ pack/version/capacité ; moteur valide |
| reference_version | reference_code, jurisdiction, language, edition, source_ref, license_note, effective_from/to, status, reviewer_id | Source licite/version approuvée |
| account_plan_version | reference_version_id, plan_code, version | Global ou cabinet selon origine |
| account_definition | account_plan_version_id, account_code, name, class_code, normal_side | UQ plan/code ; texte |
| assertion_definition | code, name, reference_version_id | Code/version |
| methodology_version | reference_version_id, version, status, approved_by, approved_at | Validation experte |
| risk_template | methodology_version_id, pack_version_id, risk_code, cycle, description, assertion_codes | UQ version/code |
| procedure_template | methodology_version_id, pack_version_id, procedure_code, objective, instructions, expected_evidence, applicability | Version/source ; contenu original |
| template_risk_procedure | risk_template_id, procedure_template_id, rationale | M:N, UQ paire |
| questionnaire_template | methodology_version_id, pack_version_id, code, title, version | Questionnaire versionné |
| questionnaire_item | questionnaire_template_id, item_code, prompt, response_type, required, order_index | UQ template/item |
| calculation_rule_version | rule_code, version, jurisdiction, formula_spec, unit, rounding_policy, effective_from/to, source_ref, reviewer_id, status | Exécution normative seulement approuvée, hash paramètres/formule |

## 5. Import Engine et preuves (M3)
7 étapes : fichier → structure → mapping → transformation → validation → rapprochement → prévisualisation/commit. CSV réel et XLSX via adaptateur après POC. Source jamais modifiée ; la maquette HTML n'est pas la persistance.

| Table | Champs | Invariants |
|---|---|---|
| stored_object | storage_key opaque, sha256, byte_size, mime, encryption_scheme_ref, state, retention_class | Objet atomique protégé ; référence clé externe ; pas de chemin utilisateur |
| source_object | object_id, original_name, byte_size, mime_detected, sha256, source_system, captured_at, encoding_hint | Hash sur octets, original immuable |
| dataset_schema_version | schema_code, version, field_spec_json, required_rules, currency_policy, validation_rule_set, pack_version_id nullable | Canonique, version validée |
| mapping_profile | name, owner_actor_id, visibility, source_system, schema_code | Portée cabinet/acteur |
| mapping_profile_version | profile_id, version, signature_headers, delimiter, header_row, sheet_selector, encoding, mapping_spec, transform_rules, schema_version_id | Sans données client ; signature exacte ou confirmation remapping |
| import_session | source_object_id, schema_version_id, profile_version_id nullable, state, header_row, delimiter, encoding, sheet, period_from/to, created_dataset_version_id nullable, supersedes_id nullable | Révision explicite ; commit unique et idempotent |
| import_column_mapping | import_session_id, source_column_index, source_header, target_key | UQ index/cible non ignorée ; schéma montant exclusif |
| transformation_run | import_session_id, rule_snapshot_hash, input_sha256, engine_version, job_id, started_at, finished_at, state, metrics_json | Rejouable, staging versionné ; échec ≠ intégration |
| transformation_log | run_id, rule_code, affected_count, severity, detail_object_id nullable | Détails en artefact protégé si volumineux |
| import_anomaly | run_id, source_row_id, field_key, rule_code, severity, raw_value_ref, status, message | UQ run/row/field/rule ; blocage/alerte |
| import_decision | anomaly_id, action (CORRECT, EXCLUDE, ACCEPT_WARNING), value_override_ref, reason, decided_by, decided_at, supersedes_id | Append-only, correction revalidée, exclusion motivée |
| dataset | schema_code, name, logical_period, current_version_id nullable | UQ mission/nom ; versions jamais remplacées |
| dataset_version | dataset_id, version_no, import_session_id, parquet_object_id, schema_version_id, source_sha256, output_sha256, row_count, excluded_count, totals_json, state | Immutable après commit, UQ dataset/version ; totaux par devise |
| dataset_lineage | dataset_version_id, source_object_id, source_record_locator, normalized_row_id, decision_ids | Si volumineux, Parquet provenance ; ID ligne stable source hash + feuille/enregistrement/ligne |
| data_job | kind, request_id, input_version_ids, parameter_hash, engine_version, status, progress, error_code, result_object_id, started_at/end_at | UQ request id, cancel/timeout ; succès uniquement complet |

Toute modification mapping/règle crée une nouvelle révision, invalide décisions obsolètes et résultats dépendants ; conserver historique. Avant commit : aucun blocage en attente, alertes justifiées, rapprochement documenté. Écart/absence de balance explicite, jamais conforme par défaut. Artefacts durables avant publication DB ; échec nettoie staging sans toucher sources.

### Schémas canoniques
Chaque ligne : row_id, source_row_id, dataset_version_id (ou manifeste), entity_key/périmètre, devise si montant, lineage_ref. Grandes populations dans Parquet, pas millions de lignes poussées en UI ou SQLite. Unités/dates versionnées ; non requis=NULL.

| schema_code | Champs requis / principaux | Contrôles |
|---|---|---|
| GENERAL_LEDGER | account_code, posting_date, debit, credit ; document_ref, journal, entry_id, description, third_party_code, branch_code, currency, account_name, due_date, matching_code | D/C, signé ou montant+sens source ; compte texte, période et équilibre comparable |
| TRIAL_BALANCE | account_code, movement_debit, movement_credit, period_from/to, currency ; opening_debit/credit, closing_debit/credit | Mouvements ≠ soldes ; unicité/agrégation explicite |
| AUXILIARY_BALANCE | third_party_code, account_code, debit, credit, currency ; opening/closing, due_date | Total par compte général comparable |
| BANK_STATEMENT | account_ref, transaction_date, signed_amount ou debit/credit, currency ; value_date, transaction_ref, description, running_balance | Signe point de vue banque/GL explicite, continuité |
| FIXED_ASSETS | asset_ref, acquisition_date, gross_amount, currency ; accumulated_depreciation, disposal_date, useful_life | Valeur/date, GL, pas taux présumé |
| INVENTORY | item_ref, quantity, unit_cost, currency ; location, count_date, book_quantity | Unité et date |
| PAYROLL / SALES / PURCHASES (extension) | operation_ref, date, amount/currency, reference | PII minimisée, périmètre et référence |
| LOAN_PORTFOLIO | loan_ref, borrower_ref, origination_date, outstanding_principal, currency, snapshot_date ; product, maturity, classification_source | Snapshot unique, aucune classification présumée |
| LOAN_SCHEDULE | loan_ref, installment_ref, due_date, principal_due, interest_due, currency | Échéances versionnées |
| LOAN_PAYMENT | loan_ref, payment_ref, payment_date, principal_paid, interest_paid, currency | Rapprochement échéancier |
| COLLATERAL | collateral_ref, loan_ref, type, valuation_amount/currency, valuation_date ; expiry_date, coverage_share | M:N via liens, sans double comptage |
| DEPOSIT_PORTFOLIO | deposit_ref, customer_ref, product, balance, currency, snapshot_date | Date/produit/devise |
| BANK_PROVISION / BANK_TRANSACTION / OFF_BALANCE | reference, date/snapshot, amount/currency, underlying_ref/type | Comparabilité et formules approuvées |
| INSURANCE_POLICIES | policy_ref, product, inception_date, expiry_date, status, currency ; insured_ref | Unicité/version/période |
| PREMIUMS | premium_ref, policy_ref, issue_date, amount/currency ; coverage_from/to, paid_amount | Brut/net/période explicites |
| CLAIMS | claim_ref, policy_ref, loss_date, report_date, status, currency ; estimated_amount | Estimation ≠ provision validée |
| CLAIM_PAYMENTS | payment_ref, claim_ref, payment_date, amount/currency | Règlements, doublons |
| TECHNICAL_PROVISIONS | provision_ref, policy_or_claim_ref, type, valuation_date, amount/currency, rule_version nullable | Séparation source/recalcul ; méthode approuvée |
| REINSURANCE | treaty_ref, contract_or_claim_ref, transaction_ref, amount/currency, date ; ceded_share, counterparty | Part cédée, sens et périmètre |
| COMMISSIONS / INSURANCE_INVESTMENTS | operation_ref, type, date, amount/currency, related_ref | Valorisation et tiers versionnés |
Sectoriels = schémas candidats à valider sur formats autorisés/anonymisés et avec experts ; aucun connecteur propriétaire présumé.

## 6. Analytics / rapprochements
| Table | Champs | Invariants |
|---|---|---|
| analysis_test_version | test_code, version, rule_version_id, parameter_schema, input_schema, output_schema, approval_status | UQ code/version |
| analysis_run | test_version_id, input_dataset_version_ids (liaisons), parameters_json, parameter_hash, job_id, result_object_id, state, seed nullable | Populations figées, engine_version |
| analysis_exception | run_id, source_row_ref, exception_code, severity, amount/currency nullable, status | Exception et preuve conservées |
| reconciliation_run | kind (GL_TB,BANK_GL,SECTOR_GL), left_version_id, right_version_id nullable, scope_json, matching_rule_version, tolerance_decimal, result_object_id, state | Source droite absente = non rapproché |
| reconciliation_group | run_id, group_key, status (PROPOSED,CONFIRMED,REJECTED,UNMATCHED), left_total, right_total, currency, difference, confidence_reason | Sommes exactes, proposition ≠ confirmation |
| reconciliation_item | group_id, side, row_ref, allocated_amount, currency | M:N, allocations sans double comptage, somme ≤ admissible |
| reconciliation_decision | group_id/run_id, actor_id, action, reason, decided_at | Dérogation motivée, écart conservé |
| sample_run | dataset_version_id, method_version, seed, size, strata_json, parameter_hash, result_object_id | Population fixe, seed reproductible |
| sample_item | sample_run_id, row_ref, ordinal, selection_reason, status | UQ run/ordinal |

## 7. Risques, exécution et revue (M4/M5)
| Table | Champs | Invariants |
|---|---|---|
| entity_assessment | version, activity, governance, process_summary, state | Preuve/version |
| materiality_version | base_type, base_amount, rate_decimal, threshold_global, performance_threshold, trivial_threshold, currency, rationale, rule_version_id, approved_by | Exact et justifié, versionné |
| risk | cycle_code, title, description, likelihood, impact, evaluation_version, status, owner_id | Score paramétrable, pas jugement automatique |
| risk_assertion / risk_account | risk_id, assertion_id ou account_code | M:N, UQ paire, plan versionné |
| control | process_code, description, owner_label, frequency_code, design_assessment, effectiveness_assessment, status | Design ≠ efficacité |
| risk_control | risk_id, control_id | M:N |
| questionnaire_response | template_version_id, item_id, response_value, evidence_ref, author_id, version, state | UQ instance/item/version |
| procedure_instance | template_id/version, cycle_code, assignee_id, adaptation_reason, objective, status | Snapshot approuvé |
| risk_procedure | risk_id, procedure_instance_id, rationale | M:N |
| workpaper | reference, title, cycle_code, owner_id, current_version_id, state | UQ mission/reference |
| workpaper_procedure | workpaper_id, procedure_instance_id | M:N |
| workpaper_version | workpaper_id, version_no, objective, method, population_version_id, sample_run_id nullable, observation, conclusion, author_id, content_hash, state | Immuable après soumission, UQ feuille/version |
| evidence | stored_object_id, source_object_id nullable, evidence_type, description, collected_at/by, authenticity_note | Hash/origine explicite |
| evidence_link | evidence_id, workpaper_version_id nullable, risk_id nullable, analysis_run_id nullable, precise_locator | Au moins cible autorisée dans même mission |
| finding | origin_type, origin_ref, severity, title, description, owner_id, status, amount/currency nullable | Anomalie ≠ fraude |
| finding_decision | finding_id, action, rationale, actor_id, decided_at, supersedes_id | Append-only |
| review_action | workpaper_version_id, reviewer_id, action (SUBMIT,RETURN,APPROVE,REOPEN), comment, at, covered_content_hash | APPROVE acteur distinct de l'auteur, hash exact |
| dependency_edge | dependent_type/id/version, source_type/id/version, reason | Source majeure modifiée → needs_review, ancien visa intact |
Les liens polymorphes nécessitent tables typées ou registre avec FK/trigger et test d'isolation, pas des IDs libres non vérifiables.

## 8. Finalisation, rapports, clôture (M6)
| Table | Champs | Invariants |
|---|---|---|
| adjustment | finding_id, reference, rationale, state, approved_by | Distinct source, brouillon non intégré |
| adjustment_line | adjustment_id, account_code, debit, credit, currency | Exact, équilibré par devise si écriture |
| adjusted_balance_version | baseline_dataset_version_id, accepted_adjustment_ids (liens), result_object_id, total_debit/credit, version | Rejouable, source inchangée |
| completion_check | phase_code, check_code, state, proof_ref, exception_reason, approved_by | Gate versionné |
| opinion_decision | version, opinion_type, rationale, author_id, decided_at, state | Acteur habilité, pas d'avis automatique |
| document_template_version | doc_code, pack_version_id, version, locale, file_object_id, variables_schema, source_ref, approval_status | Licite, version approuvée |
| report_version | template_version_id, input_snapshot_hash, object_id, format, version, generated_by, state, reviewer_id nullable | BROUILLON/PROJET/REVU ; signature externe distincte |
| archive_manifest | version, manifest_object_id, content_hash, source_version_refs, sealed_at/by, state | Archive durable, fichiers, preuves et schéma |
| carry_forward | from_mission_id, to_mission_id, selection_spec, transferred_by/at | N inchangé, même cabinet |

## 9. Journal, sync, sauvegarde
| Table | Champs | Invariants |
|---|---|---|
| audit_event | event_id global, actor_id, device_id, firm_id, mission_id nullable, action, target_type/id/version, occurred_at, payload_digest, prev_hash, event_hash | Append-only logique, chaîne par stream, aucun secret ; altération détectable |
| operation_idempotency | request_id, command_hash, result_ref, completed_at, state | UQ périmètre, replay identique |
| outbox_event | event_id, aggregate_type/id, base_rev, new_rev, payload_ref, schema_version, state, attempt_count, next_retry_at | Même transaction que métier, ACK après vérification serveur |
| server_change_log | server_seq, firm_id, event_id, schema_version, object_refs, applied_at | UQ event_id, ordre scoped, serveur valide droits/rev |
| sync_cursor | device_id, scope_id, last_server_seq, last_success_at | Avance après commit pull |
| sync_conflict | aggregate_id/type, base_rev, local_event_id, remote_event_id, local_snapshot_ref, remote_snapshot_ref, status | Deux versions conservées, pas de last-write-wins métier |
| sync_resolution | conflict_id, actor_id, choice, merged_event_id, rationale, at | Nouvelle version et invalidation éventuelle |
| object_transfer | object_id, direction, chunk_state, expected_sha256, verified_at, retries, state | Reprise, hash avant exposition |
| backup_manifest | archive_object_id, schema_version, object_manifest_hash, created_at, verified_at, status | Restauration isolée et vérifiée |
| migration_history | schema_version, applied_at, checksum, result | DB séparée de sync, migrations testées |
Cloud : TLS, isolation tenant et contrôle à chaque action, device/validité offline, révocation réconciliée ; pas de copie SQLite, pas de partage clé maîtresse. Conflits clôture/revue/droits refusés ou arbitrés. Rétention/purge à approuver.

## 10. Machines d'état
| Objet | Transitions principales | Gate/inverse |
|---|---|---|
| Mission | DRAFT → ACCEPTANCE → PLANNING → EXECUTION → REVIEW → COMPLETION → CLOSED | Contrôles/décision humaine ; retour motivé ; CLOSED → REOPENED autorisé, nouvelles validations |
| Import | SOURCE_LOADED → STRUCTURED → MAPPED → TRANSFORMED → VALIDATED → RECONCILED/DOCUMENTED → PREVIEW → COMMITTED | retour = nouvelle révision, errors bloquent, FAILED/CANCELLED préserve brut |
| Feuille | DRAFT → SUBMITTED → APPROVED ; SUBMITTED → RETURNED → DRAFT_NEW_VERSION | auteur ≠ approbateur, modification = NEEDS_REVIEW |
| Anomalie | OPEN → INVESTIGATING → CORRECTED/EXCLUDED/ACCEPTED_WITH_REASON | source conservée, correction recontrôlée |
| Job | QUEUED → RUNNING → SUCCEEDED/FAILED/CANCELLED | jamais de résultat partiel intégré |
| Pack | DRAFT → REVIEWED → APPROVED → DEPRECATED | mission garde version, update contrôlé |

## 11. Contrats IPC/API candidats
Commande : request_id, schema_version, actor_context_ref résolu par moteur (pas rôle auto-déclaré), mission_id, expected_rev, operation, payload. Réponse : request_id,status,entity_rev ou job_id, errors [{code,field,message}], result_ref, trace_id. Pagination curseur + filtres/tri autorisés avec limites. Commandes : create_mission, save_import_mapping, run_transform, resolve_anomaly, reconcile, commit_dataset, run_test, save_workpaper, submit_workpaper, review_workpaper, generate_report, close_mission, restore_archive. Events versionnés MissionCreated, DatasetCommitted, WorkpaperSubmitted, WorkpaperReviewed, ReviewInvalidated, MissionClosed, etc. Fixtures communes Rust/API/Python. Les endpoints ne sont pas prétendus existants.

## 12. Migrations et recette
1. M0 : firm/actor/device, mission minimal, object, event/outbox, migration_history ; POC SQLCipher clés/objets/sync.
2. M1–2 : rôles/politiques/packs, client, mission/phases. Tests tenant et permissions.
3. M3 : schéma/profils/import/datasets/analytics/rapprochement. Fixture prototype SOCAM (13 mouvements, 2 corrections, 1 doublon exclu, 12 finaux, 4 575 000 XAF de chaque côté après traitement) + volumes golden indépendants. Vérifier lignes et sommes.
4. M4–5 : risques/procédures/feuilles/revue/preuves/dépendances. Cas CAC complet.
5. M6 : ajustements/rapports/archive/restauration/reprise.
6. M8–9 : schémas et règles sectoriels approuvés, pas de noyau dupliqué. Golden Banking/Insurance séparés.
7. C0–C5 : compatibilité événements, replay/conflits/droits/objets/backup. Migrations additives, base ancienne et restauration testées.
Tests : FK/unique/tenant, montant et dépassement, crash commit, hash, remapping, revue, clôture, redémarrage, deux postes, restauration. Ce document n'est pas un DDL exécuté.

## 13. Décisions ouvertes
ADR Roadmap 01–14 : décimales/devises, clés composites, identité locale, session/licences, preuve/manifeste, données sectorielles, rétention, volumes, versionnement contrats. Faire arbitrer Alex et experts avant DDL de production ou calcul réglementaire.

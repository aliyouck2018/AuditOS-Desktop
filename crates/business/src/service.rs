//! Shared service used by the Tauri command adapter and isolated integration harness.
//! Renderer inputs never contain a path, identity, edition, or key.
use super::*;
use auditos_foundation::{BusinessBinding, BusinessState, CabinetInput, ProfileLease, Store};
use std::path::PathBuf;

#[derive(Deserialize)]
#[serde(
    tag = "action",
    rename_all = "snake_case",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum Request {
    Snapshot {},
    AddClient {
        input: ClientInput,
    },
    PermanentHistory {
        client_id: String,
    },
    AddPermanentVersion {
        client_id: String,
        notes: String,
    },
    ReusePermanentVersion {
        client_id: String,
        version: i64,
    },
    Documents {
        client_id: String,
    },
    AddDocument {
        client_id: String,
        input: DocumentInput,
    },
    DocumentContent {
        client_id: String,
        document_id: String,
    },
    AddActor {
        name: String,
        role: String,
    },
    SetActorActive {
        actor_id: String,
        active: bool,
    },
    CreateMission {
        input: MissionInput,
    },
    MissionDetail {
        mission_id: String,
    },
    Decide {
        mission_id: String,
        input: DecisionInput,
    },
    PolarsCheck {
        mission_id: String,
        dataset_id: String,
        offset: usize,
    },
    LetterTemplates {
        mission_id: String,
    },
    PreviewLetter {
        mission_id: String,
        input: LetterInput,
    },
    GenerateLetter {
        mission_id: String,
        input: LetterInput,
        #[serde(default)]
        expected_pdf_sha256: Option<String>,
    },
    ListLetters {
        mission_id: String,
    },
    LetterContent {
        mission_id: String,
        letter_id: String,
        format: String,
    },
    AddTask {
        mission_id: String,
        input: TaskInput,
    },
    CompleteTask {
        mission_id: String,
        task_id: String,
    },
    InspectImport {
        mission_id: String,
        input: ImportSource,
        format: ImportFormat,
    },
    AnalyzeImport {
        mission_id: String,
        input: ImportSource,
        spec: ImportSpec,
    },
    SaveImportProfile {
        mission_id: String,
        name: String,
        input: ImportSource,
        spec: ImportSpec,
    },
    ImportProfiles {
        mission_id: String,
    },
    CommitImport {
        mission_id: String,
        input: ImportSource,
        spec: ImportSpec,
        expected_hash: String,
        reason: String,
    },
    PreviewImportBalance {
        mission_id: String,
        input: ImportSource,
        spec: ImportSpec,
        reference: ImportSource,
        reference_spec: ReferenceSpec,
    },
    CommitImportReconciled {
        mission_id: String,
        input: ImportSource,
        spec: ImportSpec,
        expected_hash: String,
        reason: String,
        reference: ImportSource,
        reference_spec: ReferenceSpec,
        expected_reference_hash: String,
    },
    BeginStage {
        mission_id: String,
        file_name: String,
        size: usize,
    },
    StageChunk {
        mission_id: String,
        stage_id: String,
        seq: usize,
        content_base64: String,
    },
    PendingStage {
        mission_id: String,
    },
    DiscardStage {
        mission_id: String,
        stage_id: String,
    },
    InspectStage {
        mission_id: String,
        stage_id: String,
        format: ImportFormat,
    },
    AnalyzeStage {
        mission_id: String,
        stage_id: String,
        spec: ImportSpec,
    },
    SaveStageProfile {
        mission_id: String,
        stage_id: String,
        name: String,
        spec: ImportSpec,
    },
    PreviewStageBalance {
        mission_id: String,
        stage_id: String,
        spec: ImportSpec,
        reference: ImportSource,
        reference_spec: ReferenceSpec,
        expected_hash: String,
    },
    CommitStageReconciled {
        mission_id: String,
        stage_id: String,
        spec: ImportSpec,
        expected_hash: String,
        reason: String,
        reference: ImportSource,
        reference_spec: ReferenceSpec,
        expected_reference_hash: String,
    },
    CommitStage {
        mission_id: String,
        stage_id: String,
        spec: ImportSpec,
        expected_hash: String,
        reason: String,
    },
    SourceChunkInfo {
        mission_id: String,
        dataset_id: String,
    },
    ReadSourceChunk {
        mission_id: String,
        dataset_id: String,
        seq: usize,
    },
    ImportDatasets {
        mission_id: String,
    },
    ImportPage {
        mission_id: String,
        dataset_id: String,
        account: String,
        offset: usize,
        limit: usize,
    },
    ExportImportPage {
        mission_id: String,
        dataset_id: String,
        account: String,
        after: i64,
    },
    ImportOriginal {
        mission_id: String,
        dataset_id: String,
    },
    Reconcile {
        mission_id: String,
        dataset_id: String,
        input: ImportSource,
        spec: ReferenceSpec,
    },
    DataRuns {
        mission_id: String,
        dataset_id: String,
    },
    DataRunDetail {
        mission_id: String,
        dataset_id: String,
        run_id: String,
    },
    ConfirmBank {
        mission_id: String,
        dataset_id: String,
        run_id: String,
        gl_rows: Vec<i64>,
        bank_rows: Vec<i64>,
        rationale: String,
    },
    RunAnalytics {
        mission_id: String,
        dataset_id: String,
        spec: AnalyticsSpec,
    },
    ReplayRun {
        mission_id: String,
        dataset_id: String,
        run_id: String,
    },
    AnnotateRun {
        mission_id: String,
        dataset_id: String,
        run_id: String,
        subject: String,
        decision: String,
        rationale: String,
    },
    DataRunOriginal {
        mission_id: String,
        dataset_id: String,
        run_id: String,
    },
    PlanningDetail {
        mission_id: String,
    },
    SaveAssessment {
        mission_id: String,
        expected_version: i64,
        input: AssessmentInput,
    },
    PreviewMateriality {
        mission_id: String,
        input: MaterialityInput,
    },
    SaveMateriality {
        mission_id: String,
        expected_version: i64,
        input: MaterialityInput,
    },
    MethodologyCatalogue {
        mission_id: String,
    },
    BindMethodology {
        mission_id: String,
        expected_hash: String,
        rationale: String,
        candidate_ack: bool,
    },
    MethodologyDetail {
        mission_id: String,
    },
    MethodologyChange {
        mission_id: String,
        expected_revision: i64,
        change: MethodChange,
    },
    MethodologyHistory {
        mission_id: String,
        kind: String,
        entity_id: String,
        before: i64,
    },
    ComparisonCandidates {
        mission_id: String,
    },
    CompareMovements {
        mission_id: String,
        dataset_id: String,
        prior_mission_id: String,
        prior_dataset_id: String,
        rationale: String,
    },
    ComparisonList {
        mission_id: String,
    },
    ComparisonPage {
        mission_id: String,
        run_id: String,
        after: String,
        limit: usize,
    },
    Events {},
}
struct PendingLetter {
    mission: String,
    draft: letters::LetterDraft,
    cabinet: serde_json::Value,
    rendered: sidecar::RenderedLetter,
}
pub struct LocalService {
    // Lock remains held for the entire process; repo drops before the lease.
    repo: Option<Repository>,
    profile: Store,
    database: PathBuf,
    business_key: Zeroizing<[u8; 32]>,
    _lease: ProfileLease,
    document_engine: bool,
    pending_letter: Option<PendingLetter>,
}
impl LocalService {
    // Only called from the native startup path (or test harness).
    pub fn new(lease: ProfileLease, profile: Store, master: &[u8; 32]) -> Result<Self> {
        let parent = profile.path().parent().ok_or("PROFILE_PATH_UNAVAILABLE")?;
        let database = parent.join("business-v1.db");
        let business_key = derive_key(master);
        let service = Self {
            repo: None,
            profile,
            database,
            business_key,
            _lease: lease,
            document_engine: false,
            pending_letter: None,
        };
        service.read_profile()?;
        Ok(service)
    }
    pub fn with_document_engine(mut self) -> Self {
        self.document_engine = true;
        self
    }
    fn cabinet_header(&self) -> Result<serde_json::Value> {
        let p = self.read_profile()?.ok_or("PROFILE_REQUIRED")?;
        Ok(serde_json::json!({"name":p.cabinet.name,"address":p.cabinet.address,"registration":p.cabinet.registration}))
    }
    fn preview_rendered(&mut self, mission: &str, input: &LetterInput) -> Result<serde_json::Value> {
        self.pending_letter = None;
        let cabinet = self.cabinet_header()?;
        let draft = self.repo()?.draft_letter(mission, input)?;
        let rendered = sidecar::render_letter(&draft.paragraphs, &cabinet)?;
        let mut value = serde_json::to_value(&draft).map_err(|_| "BUSINESS_SERIALIZATION_ERROR")?;
        value["pages"] = serde_json::json!(&rendered.pages);
        value["pdfSha256"] = serde_json::json!(&rendered.pdf_sha256);
        self.pending_letter = Some(PendingLetter { mission:mission.into(), draft, cabinet, rendered });
        Ok(value)
    }
    fn generate_rendered(&mut self, mission: &str, input: &LetterInput, expected: Option<&str>) -> Result<serde_json::Value> {
        let pending = self.pending_letter.take().ok_or("LETTER_PREVIEW_REQUIRED")?;
        let cabinet = self.cabinet_header()?;
        let r = self.repo()?;
        let draft = r.draft_letter(mission, input)?;
        if pending.mission != mission || pending.draft != draft || pending.cabinet != cabinet
            || expected != Some(pending.rendered.pdf_sha256.as_str()) {
            return Err("LETTER_PREVIEW_REQUIRED".into());
        }
        r.store_letter(mission, draft, pending.rendered.pdf, pending.rendered.docx, "reportlab-v1")
    }
    pub fn export_letter_bytes(&mut self, mission: &str, letter: &str, format: &str) -> Result<(String, Vec<u8>)> {
        use base64::{engine::general_purpose::STANDARD, Engine};
        let doc = self.repo()?.letter_content(mission, letter, format)?;
        let bytes = STANDARD.decode(doc.content_base64).map_err(|_| "LETTER_INTEGRITY")?;
        Ok((doc.file_name, bytes))
    }
    pub fn read_profile(&self) -> Result<Option<Profile>> {
        let profile = self.profile.load()?;
        if profile.is_none() {
            let parent = self.database.parent().ok_or("BUSINESS_PATH_ERROR")?;
            for candidate in [
                self.database.clone(),
                parent.join("business-v1.db-journal"),
                parent.join("business-v1.db-wal"),
                parent.join("business-v1.db-shm"),
            ] {
                if candidate.try_exists().map_err(|_| "BUSINESS_PATH_ERROR")? {
                    return Err("BUSINESS_PROFILE_MISSING".into());
                }
            }
        }
        if profile
            .as_ref()
            .and_then(|p| p.business_binding.as_ref())
            .is_some_and(|b| b.state == BusinessState::Ready)
            && !self
                .database
                .try_exists()
                .map_err(|_| "BUSINESS_PATH_ERROR")?
        {
            return Err("BUSINESS_DATABASE_MISSING".into());
        }
        Ok(profile)
    }
    pub fn initialize_profile(&self, input: CabinetInput) -> Result<Profile> {
        if self.read_profile()?.is_some() {
            return Err("PROFILE_EXISTS".into());
        }
        self.profile.initialize(input)
    }
    pub fn check_pack(&self, pack: Pack) -> Result<()> {
        self.profile.check_pack(pack)
    }
    fn ensure_no_residuals(&self) -> Result<()> {
        let parent = self.database.parent().ok_or("BUSINESS_PATH_ERROR")?;
        for n in [
            "business-v1.db-journal",
            "business-v1.db-wal",
            "business-v1.db-shm",
        ] {
            if parent
                .join(n)
                .try_exists()
                .map_err(|_| "BUSINESS_PATH_ERROR")?
            {
                return Err("BUSINESS_INITIALIZATION_INTERRUPTED".into());
            }
        }
        Ok(())
    }
    fn repo(&mut self) -> Result<&mut Repository> {
        let profile = self.read_profile()?.ok_or("PROFILE_REQUIRED")?;
        if self.repo.is_none() {
            let exists = self
                .database
                .try_exists()
                .map_err(|_| "BUSINESS_PATH_ERROR")?;
            let binding = profile.business_binding.clone();
            let r = match binding {
                Some(b) if b.state == BusinessState::Ready => Repository::open_existing(
                    &self.database,
                    &self.business_key,
                    &profile,
                    Some(&b.id),
                )?,
                Some(b) => {
                    if exists {
                        Repository::open_existing(
                            &self.database,
                            &self.business_key,
                            &profile,
                            Some(&b.id),
                        )
                        .map_err(|e| {
                            if e == "BUSINESS_SCHEMA_UNKNOWN" {
                                "BUSINESS_INITIALIZATION_INTERRUPTED".into()
                            } else {
                                e
                            }
                        })?
                    } else {
                        self.ensure_no_residuals()?;
                        Repository::create(&self.database, &self.business_key, &profile, &b.id)?
                    }
                }
                None if exists => {
                    Repository::open_existing(&self.database, &self.business_key, &profile, None)?
                }
                None => {
                    self.ensure_no_residuals()?;
                    let binding = BusinessBinding {
                        id: id(),
                        state: BusinessState::Pending,
                    };
                    self.profile.bind_business(binding.clone())?;
                    Repository::create(&self.database, &self.business_key, &profile, &binding.id)?
                }
            };
            // No business operation is exposed before the protected profile marks this identity ready.
            #[cfg(unix)]
            std::fs::File::open(self.database.parent().ok_or("BUSINESS_PATH_ERROR")?)
                .and_then(|f| f.sync_all())
                .map_err(|_| "BUSINESS_PATH_ERROR")?;
            self.profile.bind_business(BusinessBinding {
                id: r.firm_id.clone(),
                state: BusinessState::Ready,
            })?;
            self.repo = Some(r);
        } else if !self
            .database
            .try_exists()
            .map_err(|_| "BUSINESS_PATH_ERROR")?
        {
            // A file moved while the process is running must not be silently used through an old handle.
            return Err("BUSINESS_DATABASE_MISSING".into());
        }
        Ok(self.repo.as_mut().expect("initialized"))
    }
    pub fn execute(&mut self, request: Request) -> Result<serde_json::Value> {
        let request = if self.document_engine {
            match request {
                Request::PreviewLetter { mission_id, input } => return self.preview_rendered(&mission_id, &input),
                Request::GenerateLetter { mission_id, input, expected_pdf_sha256 } => return self.generate_rendered(&mission_id, &input, expected_pdf_sha256.as_deref()),
                other => other,
            }
        } else { request };
        let r = self.repo()?;
        fn val<T: Serialize>(value: T) -> Result<serde_json::Value> {
            serde_json::to_value(value).map_err(|_| "BUSINESS_SERIALIZATION_ERROR".into())
        }
        match request {
            Request::Snapshot {} => val(r.snapshot()?),
            Request::AddClient { input } => val(r.add_client(input)?),
            Request::PermanentHistory { client_id } => val(r.permanent_history(&client_id)?),
            Request::AddPermanentVersion { client_id, notes } => {
                val(r.add_permanent_version(&client_id, &notes)?)
            }
            Request::ReusePermanentVersion { client_id, version } => {
                val(r.reuse_permanent_version(&client_id, version)?)
            }
            Request::Documents { client_id } => val(r.documents(&client_id)?),
            Request::AddDocument { client_id, input } => val(r.add_document(&client_id, input)?),
            Request::DocumentContent {
                client_id,
                document_id,
            } => val(r.document_content(&client_id, &document_id)?),
            Request::AddActor { name, role } => val(r.add_actor(&name, &role)?),
            Request::SetActorActive { actor_id, active } => {
                val(r.set_actor_active(&actor_id, active)?)
            }
            Request::CreateMission { input } => val(r.create_mission(input)?),
            Request::MissionDetail { mission_id } => Ok(
                serde_json::json!({"members":r.members(&mission_id)?,"decision":r.decision(&mission_id)?,"tasks":r.tasks(&mission_id)?}),
            ),
            Request::Decide { mission_id, input } => val(r.decide(&mission_id, input)?),
            Request::PolarsCheck { mission_id, dataset_id, offset } => r.polars_check(&mission_id, &dataset_id, offset),
            Request::LetterTemplates { mission_id } => r.letter_templates(&mission_id),
            Request::PreviewLetter { mission_id, input } => r.preview_letter(&mission_id, &input),
            Request::GenerateLetter { mission_id, input, .. } => r.generate_letter(&mission_id, &input),
            Request::ListLetters { mission_id } => r.list_letters(&mission_id),
            Request::LetterContent {
                mission_id,
                letter_id,
                format,
            } => val(r.letter_content(&mission_id, &letter_id, &format)?),
            Request::AddTask { mission_id, input } => val(r.add_task(&mission_id, input)?),
            Request::CompleteTask {
                mission_id,
                task_id,
            } => val(r.complete_task(&mission_id, &task_id)?),
            Request::InspectImport {
                mission_id,
                input,
                format,
            } => r.inspect_import(&mission_id, input, format),
            Request::AnalyzeImport {
                mission_id,
                input,
                spec,
            } => r.analyze_import(&mission_id, input, spec),
            Request::SaveImportProfile {
                mission_id,
                name,
                input,
                spec,
            } => val(r.save_import_profile(&mission_id, &name, input, spec)?),
            Request::ImportProfiles { mission_id } => r.import_profiles(&mission_id),
            Request::CommitImport {
                mission_id,
                input,
                spec,
                expected_hash,
                reason,
            } => val(r.commit_import(&mission_id, input, spec, &expected_hash, &reason)?),
            Request::PreviewImportBalance {
                mission_id,
                input,
                spec,
                reference,
                reference_spec,
            } => r.preview_import_balance(&mission_id, input, spec, reference, reference_spec),
            Request::CommitImportReconciled {
                mission_id,
                input,
                spec,
                expected_hash,
                reason,
                reference,
                reference_spec,
                expected_reference_hash,
            } => val(r.commit_import_reconciled(
                &mission_id,
                input,
                spec,
                &expected_hash,
                &reason,
                reference,
                reference_spec,
                &expected_reference_hash,
            )?),
            Request::BeginStage {
                mission_id,
                file_name,
                size,
            } => val(r.begin_stage(&mission_id, &file_name, size)?),
            Request::StageChunk {
                mission_id,
                stage_id,
                seq,
                content_base64,
            } => val(r.stage_chunk(&mission_id, &stage_id, seq, content_base64)?),
            Request::PendingStage { mission_id } => r.pending_stage(&mission_id),
            Request::DiscardStage {
                mission_id,
                stage_id,
            } => val(r.discard_stage(&mission_id, &stage_id)?),
            Request::InspectStage {
                mission_id,
                stage_id,
                format,
            } => r.inspect_stage(&mission_id, &stage_id, format),
            Request::AnalyzeStage {
                mission_id,
                stage_id,
                spec,
            } => r.analyze_stage(&mission_id, &stage_id, spec),
            Request::SaveStageProfile {
                mission_id,
                stage_id,
                name,
                spec,
            } => val(r.save_stage_profile(&mission_id, &stage_id, &name, spec)?),
            Request::PreviewStageBalance {
                mission_id,
                stage_id,
                spec,
                reference,
                reference_spec,
                expected_hash,
            } => r.preview_stage_balance(
                &mission_id,
                &stage_id,
                spec,
                reference,
                reference_spec,
                &expected_hash,
            ),
            Request::CommitStageReconciled {
                mission_id,
                stage_id,
                spec,
                expected_hash,
                reason,
                reference,
                reference_spec,
                expected_reference_hash,
            } => val(r.commit_stage_reconciled(
                &mission_id,
                &stage_id,
                spec,
                &expected_hash,
                &reason,
                reference,
                reference_spec,
                &expected_reference_hash,
            )?),
            Request::CommitStage {
                mission_id,
                stage_id,
                spec,
                expected_hash,
                reason,
            } => val(r.commit_stage(&mission_id, &stage_id, spec, &expected_hash, &reason)?),
            Request::SourceChunkInfo {
                mission_id,
                dataset_id,
            } => r.source_chunk_info(&mission_id, &dataset_id),
            Request::ReadSourceChunk {
                mission_id,
                dataset_id,
                seq,
            } => r.read_source_chunk(&mission_id, &dataset_id, seq),
            Request::ImportDatasets { mission_id } => r.import_datasets(&mission_id),
            Request::ImportPage {
                mission_id,
                dataset_id,
                account,
                offset,
                limit,
            } => r.import_page(&mission_id, &dataset_id, &account, offset, limit),
            Request::ExportImportPage {
                mission_id,
                dataset_id,
                account,
                after,
            } => r.export_import_page(&mission_id, &dataset_id, &account, after),
            Request::ImportOriginal {
                mission_id,
                dataset_id,
            } => r.import_original(&mission_id, &dataset_id),
            Request::Reconcile {
                mission_id,
                dataset_id,
                input,
                spec,
            } => r.reconcile(&mission_id, &dataset_id, input, spec),
            Request::DataRuns {
                mission_id,
                dataset_id,
            } => r.data_runs(&mission_id, &dataset_id),
            Request::DataRunDetail {
                mission_id,
                dataset_id,
                run_id,
            } => r.data_run_detail(&mission_id, &dataset_id, &run_id),
            Request::ConfirmBank {
                mission_id,
                dataset_id,
                run_id,
                gl_rows,
                bank_rows,
                rationale,
            } => val(r.confirm_bank(
                &mission_id,
                &dataset_id,
                &run_id,
                gl_rows,
                bank_rows,
                &rationale,
            )?),
            Request::RunAnalytics {
                mission_id,
                dataset_id,
                spec,
            } => r.analytics(&mission_id, &dataset_id, spec),
            Request::ReplayRun {
                mission_id,
                dataset_id,
                run_id,
            } => r.replay_run(&mission_id, &dataset_id, &run_id),
            Request::AnnotateRun {
                mission_id,
                dataset_id,
                run_id,
                subject,
                decision,
                rationale,
            } => val(r.annotate_run(
                &mission_id,
                &dataset_id,
                &run_id,
                &subject,
                &decision,
                &rationale,
            )?),
            Request::DataRunOriginal {
                mission_id,
                dataset_id,
                run_id,
            } => r.data_run_original(&mission_id, &dataset_id, &run_id),
            Request::PlanningDetail { mission_id } => r.planning_detail(&mission_id),
            Request::SaveAssessment {
                mission_id,
                expected_version,
                input,
            } => r.save_assessment(&mission_id, expected_version, input),
            Request::PreviewMateriality { mission_id, input } => {
                let (currency, _) = r.planning_scope(&mission_id, false)?;
                let (g, p, t) = crate::planning::calculate(&input)?;
                Ok(
                    serde_json::json!({"currency":currency,"globalMinor":g.to_string(),"performanceMinor":p.to_string(),"trivialMinor":t.to_string()}),
                )
            }
            Request::SaveMateriality {
                mission_id,
                expected_version,
                input,
            } => r.save_materiality(&mission_id, expected_version, input),
            Request::MethodologyCatalogue { mission_id } => r.methodology_catalogue(&mission_id),
            Request::BindMethodology {
                mission_id,
                expected_hash,
                rationale,
                candidate_ack,
            } => r.bind_methodology(&mission_id, &expected_hash, &rationale, candidate_ack),
            Request::MethodologyDetail { mission_id } => r.methodology_detail(&mission_id),
            Request::MethodologyChange {
                mission_id,
                expected_revision,
                change,
            } => r.methodology_change(&mission_id, expected_revision, change),
            Request::MethodologyHistory {
                mission_id,
                kind,
                entity_id,
                before,
            } => r.methodology_history(&mission_id, &kind, &entity_id, before),
            Request::ComparisonCandidates { mission_id } => r.comparison_candidates(&mission_id),
            Request::CompareMovements {
                mission_id,
                dataset_id,
                prior_mission_id,
                prior_dataset_id,
                rationale,
            } => r.compare_movements(
                &mission_id,
                &dataset_id,
                &prior_mission_id,
                &prior_dataset_id,
                &rationale,
            ),
            Request::ComparisonList { mission_id } => r.comparison_list(&mission_id),
            Request::ComparisonPage {
                mission_id,
                run_id,
                after,
                limit,
            } => r.comparison_page(&mission_id, &run_id, &after, limit),
            Request::Events {} => val(r.events()?),
        }
    }
}

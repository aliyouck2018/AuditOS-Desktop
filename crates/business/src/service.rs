//! Shared service used by the Tauri command adapter and isolated integration harness.
//! Renderer inputs never contain a path, identity, edition, or key.
use super::*;
use auditos_foundation::{CabinetInput, ProfileLease, Store};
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
    AddTask {
        mission_id: String,
        input: TaskInput,
    },
    CompleteTask {
        mission_id: String,
        task_id: String,
    },
    Events {},
}
pub struct LocalService {
    // Lock remains held for the entire process; repo drops before the lease.
    repo: Option<Repository>,
    profile: Store,
    database: PathBuf,
    business_key: Zeroizing<[u8; 32]>,
    _lease: ProfileLease,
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
        };
        service.read_profile()?;
        Ok(service)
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
    fn repo(&mut self) -> Result<&mut Repository> {
        let profile = self.read_profile()?.ok_or("PROFILE_REQUIRED")?;
        if self.repo.is_none() {
            self.repo = Some(Repository::open(
                &self.database,
                &self.business_key,
                &profile,
            )?);
        }
        Ok(self.repo.as_mut().expect("initialized"))
    }
    pub fn execute(&mut self, request: Request) -> Result<serde_json::Value> {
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
            Request::AddTask { mission_id, input } => val(r.add_task(&mission_id, input)?),
            Request::CompleteTask {
                mission_id,
                task_id,
            } => val(r.complete_task(&mission_id, &task_id)?),
            Request::Events {} => val(r.events()?),
        }
    }
}

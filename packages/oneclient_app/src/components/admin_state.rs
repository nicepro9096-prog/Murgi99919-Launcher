//! Local, presentation-only admin overrides. These never grant account privileges.
use std::collections::BTreeMap;
use std::path::Path;

use freya::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct ReleaseNote {
    pub version: String,
    pub tag: String,
    pub body: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct AdminData {
    pub releases: Vec<ReleaseNote>,
    pub display_version: String,
    pub wardrobe_preview: bool,
    /// Draft value exported to the public repository, not local authorization.
    pub cosmetics_public: bool,
    pub announcement_title: String,
    pub announcement_message: String,
    pub debug_hud: bool,
    /// Local cosmetic labels, keyed by account UUID; not authenticated ranks.
    pub badges: BTreeMap<String, String>,
    #[serde(skip)]
    pub persistence_error: Option<String>,
    #[serde(skip)]
    save_blocked: bool,
}

impl Default for AdminData {
    fn default() -> Self {
        Self {
            releases: vec![
                ReleaseNote { version: "1.0.1".into(), tag: String::new(), body: "Custom Murgi Client top-header & glassmorphic dock UI redesign, fullscreen window fixes, secret admin tools, and performance optimizations.".into() },
                ReleaseNote { version: "1.0.0".into(), tag: String::new(), body: "Initial release of Murgi Client.".into() },
            ],
            display_version: env!("CARGO_PKG_VERSION").into(),
            wardrobe_preview: false,
            cosmetics_public: false,
            announcement_title: String::new(),
            announcement_message: String::new(),
            debug_hud: false,
            badges: BTreeMap::new(),
            persistence_error: None,
            save_blocked: false,
        }
    }
}

fn file_path() -> Option<std::path::PathBuf> {
    oneclient_common::paths::data_dir().ok().map(|dir| dir.join("admin-overrides.json"))
}

fn load(path: &Path) -> Result<AdminData, String> {
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    serde_json::from_slice(&bytes).map_err(|e| e.to_string())
}

fn initial() -> AdminData {
    let Some(path) = file_path() else { return AdminData::default() };
    if !path.exists() { return AdminData::default() }
    match load(&path) {
        Ok(data) => data,
        Err(error) => {
            tracing::warn!(%error, "could not load admin overrides; preserving file and using in-memory defaults");
            AdminData { persistence_error: Some(format!("Could not load admin overrides; changes are in memory only: {error}")), save_blocked: true, ..AdminData::default() }
        }
    }
}

fn save(data: &AdminData) -> Result<(), String> {
    let path = file_path().ok_or("data directory unavailable")?;
    save_to(&path, data)
}

fn save_to(path: &Path, data: &AdminData) -> Result<(), String> {
    let parent = path.parent().ok_or("data directory unavailable")?;
    std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    let bytes = serde_json::to_vec_pretty(data).map_err(|e| e.to_string())?;
    let temporary = path.with_extension("json.tmp");
    std::fs::write(&temporary, bytes).map_err(|e| e.to_string())?;
    std::fs::rename(temporary, path).map_err(|e| e.to_string())
}

#[derive(Clone, Copy)]
struct SharedAdmin(State<AdminData>);

pub(crate) fn use_provide_admin_data() {
    let state = use_state(|| {
        let data = initial();
        crate::admin_metrics::set_enabled(data.debug_hud);
        data
    });
    use_hook(move || provide_context(SharedAdmin(state)));
}

pub(crate) fn use_admin_data() -> State<AdminData> {
    use_hook(consume_context::<SharedAdmin>).0
}

/// Clone before writing: no live `peek`/`read` guard is held during `set`.
pub(crate) fn update_admin(mut state: State<AdminData>, update: impl FnOnce(&mut AdminData)) {
    let mut next = state.peek().clone();
    let save_blocked = next.save_blocked;
    update(&mut next);
    next.save_blocked |= save_blocked;
    // Do not overwrite an unreadable existing file with fallback defaults.
    if next.save_blocked {
        next.persistence_error = Some("Original admin overrides could not be read; changes are in memory only.".into());
    } else {
        next.persistence_error = save(&next).err().map(|error| {
            tracing::warn!(%error, "admin overrides are in memory only");
            format!("Could not save admin overrides; changes are in memory only: {error}")
        });
    }
    crate::admin_metrics::set_enabled(next.debug_hud);
    state.set(next);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changed_releases_persist_and_reopen() {
        let dir = std::env::temp_dir().join(format!("murgi-admin-test-{}", uuid::Uuid::new_v4()));
        let path = dir.join("admin-overrides.json");
        let mut data = AdminData::default();
        data.releases.insert(0, ReleaseNote { version: "1.0.2".into(), tag: "Latest".into(), body: "Notes".into() });
        data.releases[0].body = "Updated notes".into();
        data.releases.remove(1);
        save_to(&path, &data).unwrap();
        assert_eq!(load(&path).unwrap(), data);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn defaults_and_json_roundtrip() {
        let data = AdminData::default();
        assert!(!data.wardrobe_preview);
        assert_eq!(data.releases.iter().map(|r| r.version.as_str()).collect::<Vec<_>>(), ["1.0.1", "1.0.0"]);
        assert_eq!(serde_json::from_slice::<AdminData>(&serde_json::to_vec(&data).unwrap()).unwrap(), data);
    }
}

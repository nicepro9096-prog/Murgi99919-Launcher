//! Public presentation settings fetched from the repository, never credentials
//! or an authority for admin access. The last valid response is cached locally.
use std::time::Duration;
use freya::prelude::*;
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};

use crate::components::{AdminData, ReleaseNote};

const URL: &str = "https://raw.githubusercontent.com/nicepro9096-prog/Murgi99919-Launcher/main/murgi_global_config.json";
const MAX_BYTES: usize = 256 * 1024;
const BUNDLED: &str = include_str!("../../../murgi_global_config.json");

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Announcement {
    pub title: String,
    pub message: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct GlobalConfig {
    pub version: String,
    pub announcement: Option<Announcement>,
    pub cosmetics_public: bool,
    pub changelogs: Vec<ReleaseNote>,
}

impl GlobalConfig {
    fn parse(bytes: &[u8]) -> Option<Self> {
        if bytes.len() > MAX_BYTES { return None; }
        let config: Self = serde_json::from_slice(bytes).ok()?;
        let announcement_ok = config.announcement.as_ref().is_none_or(|a| {
            a.title.chars().count() <= 120 && a.message.chars().count() <= 500
        });
        if config.version.trim().is_empty() || config.version.chars().count() > 64
            || config.changelogs.len() > 100 || !announcement_ok
            || config.changelogs.iter().any(|c| c.version.trim().is_empty() || c.version.chars().count() > 64
                || c.tag.chars().count() > 64 || c.body.chars().count() > 16000)
        { return None; }
        Some(config)
    }

    pub fn from_admin(data: &AdminData) -> Self {
        let title = data.announcement_title.trim();
        let message = data.announcement_message.trim();
        Self {
            version: data.display_version.clone(),
            announcement: (!title.is_empty() || !message.is_empty()).then(|| Announcement {
                title: title.to_string(), message: message.to_string(),
            }),
            cosmetics_public: data.cosmetics_public,
            changelogs: data.releases.clone(),
        }
    }
}

fn cache_path() -> Option<std::path::PathBuf> {
    oneclient_common::paths::data_dir().ok().map(|dir| dir.join("murgi-global-config-cache.json"))
}

fn initial() -> GlobalConfig {
    cache_path().and_then(|path| {
        let meta = std::fs::metadata(&path).ok()?;
        if !meta.is_file() || meta.len() > MAX_BYTES as u64 { return None; }
        GlobalConfig::parse(&std::fs::read(path).ok()?)
    }).or_else(|| GlobalConfig::parse(BUNDLED.as_bytes()))
        .expect("bundled Murgi global config must be valid")
}

#[derive(Clone, Copy)]
struct SharedConfig(State<GlobalConfig>);

pub(crate) fn use_provide_global_config() {
    let mut state = use_state(initial);
    use_hook(move || {
        provide_context(SharedConfig(state));
        spawn(async move {
            let Ok(launcher) = crate::launcher::state() else { return };
            let response = match launcher.services.requester.http().get(URL)
                .timeout(Duration::from_secs(15)).send().await.and_then(|r| r.error_for_status()) {
                    Ok(response) => response,
                    Err(error) => { tracing::warn!(%error, "global config fetch failed; retaining local fallback"); return; }
                };
            if response.content_length().is_some_and(|length| length > MAX_BYTES as u64) { return; }
            let mut stream = response.bytes_stream();
            let mut bytes = Vec::new();
            while let Some(chunk) = stream.next().await {
                let Ok(chunk) = chunk else { return };
                if bytes.len() + chunk.len() > MAX_BYTES { return; }
                bytes.extend_from_slice(&chunk);
            }
            let Some(config) = GlobalConfig::parse(&bytes) else {
                tracing::warn!("invalid global config; retaining local fallback");
                return;
            };
            if let Some(path) = cache_path() {
                if let Some(parent) = path.parent() { let _ = tokio::fs::create_dir_all(parent).await; }
                if let Err(error) = polyio::write_atomic(&path, &bytes).await {
                    tracing::warn!(%error, "global config could not be cached");
                }
            }
            state.set_if_modified(config);
        });
    });
}

pub(crate) fn use_global_config() -> State<GlobalConfig> {
    use_hook(consume_context::<SharedConfig>).0
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bundled_and_invalid_configs() {
        let config = GlobalConfig::parse(BUNDLED.as_bytes()).unwrap();
        assert_eq!(config.version, "1.0.1");
        assert!(!config.cosmetics_public);
        assert!(GlobalConfig::parse(b"{}").is_none());
        assert!(GlobalConfig::parse(&vec![b' '; MAX_BYTES + 1]).is_none());
    }
    #[test]
    fn export_round_trips() {
        let draft = AdminData::default();
        let config = GlobalConfig::from_admin(&draft);
        assert_eq!(GlobalConfig::parse(&serde_json::to_vec(&config).unwrap()), Some(config));
    }
}

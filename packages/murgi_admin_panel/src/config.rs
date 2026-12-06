use base64::{Engine, engine::general_purpose::STANDARD};
use serde::{Deserialize, Serialize};
use std::io::Write;
use std::process::{Command, Stdio};

const API: &str = "repos/nicepro9096-prog/Murgi99919-Launcher/contents/murgi_global_config.json";
const MAX_BYTES: usize = 256 * 1024;
const BUNDLED: &str = include_str!("../../../murgi_global_config.json");

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReleaseNote { pub version: String, pub tag: String, pub body: String }
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Announcement { pub title: String, pub message: String }
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub version: String,
    pub announcement: Option<Announcement>,
    pub cosmetics_public: bool,
    pub changelogs: Vec<ReleaseNote>,
}

impl Config {
    pub fn bundled() -> Self { Self::parse(BUNDLED.as_bytes()).expect("valid bundled config") }
    pub fn parse(bytes: &[u8]) -> Result<Self, String> {
        if bytes.len() > MAX_BYTES { return Err("Config exceeds 256 KiB".into()); }
        let cfg: Self = serde_json::from_slice(bytes).map_err(|_| "Invalid config JSON")?;
        let valid_announcement = cfg.announcement.as_ref().is_none_or(|a| a.title.chars().count() <= 120 && a.message.chars().count() <= 500);
        if cfg.version.trim().is_empty() || cfg.version.chars().count() > 64 || cfg.changelogs.len() > 100 || !valid_announcement
            || cfg.changelogs.iter().any(|c| c.version.trim().is_empty() || c.version.chars().count() > 64 || c.tag.chars().count() > 64 || c.body.chars().count() > 16000)
        { return Err("Config fields exceed player-client limits".into()); }
        Ok(cfg)
    }
    pub fn encode(&self) -> Result<Vec<u8>, String> {
        let data = serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?;
        Self::parse(&data)?;
        Ok(data)
    }
}

fn command() -> Command {
    let mut cmd = Command::new("gh");
    cmd.env("GH_PROMPT_DISABLED", "1").env("GH_PAGER", "cat");
    #[cfg(windows)] {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW
    }
    cmd
}

/// Requires a separately authenticated GitHub CLI; never receives or stores tokens.
pub fn pull() -> Result<(Config, String), String> {
    let out = command().args(["api", "--method", "GET", &format!("{API}?ref=main")])
        .stdin(Stdio::null()).output().map_err(|_| "GitHub CLI not found. Install and sign in to gh.")?;
    if !out.status.success() || out.stdout.len() > 512 * 1024 { return Err("GitHub fetch failed. Check CLI access and repository permissions.".into()); }
    let response: serde_json::Value = serde_json::from_slice(&out.stdout).map_err(|_| "Invalid GitHub response")?;
    let sha = response["sha"].as_str().filter(|s| (s.len() == 40 || s.len() == 64) && s.bytes().all(|b| b.is_ascii_hexdigit()))
        .ok_or("Missing file revision")?.to_string();
    let encoded = response["content"].as_str().ok_or("Missing file content")?.replace('\n', "");
    let raw = STANDARD.decode(encoded).map_err(|_| "Invalid GitHub file content")?;
    Ok((Config::parse(&raw)?, sha))
}

/// Optimistic update: GitHub rejects the write if `expected_sha` has changed.
pub fn push(config: &Config, expected_sha: &str) -> Result<(), String> {
    let raw = config.encode()?;
    let body = serde_json::to_vec(&serde_json::json!({
        "message": "Update Murgi global configuration",
        "branch": "main",
        "sha": expected_sha,
        "content": STANDARD.encode(raw),
    })).map_err(|_| "Could not serialize config")?;
    let mut process = command().args(["api", "--method", "PUT", API, "--input", "-"])
        .stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null())
        .spawn().map_err(|_| "GitHub CLI not found. Install and sign in to gh.")?;
    let mut stdin = process.stdin.take().ok_or("Could not open GitHub CLI input")?;
    stdin.write_all(&body).map_err(|_| "Could not write GitHub request")?;
    drop(stdin);
    let status = process.wait().map_err(|_| "GitHub request failed")?;
    if status.success() { Ok(()) } else { Err("Publish failed or the file changed on GitHub. Reload and review before retrying.".into()) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn default_round_trip_and_validation() {
        let cfg = Config::bundled();
        assert_eq!(Config::parse(&cfg.encode().unwrap()).unwrap(), cfg);
        assert!(Config::parse(b"{}").is_err());
        assert!(Config::parse(&vec![b' '; MAX_BYTES + 1]).is_err());
    }
}

use crate::LauncherResult;
use oneclient_net::RequestClient;

#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
pub struct ChangelogEntry {
    pub version: String,
    pub body: String,
}

/// Release notes are bundled with Murgi Client, not fetched from the upstream launcher.
pub async fn fetch_changelog(_net: &RequestClient) -> LauncherResult<Vec<ChangelogEntry>> {
    Ok(local_changelog())
}

fn local_changelog() -> Vec<ChangelogEntry> {
    vec![
        ChangelogEntry {
            version: "1.0.1".into(),
            body: "Custom Murgi Client top-header & glassmorphic dock UI redesign, fullscreen window fixes, secret admin tools, and performance optimizations.".into(),
        },
        ChangelogEntry {
            version: "1.0.0".into(),
            body: "Initial release of Murgi Client.".into(),
        },
    ]
}

#[cfg(test)]
mod tests {
    #[test]
    fn only_murgi_release_notes_are_bundled() {
        let entries = super::local_changelog();
        assert_eq!(entries.iter().map(|entry| entry.version.as_str()).collect::<Vec<_>>(), ["1.0.1", "1.0.0"]);
        assert!(entries.iter().all(|entry| !entry.body.contains("OneClient")));
    }
}

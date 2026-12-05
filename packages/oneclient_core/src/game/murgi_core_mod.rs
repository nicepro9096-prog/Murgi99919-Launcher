//! Installation of the launcher-owned Fabric client mod.
use std::path::Path;

use sha2::{Digest, Sha256};

const NAME: &str = "murgi-client-core.jar";
const MARKER: &str = ".murgi-client-core.sha256";
const EMBEDDED: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/murgi-client-core.jar"));

fn digest(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    Sha256::digest(bytes).iter().flat_map(|byte| {
        [HEX[(byte >> 4) as usize] as char, HEX[(byte & 15) as usize] as char]
    }).collect()
}

/// A marker only claims the exact regular file written by the launcher.
pub(super) async fn is_managed(path: &Path) -> bool {
    let Some(parent) = path.parent() else { return false };
    if path.file_name().and_then(|name| name.to_str()) != Some(NAME) {
        return false;
    }
    let marker = parent.join(MARKER);
    let Ok(metadata) = tokio::fs::symlink_metadata(path).await else { return false };
    let Ok(marker_metadata) = tokio::fs::symlink_metadata(&marker).await else { return false };
    if !metadata.is_file() || metadata.len() > 64 * 1024 * 1024 || !marker_metadata.is_file() || marker_metadata.len() != 64 {
        return false;
    }
    let Ok(bytes) = tokio::fs::read(path).await else { return false };
    let Ok(expected) = tokio::fs::read_to_string(marker).await else { return false };
    digest(&bytes) == expected
}

pub(super) async fn sync(mods_dir: &Path, enabled: bool) -> crate::LauncherResult<()> {
    sync_with(mods_dir, enabled, EMBEDDED).await
}

async fn sync_with(mods_dir: &Path, enabled: bool, embedded: &[u8]) -> crate::LauncherResult<()> {
    let target = mods_dir.join(NAME);
    let marker = mods_dir.join(MARKER);
    if !enabled {
        // Never remove a user-modified or manually installed JAR.
        if is_managed(&target).await {
            tokio::fs::remove_file(&target).await?;
            tokio::fs::remove_file(&marker).await?;
        }
        return Ok(());
    }
    if embedded.is_empty() {
        tracing::warn!("Murgi Client Core was not embedded; skipping automatic mod installation");
        return Ok(());
    }
    polyio::create_dir_all(mods_dir).await?;
    let meta = tokio::fs::symlink_metadata(&target).await;
    match meta {
        Ok(metadata) => {
            if !metadata.is_file() {
                return Err(std::io::Error::other("Murgi Client Core target is not a regular file").into());
            }
            // Upgrade only a known launcher file or an actual older murgiclient JAR.
            if !is_managed(&target).await
                && !oneclient_content::packages::local_manifest::read_jar_mod_id(&target).await
                    .is_some_and(|mod_id| mod_id.id == "murgiclient")
            {
                return Err(std::io::Error::other("murgi-client-core.jar already exists and is not Murgi Client Core").into());
            }
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(error.into()),
    }
    match tokio::fs::symlink_metadata(&marker).await {
        Ok(metadata) if !metadata.is_file() => return Err(std::io::Error::other("Murgi Client Core marker is not a regular file").into()),
        Ok(_) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(error.into()),
    }
    if is_managed(&target).await && tokio::fs::read(&target).await?.as_slice() == embedded {
        return Ok(());
    }
    polyio::write_atomic(&target, embedded).await?;
    polyio::write_atomic(&marker, digest(embedded)).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digest_is_sha256_hex() {
        assert_eq!(digest(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    }

    #[tokio::test]
    async fn installs_updates_and_only_removes_owned_files() {
        let root = polyio::testing::ScratchDir::new("murgi-core");
        let mods = root.join("mods");
        sync_with(&mods, true, b"first jar").await.unwrap();
        assert!(is_managed(&mods.join(NAME)).await);
        sync_with(&mods, true, b"new jar").await.unwrap();
        assert_eq!(tokio::fs::read(mods.join(NAME)).await.unwrap().as_slice(), b"new jar");
        tokio::fs::write(mods.join(NAME), b"user edit").await.unwrap();
        sync_with(&mods, false, b"").await.unwrap();
        assert_eq!(tokio::fs::read(mods.join(NAME)).await.unwrap().as_slice(), b"user edit");
        assert!(sync_with(&mods, true, b"new jar").await.is_err());
    }

    #[tokio::test]
    async fn no_jar_fallback_does_not_create_a_fake_mod() {
        let root = polyio::testing::ScratchDir::new("murgi-core-empty");
        let mods = root.join("mods");
        sync_with(&mods, true, b"").await.unwrap();
        assert!(!mods.exists());
    }
}

//! Limited translation overrides for the external PolyPlus mod on 1.21.11.
//! The mod's code-rendered branding is not resource-pack replaceable.

use std::io;
use std::path::Path;
use tokio::io::AsyncWriteExt;

pub(super) const NAME: &str = "MurgiClient-BrandOverride.zip";
const ID: &str = "file/MurgiClient-BrandOverride.zip";
const PACK: &[u8] = include_bytes!("../../assets/MurgiClient-BrandOverride.zip");

/// Installs only our exact pack and does not replace a conflicting user file.
pub async fn install(game_dir: &Path) -> io::Result<()> {
    let dir = game_dir.join("resourcepacks");
    tokio::fs::create_dir_all(&dir).await?;
    let pack = dir.join(NAME);
    match tokio::fs::OpenOptions::new().write(true).create_new(true).open(&pack).await {
        Ok(mut file) => {
            if let Err(error) = file.write_all(PACK).await {
                drop(file);
                let _ = tokio::fs::remove_file(&pack).await;
                return Err(error);
            }
        }
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
            let metadata = tokio::fs::symlink_metadata(&pack).await?;
            if !metadata.is_file() || tokio::fs::read(&pack).await?.as_slice() != PACK {
                return Err(io::Error::new(io::ErrorKind::AlreadyExists, "brand pack path belongs to another file"));
            }
        }
        Err(error) => return Err(error),
    }

    let path = game_dir.join("options.txt");
    let options = match tokio::fs::symlink_metadata(&path).await {
        Ok(metadata) if metadata.is_file() => tokio::fs::read_to_string(&path).await?,
        Ok(_) => return Err(io::Error::new(io::ErrorKind::InvalidData, "options.txt is not a regular file")),
        Err(error) if error.kind() == io::ErrorKind::NotFound => String::new(),
        Err(error) => return Err(error),
    };
    let updated = edit_packs(&options, true)?;
    if updated != options {
        polyio::write_atomic(&path, updated).await.map_err(|error| io::Error::other(error.to_string()))?;
    }
    Ok(())
}

/// Do not mistake a user-provided file for our generated pack.
pub(super) async fn is_ours(path: &Path) -> bool {
    tokio::fs::symlink_metadata(path).await.is_ok_and(|meta| meta.is_file())
        && tokio::fs::read(path).await.is_ok_and(|bytes| bytes.as_slice() == PACK)
}

/// Deselect our version-specific pack for other versions without deleting it.
pub async fn disable(game_dir: &Path) -> io::Result<()> {
    if !is_ours(&game_dir.join("resourcepacks").join(NAME)).await {
        return Ok(());
    }
    let path = game_dir.join("options.txt");
    let metadata = match tokio::fs::symlink_metadata(&path).await {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    };
    if !metadata.is_file() {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "options.txt is not a regular file"));
    }
    let options = tokio::fs::read_to_string(&path).await?;
    let updated = edit_packs(&options, false)?;
    if updated != options {
        polyio::write_atomic(&path, updated).await.map_err(|error| io::Error::other(error.to_string()))?;
    }
    Ok(())
}

/// Resource packs are listed from lower to higher priority in options.txt.
fn edit_packs(options: &str, enabled: bool) -> io::Result<String> {
    let mut found = false;
    let mut result = String::with_capacity(options.len() + 80);
    for chunk in options.split_inclusive('\n') {
        let line = chunk.trim_end_matches(['\r', '\n']);
        if let Some(raw) = line.strip_prefix("resourcePacks:") {
            if found {
                return Err(io::Error::new(io::ErrorKind::InvalidData, "duplicate resourcePacks options"));
            }
            found = true;
            let mut packs: Vec<String> = serde_json::from_str(raw).map_err(io::Error::other)?;
            let count = packs.iter().filter(|pack| pack.as_str() == ID).count();
            if (enabled && count == 1 && packs.last().is_some_and(|pack| pack == ID))
                || (!enabled && count == 0)
            {
                result.push_str(chunk);
                continue;
            }
            packs.retain(|pack| pack != ID);
            if enabled {
                packs.push(ID.to_owned());
            }
            let json = serde_json::to_string(&packs).map_err(io::Error::other)?;
            result.push_str("resourcePacks:");
            result.push_str(&json);
            result.push_str(&chunk[line.len()..]);
        } else {
            result.push_str(chunk);
        }
    }
    if !found && enabled {
        if !result.is_empty() && !result.ends_with('\n') {
            result.push('\n');
        }
        result.push_str("resourcePacks:[\"");
        result.push_str(ID);
        result.push_str("\"]\n");
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_options_and_gives_pack_priority_without_duplicates() {
        let input = "version:4671\r\nresourcePacks:[\"file/other.zip\",\"file/MurgiClient-BrandOverride.zip\",\"file/last.zip\"]\r\nfov:0.0";
        let output = edit_packs(input, true).unwrap();
        assert_eq!(output, "version:4671\r\nresourcePacks:[\"file/other.zip\",\"file/last.zip\",\"file/MurgiClient-BrandOverride.zip\"]\r\nfov:0.0");
        assert_eq!(edit_packs(&output, true).unwrap(), output);
        assert_eq!(edit_packs(&output, false).unwrap(), "version:4671\r\nresourcePacks:[\"file/other.zip\",\"file/last.zip\"]\r\nfov:0.0");
    }

    #[test]
    fn creates_entry_and_rejects_malformed_or_duplicate_options() {
        assert_eq!(edit_packs("fov:1", true).unwrap(), format!("fov:1\nresourcePacks:[\"{ID}\"]\n"));
        assert!(edit_packs("resourcePacks:not-json\n", true).is_err());
        assert!(edit_packs("resourcePacks:[]\nresourcePacks:[]\n", true).is_err());
    }

    #[tokio::test]
    async fn install_and_disable_preserve_unrelated_options() {
        let dir = polyio::testing::ScratchDir::new("brand-options");
        let path = dir.join("options.txt");
        tokio::fs::write(&path, "version:4671\nresourcePacks:[\"file/other.zip\"]\nfov:0.0\n").await.unwrap();
        install(dir.path()).await.unwrap();
        let active = tokio::fs::read_to_string(&path).await.unwrap();
        assert!(active.contains("resourcePacks:[\"file/other.zip\",\"file/MurgiClient-BrandOverride.zip\"]"));
        install(dir.path()).await.unwrap();
        assert_eq!(tokio::fs::read_to_string(&path).await.unwrap(), active);
        disable(dir.path()).await.unwrap();
        assert_eq!(tokio::fs::read_to_string(&path).await.unwrap(), "version:4671\nresourcePacks:[\"file/other.zip\"]\nfov:0.0\n");
    }

    #[tokio::test]
    async fn does_not_overwrite_someone_elses_pack() {
        let dir = polyio::testing::ScratchDir::new("brand-override");
        tokio::fs::create_dir_all(dir.join("resourcepacks")).await.unwrap();
        let existing = dir.join("resourcepacks").join(NAME);
        tokio::fs::write(&existing, b"user data").await.unwrap();
        assert!(install(dir.path()).await.is_err());
        assert_eq!(tokio::fs::read(existing).await.unwrap().as_slice(), b"user data");
        assert!(!dir.join("options.txt").exists());
    }
}

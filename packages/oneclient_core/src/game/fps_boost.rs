//! Conservative, opt-out launch tuning for grouped profiles.
//! Never rewrite an existing options file or override the user's JVM choices.
use std::io;
use std::path::Path;
use tokio::io::AsyncWriteExt;

fn first_run_options(version: &str) -> Option<String> {
    let version = oneclient_common::parse_mc_version(version)?;
    // The legacy naming scheme represents Minecraft 1.8 as major=8.
    if version.major < 8 { return None; }
    let mut options = String::from("enableVsync:false\nmaxFps:260\nrenderDistance:8\n");
    if version.major >= 18 {
        options.push_str("simulationDistance:5\n");
    }
    if version.major < 16 {
        options.push_str("fancyGraphics:false\n");
    } else {
        options.push_str("graphicsMode:0\n");
    }
    Some(options)
}

/// Create defaults only if Minecraft hasn't saved options yet. Using create_new
/// avoids overwriting user settings, symlinks, and races with another creator.
pub(super) async fn install_first_run_options(game_dir: &Path, version: &str) -> io::Result<()> {
    let Some(options) = first_run_options(version) else { return Ok(()) };
    let path = game_dir.join("options.txt");
    let mut file = match tokio::fs::OpenOptions::new().write(true).create_new(true).open(&path).await {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => return Ok(()),
        Err(error) => return Err(error),
    };
    if let Err(error) = file.write_all(options.as_bytes()).await {
        drop(file);
        let _ = tokio::fs::remove_file(path).await;
        return Err(error);
    }
    Ok(())
}

/// Add G1 knobs only when the standard launcher selected G1 and the user did
/// not specify GC settings. Don't attempt experimental options on unknown JVMs.
pub(super) fn tune_g1(args: &mut Vec<String>, java_major: u32, user_args: &str) {
    if !(8..=25).contains(&java_major)
        || user_args.split_whitespace().any(|arg| {
            arg.starts_with("-XX:") && (arg.contains("GC") || arg.contains("G1")
                || arg.contains("ParallelRefProc") || arg.contains("ExperimentalVMOptions")
                || arg.contains("InitiatingHeapOccupancyPercent"))
        })
        || args.iter().any(|arg| arg.starts_with("-XX:G1")
            || arg.starts_with("-XX:InitiatingHeapOccupancyPercent=")
            || arg == "-XX:-UnlockExperimentalVMOptions")
        || !args.iter().any(|arg| arg == "-XX:+UseG1GC")
    {
        return;
    }
    args.retain(|arg| arg != "-XX:+ExplicitGCInvokesConcurrent");
    if !args.iter().any(|arg| arg == "-XX:+UnlockExperimentalVMOptions") {
        args.push("-XX:+UnlockExperimentalVMOptions".into());
    }
    for arg in [
        "-XX:+DisableExplicitGC",
        "-XX:G1NewSizePercent=20",
        "-XX:G1ReservePercent=20",
        "-XX:G1HeapRegionSize=32M",
        "-XX:G1MixedGCCountTarget=4",
        "-XX:InitiatingHeapOccupancyPercent=15",
    ] {
        args.push(arg.to_string());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_get_appropriate_first_run_options() {
        let legacy = first_run_options("1.8.9").unwrap();
        assert!(legacy.contains("fancyGraphics:false"));
        assert!(!legacy.contains("simulationDistance"));
        let modern = first_run_options("26.3").unwrap();
        assert!(modern.contains("simulationDistance:5"));
        assert!(modern.contains("graphicsMode:0"));
        assert!(first_run_options("snapshot").is_none());
    }

    #[test]
    fn custom_gc_and_unknown_java_are_never_changed() {
        let base = vec!["-XX:+UseG1GC".to_string(), "-XX:+ExplicitGCInvokesConcurrent".to_string()];
        let mut custom = base.clone();
        tune_g1(&mut custom, 21, "-XX:G1ReservePercent=30");
        assert_eq!(custom, base);
        tune_g1(&mut custom, 26, "");
        assert_eq!(custom, base);
        tune_g1(&mut custom, 21, "");
        assert!(custom.contains(&"-XX:+DisableExplicitGC".to_string()));
        assert!(!custom.contains(&"-XX:+ExplicitGCInvokesConcurrent".to_string()));
    }

    #[tokio::test]
    async fn existing_options_are_not_modified() {
        let dir = polyio::testing::ScratchDir::new("fps-options");
        let path = dir.join("options.txt");
        let original = b"key_key.attack:key.mouse.left\nrenderDistance:20\n";
        tokio::fs::write(&path, original).await.unwrap();
        install_first_run_options(dir.path(), "1.21.11").await.unwrap();
        assert_eq!(tokio::fs::read(path).await.unwrap().as_slice(), original);
    }
}

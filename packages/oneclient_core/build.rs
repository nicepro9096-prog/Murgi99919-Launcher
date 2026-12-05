use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn main() {
    println!("cargo:rerun-if-env-changed=MURGI_CORE_JAR");
    println!("cargo:rerun-if-env-changed=MURGI_CORE_REQUIRED");
    let explicit = env::var_os("MURGI_CORE_JAR");
    let required = explicit.is_some() || env::var("MURGI_CORE_REQUIRED").as_deref() == Ok("1");
    let source = explicit.map(PathBuf::from).unwrap_or_else(|| {
        Path::new(&env::var("CARGO_MANIFEST_DIR").expect("manifest dir"))
            .join("../../mods/murgi-client-core/build/libs/murgi-client-core.jar")
    });
    println!("cargo:rerun-if-changed={}", source.display());
    let dest = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR")).join("murgi-client-core.jar");
    match fs::read(&source) {
        Ok(bytes) if bytes.len() > 100 && bytes.starts_with(b"PK\x03\x04") => {
            fs::write(&dest, bytes).expect("write embedded mod");
        }
        Ok(_) => panic!("Murgi Client Core is not a valid JAR: {}", source.display()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound && !required => {
            println!("cargo:warning=Murgi Client Core not built; local launcher will skip mod injection");
            fs::write(&dest, []).expect("write empty mod fallback");
        }
        Err(error) => panic!("cannot read Murgi Client Core {}: {error}", source.display()),
    }
}

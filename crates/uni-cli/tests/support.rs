use std::path::PathBuf;

/// Locate the CLI binary at runtime first, instead of retaining Cargo's
/// compile-time path. A copied or relocated target directory can otherwise
/// leave `CARGO_BIN_EXE_uni` pointing at the old checkout.
///
/// The sibling lookup assumes the test executable sits in `target/*/deps`.
/// Since Rust 1.100 (2026-11-09) Cargo can build test executables under
/// `target/debug/build/<pkg>/<hash>/`, where no sibling `uni` exists, so the
/// compile-time path is the fallback rather than a panic.
pub fn bin() -> PathBuf {
    let name = format!("uni{}", std::env::consts::EXE_SUFFIX);
    let sibling = std::env::current_exe()
        .expect("test executable path")
        .parent()
        .and_then(|deps| deps.parent())
        .map(|dir| dir.join(&name));
    if let Some(binary) = sibling.filter(|path| path.is_file()) {
        return binary;
    }
    let compiled = PathBuf::from(env!("CARGO_BIN_EXE_uni"));
    assert!(
        compiled.is_file(),
        "CLI binary missing next to the test executable and at {}",
        compiled.display()
    );
    compiled
}

/// Find the workspace from the test process rather than its compilation path.
#[allow(dead_code)]
pub fn workspace_root() -> PathBuf {
    if let Ok(executable) = std::env::current_exe() {
        if let Some(root) = executable
            .parent()
            .and_then(|deps| deps.parent())
            .and_then(|profile| profile.parent())
            .and_then(|target| target.parent())
        {
            if root.join("schemas/uni.schema.json").is_file() {
                return root.to_path_buf();
            }
        }
    }
    let mut dir = std::env::current_dir().expect("test working directory");
    loop {
        if dir.join("schemas/uni.schema.json").is_file() {
            return dir;
        }
        if !dir.pop() {
            panic!("could not find the UNI workspace from the test directory");
        }
    }
}

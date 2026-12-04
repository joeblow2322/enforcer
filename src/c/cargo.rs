use {
    crate::t::Metadata,
    std::{env, process::Command},
};

// not-obvious: `cargo enforcer` runs with CARGO set to the cargo that launched it
pub fn metadata() -> Result<Metadata, String> {
    let cargo = env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let output = Command::new(cargo)
        .args(["metadata", "--no-deps", "--format-version", "1"])
        .output()
        .map_err(|e| format!("could not run cargo metadata: {e}"))?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_owned());
    }
    serde_json::from_slice(&output.stdout)
        .map_err(|e| format!("could not read cargo metadata: {e}"))
}

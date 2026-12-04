use {
    super::s::{EXISTING_SRC_DIRS, ROOT},
    std::process,
};

// not-obvious: with no src/ or tests/, every rule would check nothing and pass
pub fn require() {
    if !EXISTING_SRC_DIRS.is_empty() {
        return;
    }
    let root = ROOT.display();
    eprintln!("enforcer: {root} has a Cargo.toml but no src/ or tests/ to check");
    eprintln!(
        "to check the crates of a Cargo workspace, add --workspace or -p <crate>"
    );
    process::exit(2)
}

use {
    super::{args, cnst::MEMBER_VAR},
    crate::s::ROOT,
    std::{env, fs},
};

pub fn selection(args: &mut Vec<String>) -> Result<Option<Vec<String>>, String> {
    let (packages, whole) = args::take(args)?;
    Ok(_wanted(&packages, whole).then_some(packages))
}

fn _wanted(packages: &[String], whole: bool) -> bool {
    if env::var_os(MEMBER_VAR).is_some() {
        return false;
    }
    whole || !packages.is_empty() || _virtual_root()
}

// not-obvious: a manifest with a workspace and no package is cargo's definition of a
// virtual workspace root, so reading it saves a `cargo metadata` call on plain runs
fn _virtual_root() -> bool {
    let Ok(text) = fs::read_to_string(ROOT.join("Cargo.toml")) else {
        return false;
    };
    let Ok(manifest) = toml::from_str::<toml::Table>(&text) else {
        return false;
    };
    manifest.contains_key("workspace") && !manifest.contains_key("package")
}

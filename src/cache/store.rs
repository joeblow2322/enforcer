use {
    crate::{c::cargo, s::ROOT},
    std::{
        fs,
        hash::{DefaultHasher, Hash, Hasher},
        path::{Path, PathBuf},
    },
};

pub fn path() -> Option<PathBuf> {
    let metadata = cargo::metadata().ok()?;
    let mut hasher = DefaultHasher::new();
    ROOT.hash(&mut hasher);
    let name = format!("{:016x}", hasher.finish());
    Some(metadata.target_directory.join("enforcer").join(name))
}

pub fn holds(path: &Path, key: u64) -> bool {
    fs::read_to_string(path).is_ok_and(|stored| stored == _text(key))
}

pub fn record(path: &Path, key: u64, any_failed: bool) {
    if any_failed {
        let _ = fs::remove_file(path);
        return;
    }
    if let Some(dir) = path.parent()
        && fs::create_dir_all(dir).is_ok()
    {
        let _ = fs::write(path, _text(key));
    }
}

fn _text(key: u64) -> String {
    format!("{key:016x}")
}

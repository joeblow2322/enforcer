use {
    crate::{s::ROOT, t::Command},
    std::{
        env, fs,
        hash::{DefaultHasher, Hash, Hasher},
        path::{Path, PathBuf},
    },
};

pub fn of(commands: &[Command]) -> Option<u64> {
    let mut hasher = DefaultHasher::new();
    _exe().ok()?.hash(&mut hasher);
    for command in commands {
        command.to_string().hash(&mut hasher);
    }
    fs::read(ROOT.join("enforcer.toml")).ok().hash(&mut hasher);
    for (rel, is_dir) in _entries()? {
        (&rel, is_dir).hash(&mut hasher);
        if !is_dir {
            fs::read(ROOT.join(&rel)).ok()?.hash(&mut hasher);
        }
    }
    Some(hasher.finish())
}

fn _exe() -> std::io::Result<(PathBuf, u64, std::time::SystemTime)> {
    let exe = env::current_exe()?;
    let metadata = fs::metadata(&exe)?;
    Ok((exe, metadata.len(), metadata.modified()?))
}

// not-obvious: folders are hashed too, as some rules walk folders, not only files
fn _entries() -> Option<Vec<(PathBuf, bool)>> {
    let mut entries = Vec::new();
    for dir_name in ["src", "tests"] {
        let dir = ROOT.join(dir_name);
        if dir.is_dir() {
            _walk(&dir, &mut entries)?;
        }
    }
    entries.sort();
    Some(entries)
}

fn _walk(dir: &Path, entries: &mut Vec<(PathBuf, bool)>) -> Option<()> {
    for entry in fs::read_dir(dir).ok()? {
        let path = entry.ok()?.path();
        let is_dir = path.is_dir();
        entries.push((
            path.strip_prefix(ROOT.as_path()).ok()?.to_path_buf(),
            is_dir,
        ));
        if is_dir {
            _walk(&path, entries)?;
        }
    }
    Some(())
}

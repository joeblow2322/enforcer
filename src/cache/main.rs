use {
    super::{key, store, switch},
    crate::{s::FILE_CONFIG, t::Command},
    std::path::PathBuf,
};

// not-obvious: returns None, without running `check`, when nothing the rules read
// has changed since the crate last passed
pub fn unless_unchanged(
    commands: &[Command],
    check: fn(&[Command]) -> bool,
) -> Option<bool> {
    let entry = _entry(commands);
    if let Some((path, key)) = &entry
        && store::holds(path, *key)
    {
        return None;
    }
    let any_failed = check(commands);
    if let Some((path, key)) = &entry {
        store::record(path, *key, any_failed);
    }
    Some(any_failed)
}

fn _entry(commands: &[Command]) -> Option<(PathBuf, u64)> {
    if FILE_CONFIG.debug || !switch::enabled() {
        return None;
    }
    Some((store::path()?, key::of(commands)?))
}

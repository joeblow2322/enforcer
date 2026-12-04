use {
    super::s::{EXISTING_SRC_DIRS, ROOT},
    std::path::Path,
};

pub fn missing_at() -> Option<&'static Path> {
    EXISTING_SRC_DIRS.is_empty().then(|| ROOT.as_path())
}

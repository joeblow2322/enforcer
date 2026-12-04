use {
    super::path,
    crate::s::{EXISTING_SRC_DIRS, ROOT},
    std::{
        cell::RefCell,
        collections::HashMap,
        fs,
        path::{Path, PathBuf},
    },
};

thread_local! {
    static PARSED: RefCell<HashMap<PathBuf, &'static syn::File>> =
        RefCell::new(HashMap::new());
}

pub fn all() -> Vec<PathBuf> {
    let mut paths = Vec::new();
    for dir_name in EXISTING_SRC_DIRS.iter() {
        paths.extend(rs(dir_name));
    }
    paths
}

pub fn rs(dir_name: &str) -> Vec<PathBuf> {
    let dir = ROOT.join(dir_name);
    let pattern = format!("{}/**/*.rs", dir.to_string_lossy().replace('\\', "/"));
    glob::glob(&pattern)
        .expect("invalid glob")
        .filter_map(|p| p.ok())
        .filter(|p| !path::ignored(p))
        .collect()
}

// not-obvious: every rule walks every file, so each file is parsed once per
// process and its AST is leaked to live for the rest of the run; `write` drops
// a rewritten file's AST so the next call parses the new contents
pub fn ast_parse(path: &Path) -> &'static syn::File {
    PARSED.with_borrow_mut(|parsed| {
        *parsed
            .entry(path.to_path_buf())
            .or_insert_with(|| Box::leak(Box::new(_parse(path))))
    })
}

pub fn write(path: &Path, contents: String) {
    fs::write(path, contents).expect("failed to write file");
    PARSED.with_borrow_mut(|parsed| parsed.remove(path));
}

pub fn lines(path: &Path) -> usize {
    fs::read_to_string(path)
        .map(|contents| contents.lines().count())
        .unwrap_or(0)
}

fn _parse(path: &Path) -> syn::File {
    let source = fs::read_to_string(path).expect("failed to read file");
    syn::parse_file(&source).expect("failed to parse file")
}

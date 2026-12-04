use std::path::PathBuf;

pub struct Member {
    pub name: String,
    pub dir: PathBuf,
}

pub struct Finished {
    pub code: i32,
    pub stdout: String,
    pub stderr: String,
}

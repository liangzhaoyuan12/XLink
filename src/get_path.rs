use std::env;
use std::path::PathBuf;

#[cfg(not(debug_assertions))]
pub fn get_path() -> PathBuf {
    let path = env::current_exe()
        .expect("Failed to get current executable path")
        .parent()
        .expect("Executable path has no parent directory")
        .to_path_buf();
    return path;
}

#[cfg(debug_assertions)]
pub fn get_path() -> PathBuf {
    let path = env::current_dir().expect("Failed to get current directory");
    return path;
}
//! The copy in `project-harness/`, as a table of paths and texts inside the program.
use std::fmt::Write;
use std::path::{Path, PathBuf};
use std::{env, fs};

fn main() {
    println!("cargo:rerun-if-changed=project-harness");
    let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("project-harness");
    let mut files = vec![];
    walk(&root, &mut files);
    files.sort();
    let mut table = String::from("&[\n");
    for file in files {
        println!("cargo:rerun-if-changed={}", file.display());
        let name = file.strip_prefix(&root).unwrap().to_str().unwrap().replace('\\', "/");
        writeln!(table, "({name:?}, include_str!({:?})),", file.to_str().unwrap()).unwrap();
    }
    table.push(']');
    fs::write(PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("copy.rs"), table).unwrap();
}

fn walk(folder: &Path, files: &mut Vec<PathBuf>) {
    for one in fs::read_dir(folder).unwrap() {
        let path = one.unwrap().path();
        if path.is_dir() { walk(&path, files) } else { files.push(path) }
    }
}

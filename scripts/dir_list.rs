use std::{env, fs, path::Path};

fn main() {
    let path = env::args().nth(1).unwrap_or_else(|| ".".to_string());
    let dir = Path::new(&path);
    
    println!("Directory contents {}:", dir.display());
    for entry in fs::read_dir(dir).expect("Couldn't read the directory") {
        let entry = entry.expect("Element reading error");
        let file_name = entry.file_name();
        println!("- {}", file_name.to_string_lossy());
    }
}
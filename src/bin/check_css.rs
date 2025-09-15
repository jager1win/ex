use std::collections::HashSet;
use std::fs;
use std::env;
use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();
    // return help
    if args.iter().any(|a| a == "-h" || a == "--help" || a == "h") {
        print_help();
        return Ok(());
    }
    // 1. Автоматически ищем файл стилей
    let css_path = find_css_file().unwrap_or_else(|| {
        eprintln!("CSS file not found (styles.css or styles.scss)");
        std::process::exit(1);
    });

    println!("🔍 Analyzing CSS: {}", css_path);
    println!("📁 Looking for classes in: src/");

    // 2. Читаем и парсим CSS
    let css_content = fs::read_to_string(&css_path)?;
    let css_classes = extract_classes_from_css(&css_content);
    println!("Found {} classes in CSS.", css_classes.len());

    // 3. Рекурсивно анализируем все Rust-файлы в src/
    let mut used_classes = HashSet::new();
    find_and_analyze_rust_files("src", &mut used_classes)?;
    
    println!("Found {} class mentions in Rust.", used_classes.len());

    // 4. Find unused & undefined classes
    let unused_classes: Vec<_> = css_classes
        .difference(&used_classes)
        .map(|s| s.as_str())
        .collect();

    if unused_classes.is_empty() {
        println!("🎉 No unused CSS classes found!");
    } else {
        println!("❌ Found {} potentially unused classes:", unused_classes.len());
        for class in unused_classes {
            println!("  .{}", class);
        }
    }

    let undefined_classes: Vec<_> = used_classes
        .difference(&css_classes)
        .map(|s| s.as_str())
        .collect();

    if !undefined_classes.is_empty() {
        println!("⚠️  Found {} potentially undefined classes (typos?):", undefined_classes.len());
        for class in undefined_classes {
            println!("  .{}", class);
        }
    }

    Ok(())
}

// Extracts class names from CSS using a simple regex
fn extract_classes_from_css(css: &str) -> HashSet<String> {
    // find only valid CSS class selectors
    let re = regex::Regex::new(r"\.([a-zA-Z_][a-zA-Z0-9_-]*)").unwrap();
    re.captures_iter(css)
        .map(|cap| cap[1].to_string())
        .collect()
}

// Extracts class names from the Leptos Rust code, searching for strings with `class=`
fn extract_classes_from_rs(rs_code: &str) -> HashSet<String> {
    let mut classes = HashSet::new();
    
    // 1. Ищем обычные строковые литералы: class="class1 class2"
    let re_literal = regex::Regex::new(r#"class\s*=\s*["']([^"']+)["']"#).unwrap();
    for cap in re_literal.captures_iter(rs_code) {
        for class_name in cap[1].split_whitespace() {
            classes.insert(class_name.to_string());
        }
    }
    
    // 2. Ищем Leptos-синтаксис: class:some-class=move || condition
    let re_leptos = regex::Regex::new(r#"class:([a-zA-Z0-9_-]+)\s*="#).unwrap();
    for cap in re_leptos.captures_iter(rs_code) {
        classes.insert(cap[1].to_string());
    }
    
    classes
}

// Автоматически ищет файл стилей в корне
fn find_css_file() -> Option<String> {
    let candidates = ["styles.css", "styles.scss", "input.css"];
    
    for candidate in candidates {
        if Path::new(candidate).exists() {
            return Some(candidate.to_string());
        }
    }
    None
}

// Рекурсивно ищет все Rust-файлы в директории
fn find_and_analyze_rust_files(dir: &str, classes: &mut HashSet<String>) -> Result<(), Box<dyn std::error::Error>> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        
        if path.is_dir() {
            // Рекурсивно обходим поддиректории
            find_and_analyze_rust_files(path.to_str().unwrap(), classes)?;
        } else if path.extension().and_then(|s| s.to_str()) == Some("rs") {
            // Анализируем Rust-файлы
            let content = fs::read_to_string(&path)?;
            let file_classes = extract_classes_from_rs(&content);
            classes.extend(file_classes);
        }
    }
    Ok(())
}

fn print_help() {
    println!("check_css - Find unused CSS classes in Leptos/Tauri projects\n");
    println!("  -h, --help, h                  Print this help message");
    println!("Usage: check_css");
    println!("No options needed - just run it in project root\n");
    println!("Auto-finds: styles.css/scss & input.css & all Rust files in src/");
    println!("Supports: class=\"...\" and Leptos class:name= syntax");
    println!("⚠️  NOTE: Doesn't work with Tailwind CSS!");
}
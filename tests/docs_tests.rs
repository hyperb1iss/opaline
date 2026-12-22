//! Keeps the docs site and the doctest registry in step.

use std::fs;
use std::path::{Path, PathBuf};

fn markdown_pages(dir: &Path, found: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).expect("readable docs dir").flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with('.') || name == "node_modules" {
            continue;
        }
        if path.is_dir() {
            markdown_pages(&path, found);
        } else if path.extension().is_some_and(|e| e == "md") {
            found.push(path);
        }
    }
}

#[test]
fn every_page_with_rust_snippets_is_doctested() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let registry = fs::read_to_string(root.join("src/doc_pages.rs")).expect("registry exists");

    let mut pages = vec![root.join("README.md")];
    markdown_pages(&root.join("docs"), &mut pages);

    let missing: Vec<String> = pages
        .iter()
        .filter(|page| {
            fs::read_to_string(page)
                .expect("readable page")
                .contains("```rust")
        })
        .map(|page| {
            page.strip_prefix(root)
                .expect("page lives in the repo")
                .to_string_lossy()
                .replace('\\', "/")
        })
        .filter(|page| !registry.contains(&format!("\"{page}\"")))
        .collect();

    assert!(
        missing.is_empty(),
        "add these pages to src/doc_pages.rs so their snippets compile: {missing:?}"
    );
}

#[cfg(feature = "builtin-themes")]
#[test]
fn every_builtin_is_listed_in_the_theme_docs() {
    let themes = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/themes");
    let listed: String = ["community.md", "silkcircuit.md"]
        .map(|page| fs::read_to_string(themes.join(page)).expect("readable page"))
        .concat();

    let missing: Vec<&str> = opaline::builtins::builtin_names()
        .iter()
        .map(|&(id, _)| id)
        .filter(|id| !listed.contains(&format!("`{id}`")) && !listed.contains(&format!("\"{id}\"")))
        .collect();
    assert!(missing.is_empty(), "undocumented builtins: {missing:?}");
}

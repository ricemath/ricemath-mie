//! Link check of the README and the guide pages: it follows links to files outside the package, so it runs in
//! the repository only (it is not in the package `include` of `Cargo.toml`).
#![cfg(test)]

#[test]
fn readme_and_guide_links_resolve_and_index_covers_tasks() {
    // Given README task links, when checked, then each has a page and an index entry.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let readme = std::fs::read_to_string(root.join("README.md")).unwrap();
    let index = std::fs::read_to_string(root.join("docs/guide/index.md")).unwrap();
    assert!(index.contains("## Which function do I need?"));
    for tail in readme.split("](docs/guide/").skip(1) {
        let (page, _) = tail.split_once(')').unwrap();
        if page != "index.md" {
            assert!(index.contains(&format!("]({page})")), "{page}");
        }
    }
    // Given README and every guide, when following links, then targets stay in the repo and exist.
    let mut pages = vec![root.join("README.md")];
    pages.extend(
        std::fs::read_dir(root.join("docs/guide"))
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.extension().is_some_and(|ext| ext == "md")),
    );
    for page in pages {
        let source = std::fs::read_to_string(&page).unwrap();
        for tail in source.split("](").skip(1) {
            let (link, _) = tail.split_once(')').unwrap();
            if link.starts_with("https://") {
                continue; // an absolute link to the project page
            }
            let target = link.split('#').next().unwrap();
            let path = if target.is_empty() {
                page.clone()
            } else {
                page.parent().unwrap().join(target)
            };
            let resolved = path
                .canonicalize()
                .unwrap_or_else(|error| panic!("{}: {link}: {error}", page.display()));
            assert!(resolved.starts_with(root), "{}: {link}", page.display());
        }
    }
}

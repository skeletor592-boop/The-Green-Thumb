//! `cargo run -p api_docs` writes `docs/api`: the public face of every engine crate, taken
//! from its source. Run it after changing anything public in `crates/`.

fn main() -> std::io::Result<()> {
    let folder = api_docs::repository().join(api_docs::DOCS_FOLDER);
    // Pages of crates that are no more must not stay behind.
    if folder.exists() {
        std::fs::remove_dir_all(&folder)?;
    }
    std::fs::create_dir_all(&folder)?;
    for page in api_docs::pages() {
        println!("{}/{}: {} lines", api_docs::DOCS_FOLDER, page.file_name, page.markdown.lines().count());
        std::fs::write(folder.join(page.file_name), page.markdown)?;
    }
    Ok(())
}

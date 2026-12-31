#[test]
fn the_api_docs_say_what_the_code_does() {
    let folder = api_docs::repository().join(api_docs::DOCS_FOLDER);
    for page in api_docs::pages() {
        let written = std::fs::read_to_string(folder.join(&page.file_name)).unwrap_or_default();
        assert!(written == page.markdown, "docs/api/{} is out of date: run `cargo run -p api_docs`", page.file_name);
    }
}

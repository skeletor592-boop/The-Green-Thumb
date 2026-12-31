//! Gives the Windows program its icon and its name, as Explorer and the taskbar show them.

/// Made from `packaging/sill.png`, in every size Windows asks for.
const ICON: &str = "../../packaging/sill.ico";

fn main() {
    println!("cargo::rerun-if-changed={ICON}");
    println!("cargo::rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_OS").is_ok_and(|os| os == "windows") {
        let made = winresource::WindowsResource::new()
            .set_icon(ICON)
            .set("ProductName", "The Green Thumb")
            .set("FileDescription", "The Green Thumb")
            .compile();
        // Without the tool for it the game is only plainer.
        if let Err(e) = made {
            println!("cargo::warning=no icon in the program: {e}");
        }
    }
}

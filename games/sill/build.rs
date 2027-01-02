//! Gives the Windows program its icon and its name, as Explorer and the taskbar show them, and every program its
//! build number.

/// Made from `packaging/sill.png`, in every size Windows asks for.
const ICON: &str = "../../packaging/sill.ico";

/// How many commits there are: it goes up by itself, and is the same for everybody who builds the same source.
fn build_number() -> Option<String> {
    let git = |args: &[&str]| {
        let said = std::process::Command::new("git").args(args).output().ok().filter(|o| o.status.success())?;
        Some(String::from_utf8(said.stdout).ok()?.trim().to_string())
    };
    // (Every commit adds a line there.)
    if let Some(log) = git(&["rev-parse", "--git-path", "logs/HEAD"]) {
        println!("cargo::rerun-if-changed={log}");
    }
    // A copy with only the newest commits cannot tell.
    (git(&["rev-parse", "--is-shallow-repository"])? == "false").then(|| git(&["rev-list", "--count", "HEAD"])).flatten()
}

fn main() {
    println!("cargo::rustc-env=BUILD_NUMBER={}", build_number().unwrap_or_else(|| "UNKNOWN".into()));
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

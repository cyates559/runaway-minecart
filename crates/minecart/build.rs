//! Two jobs at build time:
//!
//! 1. The app icon in minecart.exe on Windows: `assets/icon/minecart.ico`, made by
//!    `scripts/make-icons.ps1` (user, 2026-12-17). Other targets build nothing here.
//! 2. The build's identity (RETRO "review-r10" item 2: which build a play-test note came from
//!    was worked out from file times, and the user once thought they were on an old build):
//!    the commit and the time of the build, compiled in as `MINECART_BUILD_COMMIT` and
//!    `MINECART_BUILD_EPOCH` (`src/build_info.rs` reads them), so the shipped exe, which has
//!    no checkout beside it, still knows. `MINECART_BUILD_COMMIT` set in the environment wins
//!    (a build from a source archive without `.git`).

use std::process::Command;

fn git(args: &[&str]) -> Option<String> {
    let out = Command::new("git").args(args).output().ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
}

fn main() {
    let ico = "../../assets/icon/minecart.ico";
    println!("cargo:rerun-if-changed={ico}");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon(ico);
        if let Err(e) = res.compile() {
            // A machine without the Windows SDK's rc.exe still builds the game, without the icon.
            println!("cargo:warning=minecart.exe is built without its icon: {e}");
        }
    }

    // The commit, with a mark when tracked files differ from it (a pane's build mid-work).
    println!("cargo:rerun-if-env-changed=MINECART_BUILD_COMMIT");
    let commit = std::env::var("MINECART_BUILD_COMMIT")
        .ok()
        .filter(|c| !c.is_empty())
        .or_else(|| {
            let hash = git(&["rev-parse", "--short=9", "HEAD"])?;
            let dirty = git(&["status", "--porcelain", "--untracked-files=no"])
                .is_some_and(|s| !s.is_empty());
            Some(if dirty {
                format!("{hash} + uncommitted changes")
            } else {
                hash
            })
        })
        .unwrap_or_else(|| "unknown".to_string());
    let epoch = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    println!("cargo:rustc-env=MINECART_BUILD_COMMIT={commit}");
    println!("cargo:rustc-env=MINECART_BUILD_EPOCH={epoch}");
    // Run again whenever the exe would change: a source file of the three crates, the lock
    // file, or HEAD moving (a commit, a checkout, a pull; `logs/HEAD` gains a line each time).
    // Not on every build: that would recompile the app crate when nothing changed.
    for path in [
        "src",
        "../minecart_gen/src",
        "../minecart_sim/src",
        "../../Cargo.lock",
        "../../Cargo.toml",
    ] {
        println!("cargo:rerun-if-changed={path}");
    }
    for name in ["HEAD", "logs/HEAD"] {
        if let Some(path) = git(&["rev-parse", "--git-path", name]) {
            if std::path::Path::new(&path).exists() {
                println!("cargo:rerun-if-changed={path}");
            }
        }
    }
}

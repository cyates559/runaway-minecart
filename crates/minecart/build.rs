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
//! 3. How far the build is from the last release (RETRO "impl-r10-5" item 9b: the user asked
//!    to release what was already out): `MINECART_BUILD_RELEASE`, "33 commits past v0.5.0,
//!    game code changed: yes", from `git describe` and a diff of the game's files against the
//!    tag. Empty when git or the tags are missing.

use std::process::Command;

fn git(args: &[&str]) -> Option<String> {
    let out = Command::new("git").args(args).output().ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// What the game is built from: a change outside these paths (notes, the site, scripts) does
/// not change the exe. `:/` is git's "from the top of the checkout".
const GAME_PATHS: [&str; 5] = [
    ":/crates",
    ":/assets",
    ":/Cargo.toml",
    ":/Cargo.lock",
    ":/rust-toolchain.toml",
];

/// "33 commits past v0.5.0, game code changed: yes", or "release v0.5.0 exactly" for a build
/// of the tagged commit with the game's files untouched. `None` without git or without a
/// release tag (a shallow clone, a source archive).
fn release_words() -> Option<String> {
    let desc = git(&["describe", "--tags", "--long", "--match", "v[0-9]*", "HEAD"])?;
    // "v0.5.0-33-ga5e2501c1": the tag may hold dashes, the last two fields never do.
    let mut parts = desc.rsplitn(3, '-');
    let (_hash, count, tag) = (parts.next()?, parts.next()?, parts.next()?);
    let count: u32 = count.parse().ok()?;
    // The files on disk against the tag, so uncommitted game changes count too.
    let mut args = vec!["diff", "--quiet", tag, "--"];
    args.extend(GAME_PATHS);
    let changed = match Command::new("git").args(&args).status().ok()?.code()? {
        0 => false,
        1 => true,
        _ => return None,
    };
    Some(if count == 0 && !changed {
        format!("release {tag} exactly")
    } else {
        format!(
            "{count} commit{} past {tag}, game code changed: {}",
            if count == 1 { "" } else { "s" },
            if changed { "yes" } else { "no" }
        )
    })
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
    println!("cargo:rerun-if-env-changed=MINECART_BUILD_RELEASE");
    let release = std::env::var("MINECART_BUILD_RELEASE")
        .ok()
        .or_else(release_words)
        .unwrap_or_default();
    println!("cargo:rustc-env=MINECART_BUILD_RELEASE={release}");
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
    // A new release tag changes the release words (loose tags, or packed ones).
    for name in ["HEAD", "logs/HEAD", "refs/tags", "packed-refs"] {
        if let Some(path) = git(&["rev-parse", "--git-path", name]) {
            if std::path::Path::new(&path).exists() {
                println!("cargo:rerun-if-changed={path}");
            }
        }
    }
}

//! Which build this is (RETRO "review-r10" item 2): the commit and the build time that
//! `build.rs` compiled in. The tester notes write it into the first line of `game.log` and the
//! header of `notes.md`, so a pane reading a play-test knows what was played without comparing
//! file times, and `minecart_gen`'s replay tool prints it.

/// The commit the exe was built from, nine hex digits, with " + uncommitted changes" when
/// tracked files differed from it; "unknown" when the build had no git.
pub const COMMIT: &str = env!("MINECART_BUILD_COMMIT");

/// When the build script last ran (it runs whenever a source file or HEAD changes), seconds
/// since 1970.
pub const EPOCH: &str = env!("MINECART_BUILD_EPOCH");

/// The build time on this machine's clock, "2026-12-18 22:40".
pub fn built_at() -> String {
    EPOCH
        .parse::<i64>()
        .ok()
        .and_then(|secs| chrono::DateTime::from_timestamp(secs, 0))
        .map(|utc| {
            utc.with_timezone(&chrono::Local)
                .format("%Y-%m-%d %H:%M")
                .to_string()
        })
        .unwrap_or_else(|| "at an unknown time".to_string())
}

/// "0.4.0, commit 37928dd1a, built 2026-12-18 22:40".
pub fn words() -> String {
    format!(
        "{}, commit {COMMIT}, built {}",
        env!("CARGO_PKG_VERSION"),
        built_at()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_build_knows_its_commit_and_time() {
        // In a checkout the commit is hex (with or without the uncommitted mark); only a build
        // without git says "unknown".
        let hash = COMMIT.split(' ').next().unwrap();
        assert!(
            hash == "unknown" || (hash.len() >= 7 && hash.chars().all(|c| c.is_ascii_hexdigit())),
            "{COMMIT}"
        );
        // Built after this code was written (2026-12-18) and not in the future.
        let secs: u64 = EPOCH.parse().unwrap();
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        assert!(secs > 1_797_000_000 && secs <= now + 60, "{secs} vs {now}");
        let w = words();
        assert!(w.starts_with(env!("CARGO_PKG_VERSION")), "{w}");
        assert!(w.contains(", commit ") && w.contains(", built 20"), "{w}");
    }
}

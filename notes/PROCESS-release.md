# Releases and the website

For a pane that cuts a release or works on `site/`. The index is `notes/PROCESS.md`.

## The public repo

- https://github.com/cyates559/runaway-minecart, public, 0BSD (`LICENSE`, `README.md` with the player controls; the Cargo manifest's `license` is `0BSD`). The remote is named `github`; `scripts\push.ps1` pushes to it and to `zeus`.
- **Nothing private goes into tracked files:** no play-test sessions (`notes/playtest/` is ignored), no credentials, and machine details only as far as the PROCESS files already have them (LAN addresses and the `fatbu` login; the user accepted that).
- A push to GitHub runs CI (tests and clippy `-D warnings` on windows-latest; the new mine's tests, `same-mine`, on Linux and macOS). Job logs need admin rights through the API; the job page in Chrome shows them without signing in. **Status checks without `gh`:** the anonymous API allows 60 requests an hour per address; read the release page HTML (`/releases/expanded_assets/<tag>`) or the Actions page in Chrome instead.

## A release is a tag

1. In one commit: bump `version` in `Cargo.toml`, and in the website's Notepad move the lines under "Built, coming in the next release" to WORKING NOW. **The version is never bumped at any other time** (see "The site waits for the downloads").
2. `.\scripts\push.ps1`, then `git tag vX.Y.Z && git push github vX.Y.Z`.
3. `.github/workflows/release.yml` builds three downloads and makes the release only if all succeed:
   - Windows: `scripts\package.ps1` → `runaway-minecart-windows-x64.zip` (release exe, `assets/gamepad_mappings.txt`, `LICENSE`, `README.txt` for players).
   - macOS: `scripts/package-macos.sh <tag>` → `runaway-minecart-macos.zip`: a universal (arm64 + x86_64) `Runaway Minecart.app`, ad-hoc signed, **not notarized**, macOS 11+.
   - Linux (since 2026-12-19): `scripts/package-linux.sh <tag>` on `ubuntu-22.04` → `runaway-minecart-linux-x64.tar.gz`: one folder with the x86_64 binary, `assets/`, `LICENSE` and `README.txt`. 22.04 on purpose: the binary needs the build machine's glibc (2.35) or newer. v0.5.0's file was added to the release by hand after the tag.
   - The `release` job collects all three; the `site` job then starts the Pages workflow.
   A cold build takes 20 to 30 minutes; later ones use the cache. If a build fails, fix it, delete the tag and push it again (`git push github :refs/tags/vX.Y.Z && git push github vX.Y.Z`); the same if a tag pushed right after another push starts no run.
   **A job that is *cancelled* after 15 minutes without a step** found no free machine at GitHub (the Mac's, v0.6.0): leave the tag, `gh run rerun <run> --failed` runs only what is missing. The Mac build alone takes some 40 minutes.
- **Zip names carry no version.** The site's download buttons link `releases/latest/download/<name>`, so renaming a zip breaks the site. The version is on the README's first line and in the app's `Info.plist`.
- **Local packaging:** `.\scripts\package.ps1` writes the Windows zip into `dist\` (ignored); `scripts/package-macos.sh` on Cronus makes the Mac zip (Cronus is an Intel Mac: only the x86_64 slice runs there).
- **Testing the Linux build without a Linux desktop:** zeus has `xvfb` and `mesa-vulkan-drivers`. Copy the tar.gz to `~/minecart-linux-test/` there and run `smoke.sh` in a herdr space on the machine Zeus: the bot rides on a virtual screen, drawn by the processor at 2 to 3 fps, so it checks starting, drawing and saving, not speed. Untested on Linux: a real graphics card, gamepads, Wayland.
- **Unsigned builds.** Windows SmartScreen warns (*More info → Run anyway*). On macOS 15+ there is no right-click → Open: players use *System Settings → Privacy & Security → Open Anyway* or `xattr -dr com.apple.quarantine "Runaway Minecart.app"`. The player READMEs and the site say so. Code signing and notarization (a paid Apple Developer account the user does not have) are a later decision.
- **Where a shipped build writes** (`crates/minecart/src/paths.rs`): when the checkout the exe was built from is gone (a friend's machine), the gamepad mappings, F8 notes, *Copy tuning* and the pad log resolve next to the exe; a Mac `.app` writes to `~/Library/Application Support/Runaway Minecart/`. `MINECART_ROOT` overrides. A tester sends back their `notes\playtest\<session>` folder.
- **The build line** (first line of `game.log`, header of `notes.md`) names the version, the commit, how far the build is past the last release tag and whether game code changed since: read it before answering "is this released?".

## The website

- `site/` is deployed by `.github/workflows/pages.yml` on every push to GitHub `main` that touches `site/**`; `site/CNAME` holds `runawayminecart.com`. **A site change goes live only on the user's word for that change**, then check the live page after about 80 s.
- **Website work is done by Opus panes** (user, 2026-12-19; which Opus and what effort: ask, PROCESS rule zero), in a worktree of their own (`.\scripts\push.ps1 -Land` from there).
- The page is an early-2000s desktop: the wallpaper is `site/wallpaper.svg`, drawn by `python scripts/site_wallpaper.py`; the app icon and favicon come from `assets/icon/*.svg` via `scripts/make-icons.ps1`.
- **Download buttons** (Windows, macOS, Linux; the visitor's platform first) point at `releases/latest/download/<zip>`: a new tag updates them with no site change.
- **Screenshots:** `site/shots/01.jpg`… (1920×1080 JPEG, 100 to 230 KB each); `01.jpg` is the link preview. To change them, edit the files and the `SHOTS` list (captions, alt text) in `index.html`.
- **The features.txt Notepad** lists what works, what is in development and what is planned, in player words with no dates. The rule is in `CLAUDE.md`: a commit that finishes or changes an item updates its line in the same commit; a finished feature waits under IN DEVELOPMENT → "Built, coming in the next release"; only the release commit moves lines to WORKING NOW. **plan.txt** beside it is the player version of `notes/PLAN.md`: the two change in the same commit.
- **The site waits for the downloads.** The Pages workflow first runs `scripts/site-release-check.sh`, which asks whether all three downloads of the version in `Cargo.toml` can be downloaded. For a release commit they cannot yet, so the deploy is skipped (the run says *Site held*), and the Release workflow's last job starts Pages again once the release is up. A bumped version with no tag therefore holds every site deploy; *Run workflow* with `force` on the Pages workflow overrides.
- **DNS (GoDaddy):** `@` A → 185.199.108/109/110/111.153, `www` CNAME → `cyates559.github.io`, TXT `_github-pages-challenge-cyates559`. Enforce HTTPS is ticked in Settings → Pages.

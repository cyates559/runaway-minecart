//! The game draws with our fork of `wgpu` (the root `Cargo.toml`, `[patch.crates-io]`). Should Bevy
//! ask for another version of it, cargo goes back to the published one and only warns.

#[test]
fn the_game_draws_with_our_fork_of_the_graphics_library() {
    let lock = include_str!("../../../Cargo.lock").replace('\r', "");
    let of = |name: &str| {
        let named = format!("name = \"{name}\"\n");
        let mut found = lock.split("\n\n").filter(|p| p.contains(&named));
        let one = found.next().expect("it is in Cargo.lock");
        assert!(found.next().is_none(), "two versions of {name}");
        one.to_string()
    };
    for name in ["wgpu", "wgpu-core", "wgpu-hal", "wgpu-types", "naga"] {
        let own = "source = \"git+https://github.com/cyates559/wgpu?rev=";
        assert!(of(name).contains(own), "not from our fork: {}", of(name));
    }
}

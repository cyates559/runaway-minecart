//! Puts the app icon into minecart.exe on Windows: `assets/icon/minecart.ico`, made by
//! `scripts/make-icons.ps1` (user, 2026-12-17). Other targets build nothing here.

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
}

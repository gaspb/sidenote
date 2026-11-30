//! `sidenote setup herdr`: give sidenote its own name and icon in the herdr app, and its command
//! palette entries (Note: continue the latest, new, pick one). `sidenote update`.

use anyhow::Result;
use herdr_kit::herdr::{Installed, Mod, Program};
use herdr_kit::update::{Cargo, Releases};

const MOD: Mod = Mod {
    name: "sidenote",
    owner: "sidenote",
    files: &[("mod.json", include_str!("../assets/herdr-mod.json"))],
};

pub fn herdr() -> Result<()> {
    herdr_kit::herdr::setup(&Program {
        id: "sidenote",
        name: "Sidenote",
        icon_svg: include_str!("../assets/herdr-icon.svg"),
        tile: "#0e7490",
        matches: &["notes"],
    })?;
    match MOD.install()? {
        Installed::Written => println!(
            "added the palette entries: Note: continue the latest, Note: new, Note: pick one"
        ),
        Installed::Unchanged => println!("palette entries are up to date"),
        Installed::LeftAlone(why) => println!("palette entries: left as is, {why}"),
        Installed::NoHerdr => {}
    }
    Ok(())
}

/// `sidenote update`: the installer's updater, or cargo for a cargo install.
pub fn update() -> Result<()> {
    let releases = Releases::new("sidenote", "gaspb/sidenote", env!("CARGO_PKG_VERSION"));
    let status = releases.update(
        Cargo::Registry("sidenote"),
        "curl -fsSL https://gbsn.dev/sidenote | sh",
    )?;
    anyhow::ensure!(status.success(), "the update failed");
    Ok(())
}

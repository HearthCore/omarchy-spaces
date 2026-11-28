//! `space config`: the switches in `~/.config/omarchy-spaces/config.toml`, for
//! the settings panel and for scripts (see `docs/guide/configuration.md`).

use anyhow::Result;

use crate::config::Config;

/// Prints a switch's value, `true` or `false`, or all of them as `key = value`.
pub fn get(name: Option<String>) -> Result<()> {
    let config = Config::load_or_default();
    match name {
        Some(name) => println!("{}", config.get(&name)?),
        None => {
            for name in Config::SETTINGS {
                println!("{name} = {}", config.get(name)?);
            }
        }
    }
    Ok(())
}

/// Sets a switch, and prints what it is now.
pub fn set(name: String, value: bool) -> Result<()> {
    Config::set(&name, value)?;
    println!("{name} = {value}");
    Ok(())
}

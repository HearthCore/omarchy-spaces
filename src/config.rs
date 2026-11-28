//! `~/.config/omarchy-spaces/config.toml`, the global config: what Spaces
//! itself does. What Omarchy has a setting for, such as which terminal to
//! open, is Omarchy's to say (`launch.rs`).

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result, bail};
use serde::Deserialize;
use serde::de::IgnoredAny;

use crate::paths;

/// Settings that aren't ours: misspelled, or an older or newer Spaces'. Each
/// table takes its own, to warn of them; the rest of the file still counts.
type Unknown = BTreeMap<String, IgnoredAny>;

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Config {
    /// What comes back after a restart (`space restore`).
    pub restore: Restore,
    /// The sounds when an agent needs you (`sound.rs`).
    pub sounds: Sounds,
    /// Whether each monitor keeps a space of its own.
    pub monitors: Monitors,
    #[serde(flatten)]
    unknown: Unknown,
}

/// `[restore]`: whether the plugin restores on start, and what comes back.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default)]
pub struct Restore {
    /// Whether the plugin opens your last spaces again after a restart. `space
    /// restore` does either way.
    pub auto: bool,
    /// Whether a restart picks up the agents' conversations again.
    pub agents: bool,
    /// Whether a restart opens the browser's windows again, and so whether
    /// what they hold is saved.
    pub browsers: bool,
    #[serde(flatten)]
    unknown: Unknown,
}

impl Default for Restore {
    fn default() -> Self {
        Self {
            auto: true,
            agents: true,
            browsers: true,
            unknown: Unknown::new(),
        }
    }
}

/// `[monitors]`: whether each monitor keeps a space of its own.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Monitors {
    /// Whether going to a space stays on the monitor you did it on. On, each
    /// monitor keeps a space of its own, as its workspaces are its own: one can
    /// sit on a dashboard while another moves through projects. Off (the
    /// default), every monitor follows into the same space, with a tab of its
    /// own in it.
    pub independent: bool,
    #[serde(flatten)]
    unknown: Unknown,
}

/// `[sounds]`: whether to play them, and files in place of the defaults.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Sounds {
    pub enabled: bool,
    /// When an agent finishes while you aren't looking.
    pub done: Option<String>,
    /// When an agent starts waiting for you.
    pub waiting: Option<String>,
    #[serde(flatten)]
    unknown: Unknown,
}

impl Config {
    /// Reads the config file, or the defaults when there is none, and leaves
    /// what the Hyprland side needs beside the state.
    pub fn load() -> Result<Self> {
        let config = Self::load_from(&paths::config_file())?;
        config.publish();
        Ok(config)
    }

    /// Reads the config file, warning and falling back to defaults when it
    /// can't be read.
    pub fn load_or_default() -> Self {
        Self::load().unwrap_or_else(|e| {
            eprintln!("space: warning: {e:#}");
            Self::default()
        })
    }

    pub fn load_from(path: &Path) -> Result<Self> {
        match fs::read_to_string(path) {
            Ok(text) => {
                let config: Self = toml::from_str(&text)
                    .with_context(|| format!("can't read {}", paths::tilde(path)))?;
                for setting in config.unknown() {
                    eprintln!(
                        "space: warning: there's no setting '{setting}', in {}",
                        paths::tilde(path)
                    );
                }
                Ok(config)
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e).with_context(|| format!("can't read {}", paths::tilde(path))),
        }
    }

    /// The settings `space config` reads and writes, by their dotted name:
    /// the switches, nothing that takes a path or a table.
    pub const SETTINGS: [&'static str; 5] = [
        "restore.auto",
        "restore.agents",
        "restore.browsers",
        "sounds.enabled",
        "monitors.independent",
    ];

    /// A setting's value, by its dotted name.
    pub fn get(&self, name: &str) -> Result<bool> {
        Ok(match name {
            "restore.auto" => self.restore.auto,
            "restore.agents" => self.restore.agents,
            "restore.browsers" => self.restore.browsers,
            "sounds.enabled" => self.sounds.enabled,
            "monitors.independent" => self.monitors.independent,
            other => bail!("there's no switch called '{other}'"),
        })
    }

    /// Writes one switch into the file, leaving the rest of it as it is, and
    /// reads it back through `load()`: a name it doesn't know is refused there,
    /// and what the Hyprland side reads is written again.
    pub fn set(name: &str, value: bool) -> Result<()> {
        let path = paths::config_file();
        let text = fs::read_to_string(&path).unwrap_or_default();
        let (table, key) = name
            .split_once('.')
            .with_context(|| format!("'{name}' isn't a switch"))?;
        if !Self::SETTINGS.contains(&name) {
            bail!("there's no switch called '{name}'");
        }
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir).with_context(|| format!("can't make {}", paths::tilde(dir)))?;
        }
        fs::write(&path, write_switch(&text, table, key, value))
            .with_context(|| format!("can't write {}", paths::tilde(&path)))?;
        Self::load()?;
        Ok(())
    }

    /// Leaves the settings the Lua in Hyprland can't read where it can find
    /// them: it has no TOML parser, so whether each monitor keeps a space of
    /// its own is a file beside the state, there or not.
    fn publish(&self) {
        let marker = paths::state_dir().join("independent");
        let _ = if self.monitors.independent {
            fs::create_dir_all(paths::state_dir()).and_then(|_| fs::write(&marker, b""))
        } else {
            fs::remove_file(&marker).or(Ok(()))
        };
    }

    /// The settings that aren't ours, as `sounds.bell`.
    fn unknown(&self) -> Vec<String> {
        [
            ("", &self.unknown),
            ("restore.", &self.restore.unknown),
            ("sounds.", &self.sounds.unknown),
            ("monitors.", &self.monitors.unknown),
        ]
        .into_iter()
        .flat_map(|(table, unknown)| unknown.keys().map(move |key| format!("{table}{key}")))
        .collect()
    }
}

/// `text` with `key` under `[table]` set to `value`, and everything else in it
/// as it was: the comment above it, the other tables, the order of things. A
/// key that isn't there is put at the end of its table, and a table that isn't
/// there at the end of the file.
fn write_switch(text: &str, table: &str, key: &str, value: bool) -> String {
    let line = format!("{key} = {value}");
    let mut lines: Vec<String> = text.lines().map(str::to_string).collect();
    let header = format!("[{table}]");
    let at = lines.iter().position(|l| l.trim() == header);

    let Some(mut start) = at else {
        if !lines.is_empty() && lines.last().is_some_and(|l| !l.trim().is_empty()) {
            lines.push(String::new());
        }
        lines.push(header);
        lines.push(line);
        return format!("{}\n", lines.join("\n"));
    };

    // Its own line, or a value after it among its table's.
    start += 1;
    let mut end = start;
    while end < lines.len() && !lines[end].trim_start().starts_with('[') {
        end += 1;
    }
    let found = (start..end).find(|&i| {
        lines[i]
            .split('=')
            .next()
            .is_some_and(|k| k.trim() == key)
    });
    match found {
        Some(i) => lines[i] = line,
        None => {
            // At the end of the table, past any blank line that ends it.
            let mut at = end;
            while at > start && lines[at - 1].trim().is_empty() {
                at -= 1;
            }
            lines.insert(at, line);
        }
    }
    format!("{}\n", lines.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(text: &str) -> Result<Config> {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");
        fs::write(&path, text).unwrap();
        Config::load_from(&path)
    }

    #[test]
    fn missing_file_gives_defaults() {
        let dir = tempfile::tempdir().unwrap();
        let config = Config::load_from(&dir.path().join("config.toml")).unwrap();
        let restore = config.restore;
        assert!(restore.auto && restore.agents && restore.browsers);
        assert!(!config.sounds.enabled, "no new noises unless you ask");
    }

    #[test]
    fn reads_restore() {
        let restore = read("[restore]\nbrowsers = false\n").unwrap().restore;
        assert!(restore.auto && restore.agents && !restore.browsers);

        let restore = read("[restore]\nauto = false\nagents = false\n")
            .unwrap()
            .restore;
        assert!(!restore.auto && !restore.agents && restore.browsers);
    }

    #[test]
    fn reads_sounds() {
        let sounds = read("[sounds]\nenabled = true\ndone = \"~/ding.oga\"\n")
            .unwrap()
            .sounds;
        assert!(sounds.enabled);
        assert_eq!(sounds.done.as_deref(), Some("~/ding.oga"));
        assert_eq!(sounds.waiting, None);
    }

    #[test]
    fn reads_monitors() {
        assert!(!read("").unwrap().monitors.independent, "one space across the desk by default");
        let monitors = read("[monitors]\nindependent = true\n").unwrap().monitors;
        assert!(monitors.independent);
    }

    #[test]
    fn writes_a_switch_where_it_belongs() {
        // A table that isn't there goes last, with a blank line before it.
        assert_eq!(
            write_switch("", "monitors", "independent", true),
            "[monitors]\nindependent = true\n"
        );
        // A key that isn't there goes to the end of its own table.
        assert_eq!(
            write_switch("[restore]\nauto = true\n\n[sounds]\nenabled = false\n", "restore", "browsers", false),
            "[restore]\nauto = true\nbrowsers = false\n\n[sounds]\nenabled = false\n"
        );
        // One that is there is replaced, and the comments around it stay.
        assert_eq!(
            write_switch("# keep me\n[sounds]\n# and me\nenabled = false\n", "sounds", "enabled", true),
            "# keep me\n[sounds]\n# and me\nenabled = true\n"
        );
    }

    #[test]
    fn reads_a_switch_back_by_name() {
        let config = read("[monitors]\nindependent = true\n[sounds]\nenabled = true\n").unwrap();
        assert!(config.get("monitors.independent").unwrap());
        assert!(config.get("sounds.enabled").unwrap());
        assert!(config.get("restore.auto").unwrap(), "restore.auto is on by default");
        assert!(config.get("sounds.volume").is_err());
    }

    #[test]
    fn unknown_settings_leave_the_others_be() {
        let config = read(
            "roots = [\"~/dev\"]\n\
             [restore]\nbrowsers = false\napps = true\n\
             [sounds]\nenabled = true\nbell = { a = 1.5 }\n\
             [icons]\nsize = 2\n",
        )
        .unwrap();
        assert!(!config.restore.browsers && config.restore.auto);
        assert!(config.sounds.enabled);
        assert_eq!(
            config.unknown(),
            ["icons", "roots", "restore.apps", "sounds.bell"]
        );

        // A value of the wrong kind is still a mistake.
        assert!(read("[sounds]\nenabled = \"no\"\n").is_err());
    }
}

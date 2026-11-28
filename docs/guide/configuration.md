# Configuration

Spaces works without a config. To change something, make `~/.config/omarchy-spaces/config.toml`, with only the settings you want. These are all of them, as they are by default:

```toml
[restore]
auto = true       # open your spaces again after you log out or restart; `space restore` always does
agents = true     # with the agents' conversations that were in their terminals
browsers = true   # with your browser's windows; false also stops saving the pages you have open

[sounds]
enabled = false   # play a sound when an agent starts waiting for you, or finishes while you aren't looking
# done = "~/ding.oga"      # your own sounds, in place of the ones it comes with;
# waiting = "~/dong.oga"   # a relative path is from the config's folder

[monitors]
independent = false  # each monitor keeps a space of its own; see "Several monitors" below
```

Changes count at once. A setting Spaces doesn't know gets a warning, and the others still count.

The switches are also in the sidebar: the gear under the search, which the expanded sidebar shows, and `space config get [name]` / `space config set name true|false` for the ones a script needs.

## Several monitors

By default every monitor is in the same space, each with a tab of its own in it: going to a space takes them all along. With `[monitors] independent = true` a space change stays on the monitor you made it on, so one screen can sit on a dashboard while another moves through projects. A monitor can also be left out of Spaces altogether — no rail down its edge, and its workspace its own — with the monitor switch above the search, which records it in `~/.local/state/omarchy-spaces/rail-hidden.json`.

See [Restoring your spaces](restore.md) and [Agent status](agent-status.md) for what these do.

## Terminal

Spaces opens the terminal you chose in Omarchy (`omarchy default terminal`).

Each Ghostty window gets a process of its own: from one process, Hyprland couldn't open it on the tab it's for. Other terminals have to open a process per window too, so use `foot` rather than `footclient`.

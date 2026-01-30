# zlauncher

A Zellij plugin for launching custom commands from a floating pane.

## Features

- Configurable list of commands
- Fuzzy search to filter commands
- Keyboard navigation (vim-style or arrow keys)
- Opens commands in new floating panes

## Building

### With Nix (recommended)

```bash
nix build
```

The plugin will be at `result/lib/zlauncher.wasm`.

### Development

With direnv:
```bash
direnv allow
cargo build --release
```

## Installation

```bash
nix build
cp result/lib/zlauncher.wasm ~/.config/zellij/plugins/
```

## Usage

Add a keybinding to your Zellij config (`~/.config/zellij/config.kdl`):

```kdl
keybinds {
    shared {
        bind "Ctrl Space" {
            LaunchOrFocusPlugin "https://github.com/misaelaguayo/zlauncher/releases/latest/download/zlauncher.wasm" {
                floating true

                // Use KDL raw string syntax r#"..."# for the JSON array
                commands r#"[{"name": "Build", "cmd": "cargo build"}, {"name": "Run", "cmd": "cargo run"}, {"name": "Test", "cmd": "cargo test"}]"#
            }
        }
    }
}
```

## Configuration

Commands are configured as a JSON array using KDL raw string syntax (`r#"..."#`):

```kdl
commands r#"[{"name": "Build", "cmd": "cargo build"}, {"name": "Run", "cmd": "cargo run"}]"#
```

Each command object has:
- `name`: Display name shown in the launcher
- `cmd`: The command to execute

## Controls

| Key | Action |
|-----|--------|
| `↑` / `k` | Move selection up |
| `↓` / `j` | Move selection down |
| `Enter` | Run selected command |
| `Esc` | Close plugin |
| Type | Filter commands |
| `Backspace` | Delete filter character |

## License

MIT

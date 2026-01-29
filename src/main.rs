use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use zellij_tile::prelude::*;

#[derive(Default, Serialize, Deserialize)]
struct Command {
    name: String,
    cmd: String,
}

#[derive(Default)]
struct State {
    commands: Vec<Command>,
    selected_index: usize,
    search_query: String,
    filtered_indices: Vec<usize>,
}

impl State {
    fn update_filtered_indices(&mut self) {
        if self.search_query.is_empty() {
            self.filtered_indices = (0..self.commands.len()).collect();
        } else {
            let query = self.search_query.to_lowercase();
            self.filtered_indices = self
                .commands
                .iter()
                .enumerate()
                .filter(|(_, command)| {
                    command.name.to_lowercase().contains(&query)
                        || command.cmd.to_lowercase().contains(&query)
                })
                .map(|(i, _)| i)
                .collect();
        }
    }

    fn get_selected_command(&self) -> Option<&Command> {
        self.filtered_indices
            .get(self.selected_index)
            .and_then(|&i| self.commands.get(i))
    }
}

register_plugin!(State);

impl ZellijPlugin for State {
    fn load(&mut self, configuration: BTreeMap<String, String>) {
        request_permission(&[
            PermissionType::RunCommands,
            PermissionType::ChangeApplicationState,
        ]);
        subscribe(&[EventType::Key, EventType::PermissionRequestResult]);

        // Parse commands from configuration
        if let Some(commands_json) = configuration.get("commands") {
            if let Ok(commands) = serde_json::from_str::<Vec<Command>>(commands_json) {
                self.commands = commands;
            }
        }

        self.update_filtered_indices();
    }

    fn update(&mut self, event: Event) -> bool {
        match event {
            Event::Key(key) => {
                let bare_key = key.bare_key;
                match bare_key {
                    BareKey::Esc => {
                        close_focus();
                    }
                    BareKey::Up | BareKey::Char('k') if key.has_no_modifiers() => {
                        self.selected_index = self.selected_index.saturating_sub(1);
                    }
                    BareKey::Down | BareKey::Char('j') if key.has_no_modifiers() => {
                        if self.selected_index + 1 < self.filtered_indices.len() {
                            self.selected_index += 1;
                        }
                    }
                    BareKey::Enter => {
                        if let Some(command) = self.get_selected_command() {
                            let cmd = &command.cmd;
                            // Parse command into parts
                            let parts: Vec<&str> = cmd.split_whitespace().collect();
                            if !parts.is_empty() {
                                let cmd_name = parts[0].to_string();
                                let args: Vec<String> =
                                    parts[1..].iter().map(|s| s.to_string()).collect();

                                open_command_pane_floating(
                                    CommandToRun {
                                        path: cmd_name.into(),
                                        args,
                                        cwd: None,
                                    },
                                    None,
                                    BTreeMap::new(),
                                );
                                close_focus();
                            }
                        }
                    }
                    BareKey::Backspace => {
                        self.search_query.pop();
                        self.update_filtered_indices();
                    }
                    BareKey::Char(c) if key.has_no_modifiers() => {
                        self.search_query.push(c);
                        self.update_filtered_indices();
                    }
                    _ => {}
                }
                true
            }
            Event::PermissionRequestResult(_) => true,
            _ => false,
        }
    }

    fn render(&mut self, rows: usize, cols: usize) {
        let title = " zlauncher ";
        let title_start = (cols.saturating_sub(title.len())) / 2;

        // Top border with title
        print!("┌");
        for i in 1..cols.saturating_sub(1) {
            if i >= title_start && i < title_start + title.len() {
                let char_idx = i - title_start;
                print!("{}", title.chars().nth(char_idx).unwrap_or('─'));
            } else {
                print!("─");
            }
        }
        println!("┐");

        // Search bar
        let search_display = if self.search_query.is_empty() {
            "Type to search...".to_string()
        } else {
            format!("Search: {}", self.search_query)
        };
        let search_padded = format!("{:width$}", search_display, width = cols.saturating_sub(4));
        println!("│ {} │", search_padded);

        // Separator
        print!("├");
        for _ in 1..cols.saturating_sub(1) {
            print!("─");
        }
        println!("┤");

        // Available rows for commands
        let available_rows = rows.saturating_sub(5); // title + search + separator + bottom border + help

        // Calculate scroll offset
        let scroll_offset = if self.selected_index >= available_rows {
            self.selected_index - available_rows + 1
        } else {
            0
        };

        // Render commands
        for (display_idx, &cmd_idx) in self
            .filtered_indices
            .iter()
            .enumerate()
            .skip(scroll_offset)
            .take(available_rows)
        {
            let cmd = &self.commands[cmd_idx];
            let is_selected = display_idx == self.selected_index;

            let prefix = if is_selected { "▶ " } else { "  " };
            let name = &cmd.name;
            let command = &cmd.cmd;

            let content = format!("{}{} ({})", prefix, name, command);
            let max_width = cols.saturating_sub(4);
            let truncated = if content.len() > max_width {
                format!("{}…", &content[..max_width.saturating_sub(1)])
            } else {
                content
            };

            let padded = format!("{:width$}", truncated, width = max_width);
            if is_selected {
                println!("│ \x1b[7m{}\x1b[0m │", padded);
            } else {
                println!("│ {} │", padded);
            }
        }

        // Fill remaining rows
        let displayed = self
            .filtered_indices
            .len()
            .saturating_sub(scroll_offset)
            .min(available_rows);
        for _ in displayed..available_rows {
            let empty = format!("{:width$}", "", width = cols.saturating_sub(4));
            println!("│ {} │", empty);
        }

        // Bottom border
        print!("└");
        for _ in 1..cols.saturating_sub(1) {
            print!("─");
        }
        println!("┘");

        // Help text
        let help = "↑/k ↓/j: Navigate | Enter: Run | Esc: Close";
        print!("{:^width$}", help, width = cols);
    }
}

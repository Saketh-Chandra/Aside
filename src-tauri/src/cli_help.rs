//! Help text for the public `aside` command, grouped the way Bun groups its
//! own. The same pages are printed plain inside `--json` and painted on a
//! console.

use crate::cli_text::Style;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

const VERB_WIDTH: usize = 20;
const ARGS_WIDTH: usize = 24;
const OPTION_WIDTH: usize = 26;

type Paint = fn(&Style, &str) -> String;

struct Entry {
    verb: &'static str,
    args: &'static str,
    about: &'static str,
}

struct Group {
    title: &'static str,
    paint: Paint,
    entries: &'static [Entry],
}

const GROUPS: &[Group] = &[
    Group {
        title: "Visits",
        paint: Style::magenta,
        entries: &[
            Entry {
                verb: "appearance",
                args: "",
                about: "Make an appearance now",
            },
            Entry {
                verb: "send-away",
                args: "",
                about: "Send the Character away",
            },
        ],
    },
    Group {
        title: "Pomodoro",
        paint: Style::blue,
        entries: &[
            Entry {
                verb: "pomodoro",
                args: "start|pause|reset",
                about: "Start, pause, or reset the Pomodoro",
            },
            Entry {
                verb: "snooze",
                args: "",
                about: "Snooze Appearances",
            },
            Entry {
                verb: "resume-appearances",
                args: "",
                about: "End Snooze now",
            },
        ],
    },
    Group {
        title: "Characters",
        paint: Style::yellow,
        entries: &[
            Entry {
                verb: "import",
                args: "<folder>",
                about: "Import a Character Package",
            },
            Entry {
                verb: "check",
                args: "<folder>",
                about: "Check a Package without importing it",
            },
            Entry {
                verb: "reload",
                args: "<id> <folder>",
                about: "Replace an imported Package from a folder",
            },
            Entry {
                verb: "remove",
                args: "<id>",
                about: "Remove an imported Package",
            },
            Entry {
                verb: "disable",
                args: "<id>",
                about: "Keep a Package but leave it out of visits",
            },
            Entry {
                verb: "enable",
                args: "<id>",
                about: "Put a disabled Package back into visits",
            },
            Entry {
                verb: "select",
                args: "<id>",
                about: "Choose the Character for the next visit",
            },
            Entry {
                verb: "clips",
                args: "<file.glb>",
                about: "List the Clips in a GLB",
            },
            Entry {
                verb: "author",
                args: "--glb <file> ...",
                about: "Build a Package from a GLB and import it",
            },
        ],
    },
    Group {
        title: "Settings and lines",
        paint: Style::cyan,
        entries: &[
            Entry {
                verb: "settings",
                args: "[set <key> <value>]",
                about: "Show or change settings",
            },
            Entry {
                verb: "displays",
                args: "",
                about: "List connected Displays",
            },
            Entry {
                verb: "catalog",
                args: "list|add|edit|remove",
                about: "List or change Line catalog sentences",
            },
            Entry {
                verb: "recent-visits",
                args: "",
                about: "List Recent visits from the last seven days",
            },
            Entry {
                verb: "reminder",
                args: "list|add|edit|on|off|remove",
                about: "List or change Personal reminders",
            },
        ],
    },
    Group {
        title: "App",
        paint: Style::green,
        entries: &[
            Entry {
                verb: "diagnostic-log",
                args: "",
                about: "Write the diagnostic log",
            },
            Entry {
                verb: "skill",
                args: "install <harness>",
                about: "Install the aside skill into a harness",
            },
            Entry {
                verb: "quit",
                args: "",
                about: "Quit Aside",
            },
            Entry {
                verb: "help",
                args: "[<command>]",
                about: "Show help",
            },
        ],
    },
];

type Options = &'static [(&'static str, &'static str)];

struct Page {
    verb: &'static str,
    usage: &'static [&'static str],
    about: &'static str,
    sections: &'static [(&'static str, Options)],
    examples: &'static [(&'static str, &'static [&'static str])],
}

const SETTING_KEYS: Options = &[
    ("work-minutes", "Work length, in minutes"),
    ("break-minutes", "Break length, in minutes"),
    ("snooze-minutes", "Snooze length, in minutes"),
    ("random-enabled", "true or false"),
    ("active-start", "Start of Active hours, minutes from midnight"),
    ("active-end", "End of Active hours, minutes from midnight"),
    ("interval-min", "Shortest gap between random visits, in minutes"),
    ("interval-max", "Longest gap between random visits, in minutes"),
    ("daily-cap", "Most random visits in one day"),
    ("cooldown", "Silence after a random visit is sent away, in minutes"),
    ("water-enabled", "true or false"),
    ("water-minutes", "Minutes between water Reminders"),
    ("break-enabled", "true or false"),
    ("break-active-minutes", "Active minutes before a take-a-break Reminder"),
    ("away-minutes", "Minutes without input before Away"),
    ("display-mode", "primary, cursor, or specific"),
    ("display", "Pinned Display index or key (sets display-mode to specific)"),
];

const PAGES: &[Page] = &[
    Page {
        verb: "appearance",
        usage: &["aside appearance [--display <index|key>]"],
        about: "Ask the Selected Character for a visit now. This is the tray's Make an appearance. Exits 1 when the visit is missed or Snooze blocks it.",
        sections: &[(
            "Flags",
            &[(
                "--display <index|key>",
                "Show this one Appearance on a specific connected Display",
            )],
        )],
        examples: &[],
    },
    Page {
        verb: "displays",
        usage: &["aside displays"],
        about: "List connected Displays with 1-based index, resolution, scale factor, and composite key.",
        sections: &[],
        examples: &[
            ("List Displays as JSON", &["aside displays --json"]),
            ("Pin Display 2", &["aside settings set display 2"]),
        ],
    },
    Page {
        verb: "send-away",
        usage: &["aside send-away"],
        about: "End the Appearance that is on the Stage.",
        sections: &[],
        examples: &[],
    },
    Page {
        verb: "pomodoro",
        usage: &["aside pomodoro <start|pause|reset>"],
        about: "Control the Pomodoro timer.",
        sections: &[(
            "Actions",
            &[
                ("start", "Start the current Work or Break, or resume it"),
                ("pause", "Freeze the time left"),
                ("reset", "Abandon the cycle and return to Ready Work"),
            ],
        )],
        examples: &[],
    },
    Page {
        verb: "snooze",
        usage: &["aside snooze"],
        about: "Suppress Appearances for the Snooze length. Completions still happen; their visits are dropped.",
        sections: &[],
        examples: &[],
    },
    Page {
        verb: "resume-appearances",
        usage: &["aside resume-appearances"],
        about: "End Snooze now.",
        sections: &[],
        examples: &[],
    },
    Page {
        verb: "import",
        usage: &["aside import <folder>"],
        about: "Validate a Character Package folder and install Aside's own copy. The Character is enabled and selected. The folder is left untouched.",
        sections: &[],
        examples: &[(
            "Check a Package, then import it",
            &["aside check ./Pebble", "aside import ./Pebble"],
        )],
    },
    Page {
        verb: "check",
        usage: &["aside check <folder>"],
        about: "Validate a Character Package folder with the same checks as Import, without importing it. Works while Aside is closed.",
        sections: &[],
        examples: &[("Check a Package", &["aside check ./Pebble"])],
    },
    Page {
        verb: "reload",
        usage: &["aside reload <id> <folder> [--confirm]"],
        about: "Replace an imported Package from a folder with the same Package ID. A Package that fails the checks leaves the installed one in place.",
        sections: &[(
            "Flags",
            &[("--confirm", "Allow the same version or a downgrade")],
        )],
        examples: &[(
            "Replace Pebble with a newer copy",
            &["aside reload pebble ./Pebble"],
        )],
    },
    Page {
        verb: "remove",
        usage: &["aside remove <id>"],
        about: "Delete Aside's copy of an imported Package. The folder it came from is untouched. A selected Character is replaced by the Built-in Character.",
        sections: &[],
        examples: &[],
    },
    Page {
        verb: "disable",
        usage: &["aside disable <id>"],
        about: "Keep an imported Package installed but leave its Character out of future visits.",
        sections: &[],
        examples: &[],
    },
    Page {
        verb: "enable",
        usage: &["aside enable <id>"],
        about: "Put a disabled Package back into visits.",
        sections: &[],
        examples: &[],
    },
    Page {
        verb: "select",
        usage: &["aside select <id>"],
        about: "Choose the Character for the next visit.",
        sections: &[],
        examples: &[],
    },
    Page {
        verb: "clips",
        usage: &["aside clips <file.glb>"],
        about: "List the Clips in a GLB, to choose the idle, talk, and entrance Clips. Works while Aside is closed.",
        sections: &[],
        examples: &[],
    },
    Page {
        verb: "author",
        usage: &["aside author --glb <file> --name <name> --visit <walk-on|in-place> --idle <clip> --talk <clip> [flags]"],
        about: "Build a Character Package from a local GLB and import it.",
        sections: &[(
            "Flags",
            &[
                ("--glb <file>", "The GLB model"),
                ("--name <name>", "The name people see"),
                ("--visit <walk-on|in-place>", "Walk on with the entrance Clip, or appear in place"),
                ("--idle <clip>", "The rest Clip"),
                ("--talk <clip>", "The Clip played with the line"),
                ("--entrance <clip>", "The Clip played while walking on"),
                ("--talk-plays <n>", "Plays of the talk Clip (default 1)"),
                ("--entrance-plays <n>", "Plays of the entrance Clip (default 1)"),
                ("--idle-plays <n>", "Plays of the idle Clip"),
                ("--replace", "Replace Aside's copy of the same Character, keeping its Dialogue"),
            ],
        )],
        examples: &[(
            "List the Clips, then author a Character that appears in place",
            &[
                "aside clips ./pebble.glb",
                "aside author --glb ./pebble.glb --name Pebble --visit in-place --idle Idle --talk Wave",
            ],
        )],
    },
    Page {
        verb: "settings",
        usage: &["aside settings", "aside settings set <key> <value>"],
        about: "Show the settings, or change one.",
        sections: &[("Keys", SETTING_KEYS)],
        examples: &[
            ("Make Work 50 minutes", &["aside settings set work-minutes 50"]),
            ("Start Active hours at 09:00", &["aside settings set active-start 540"]),
        ],
    },
    Page {
        verb: "catalog",
        usage: &[
            "aside catalog list",
            "aside catalog add <key> <sentence> [--long-work]",
            "aside catalog edit <id> <key> <sentence> [--long-work]",
            "aside catalog remove <id>",
        ],
        about: "List the sentences you added to the Line catalog, or add, edit, and remove one.",
        sections: &[
            (
                "Keys",
                &[
                    ("testAppearance", "Make an appearance"),
                    ("workComplete", "A finished Work interval"),
                    ("breakComplete", "A finished Break"),
                    ("aside", "A random visit"),
                    ("water", "A water Reminder"),
                    ("takeBreak", "A take-a-break Reminder"),
                    ("personalReminder", "A Personal reminder opener"),
                ],
            ),
            (
                "Flags",
                &[("--long-work", "Only after Long Work (workComplete only)")],
            ),
        ],
        examples: &[(
            "Add a sentence for a finished Break",
            &["aside catalog add breakComplete Back to it, then."],
        )],
    },
    Page {
        verb: "recent-visits",
        usage: &["aside recent-visits"],
        about: "List Recent visits from the last seven days, newest first: time, Trigger, Visit outcome, and reason.",
        sections: &[],
        examples: &[("Read Recent visits", &["aside recent-visits --json"])],
    },
    Page {
        verb: "reminder",
        usage: &[
            "aside reminder list",
            "aside reminder add <text> --at HH:MM --once YYYY-MM-DD|--daily|--weekdays|--weekly mon,wed [--no-work]",
            "aside reminder edit <id> <text> --at HH:MM --once YYYY-MM-DD|--daily|--weekdays|--weekly mon,wed [--no-work]",
            "aside reminder on <id>",
            "aside reminder off <id>",
            "aside reminder remove <id>",
        ],
        about: "List Personal reminders, or add, edit, turn on or off, and remove one. aside cannot fire a Personal reminder.",
        sections: &[(
            "Flags",
            &[
                ("--at HH:MM", "Local time"),
                ("--once YYYY-MM-DD", "Once on that date"),
                ("--daily", "Every day"),
                ("--weekdays", "Monday through Friday"),
                ("--weekly mon,wed", "On the named days"),
                ("--no-work", "Wait until Work ends"),
            ],
        )],
        examples: &[(
            "Call mom every Sunday at 6",
            &["aside reminder add \"Call mom\" --at 18:00 --weekly sun --json"],
        )],
    },
    Page {
        verb: "diagnostic-log",
        usage: &["aside diagnostic-log"],
        about: "Write the diagnostic log and print its path.",
        sections: &[],
        examples: &[],
    },
    Page {
        verb: "skill",
        usage: &["aside skill install <cursor|claude|codex>"],
        about: "Install the aside skill into a harness's skills folder. Works while Aside is closed.",
        sections: &[],
        examples: &[],
    },
    Page {
        verb: "quit",
        usage: &["aside quit"],
        about: "Quit Aside.",
        sections: &[],
        examples: &[],
    },
    Page {
        verb: "help",
        usage: &["aside help [<command>]", "aside <command> --help"],
        about: "Show the commands, or help for one command.",
        sections: &[],
        examples: &[],
    },
];

pub fn has_page(verb: &str) -> bool {
    PAGES.iter().any(|page| page.verb == verb)
}

pub fn main_page(style: &Style) -> String {
    let mut out = format!(
        "{} is a desktop companion. A Character makes a brief Appearance during the workday, then leaves. {}\n\n",
        style.magenta("Aside"),
        style.dim(&format!("({VERSION})"))
    );
    out.push_str(&format!(
        "{} aside <command> {} {}\n",
        style.bold("Usage:"),
        style.cyan("[...args]"),
        style.cyan("[--json]")
    ));
    for group in GROUPS {
        out.push_str(&format!("\n{}\n", style.bold(&format!("{}:", group.title))));
        for entry in group.entries {
            out.push_str(&format!(
                "  {}{}{}\n",
                (group.paint)(style, &pad(entry.verb, VERB_WIDTH)),
                style.dim(&pad(entry.args, ARGS_WIDTH)),
                entry.about
            ));
        }
    }
    out.push('\n');
    for (flag, about) in [
        ("<command> --help", "Help for one command"),
        ("--json", "Print the structured outcome, for programs"),
        ("--version", "Print the version"),
    ] {
        out.push_str(&format!(
            "  {}{}\n",
            style.cyan(&pad(flag, VERB_WIDTH + ARGS_WIDTH)),
            about
        ));
    }
    out
}

pub fn command_page(verb: &str, style: &Style) -> String {
    let Some(page) = PAGES.iter().find(|page| page.verb == verb) else {
        return main_page(style);
    };
    let mut out = String::new();
    for (index, usage) in page.usage.iter().enumerate() {
        let label = if index == 0 { "Usage:" } else { "      " };
        out.push_str(&format!("{} {}\n", style.bold(label), paint_command(usage, style)));
    }
    out.push_str(&format!("\n  {}\n", page.about));
    for (title, options) in page.sections {
        out.push_str(&format!("\n{}\n", style.bold(&format!("{title}:"))));
        for (name, about) in options.iter() {
            out.push_str(&format!(
                "  {}{}\n",
                style.cyan(&pad(name, OPTION_WIDTH)),
                about
            ));
        }
    }
    if !page.examples.is_empty() {
        out.push_str(&format!("\n{}\n", style.bold("Examples:")));
        for (index, (title, commands)) in page.examples.iter().enumerate() {
            if index > 0 {
                out.push('\n');
            }
            out.push_str(&format!("  {}\n", style.dim(title)));
            for command in commands.iter() {
                out.push_str(&format!("  {}\n", paint_command(command, style)));
            }
        }
    }
    out
}

fn paint_command(command: &str, style: &Style) -> String {
    command
        .split(' ')
        .enumerate()
        .map(|(index, word)| {
            if index < 2 && !word.starts_with(['<', '[', '-']) {
                style.green(&style.bold(word))
            } else if word.starts_with("--") || word.starts_with("[--") {
                style.cyan(word)
            } else {
                style.blue(word)
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn pad(text: &str, width: usize) -> String {
    if text.len() + 1 >= width {
        format!("{text} ")
    } else {
        format!("{text:width$}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_listed_command_has_a_page() {
        for group in GROUPS {
            for entry in group.entries {
                assert!(has_page(entry.verb), "{} has no page", entry.verb);
            }
        }
    }

    #[test]
    fn plain_pages_carry_no_escape_codes() {
        let plain = Style::plain();
        assert!(!main_page(&plain).contains('\x1b'));
        assert!(!command_page("author", &plain).contains('\x1b'));
        assert!(main_page(&Style::colored(true)).contains('\x1b'));
    }

    #[test]
    fn a_command_page_names_its_flags() {
        let page = command_page("author", &Style::plain());
        assert!(page.starts_with("Usage: aside author --glb"));
        assert!(page.contains("--replace"));
        assert!(page.contains("Examples:"));
    }
}

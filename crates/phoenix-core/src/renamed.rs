//! The names settings had before. Those that still use them keep working. Another program's
//! folders are never moved or changed.

use std::path::Path;

/// What settings began with, and the name in front of `-settings.txt`.
const OLD: [(&str, &str); 1] = [("VICTORY_", "victory")];
const NEW_PREFIX: &str = "PHOENIX_";
const NEW_NAME: &str = "phoenix";

/// `text` (a settings file, or one `NAME=VALUE`) with every line that sets an old name setting
/// the new one.
pub fn new_names(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 64);
    for line in text.split_inclusive('\n') {
        let (indent, setting) = line.split_at(line.len() - line.trim_start().len());
        out.push_str(indent);
        match OLD.iter().find_map(|(prefix, _)| setting.strip_prefix(prefix)) {
            Some(rest) => {
                out.push_str(NEW_PREFIX);
                out.push_str(rest);
            }
            None => out.push_str(setting),
        }
    }
    out
}

/// A settings file of an old name in this program's own folder is copied to the new name, once
/// (the old file stays). Call before anything reads a setting.
pub fn carry_over() {
    let home = crate::config::home_override()
        .or_else(|| Some(std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join(NEW_NAME)));
    if let Some(home) = home {
        carry_settings(&home);
    }
}

fn carry_settings(home: &Path) {
    let new = home.join(format!("{NEW_NAME}-settings.txt"));
    if new.exists() {
        return;
    }
    for (_, name) in OLD {
        if let Ok(text) = std::fs::read_to_string(home.join(format!("{name}-settings.txt"))) {
            let _ = std::fs::write(&new, new_names(&text));
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_setting_names_become_the_new_ones() {
        let text = "VICTORY_MENU_RES=1440\r\n  VICTORY_TEX_PARK=1\n# VICTORY_NOTE\nOTHER=VICTORY_X\nPHOENIX_A=2";
        assert_eq!(
            new_names(text),
            "PHOENIX_MENU_RES=1440\r\n  PHOENIX_TEX_PARK=1\n# VICTORY_NOTE\nOTHER=VICTORY_X\nPHOENIX_A=2"
        );
    }

    #[test]
    fn an_old_settings_file_is_copied_once_and_kept() {
        let dir = tempfile::tempdir().unwrap();
        let new = dir.path().join("phoenix-settings.txt");
        std::fs::write(dir.path().join("victory-settings.txt"), "VICTORY_MENU_RES=1440\n").unwrap();
        carry_settings(dir.path());
        assert_eq!(std::fs::read_to_string(&new).unwrap(), "PHOENIX_MENU_RES=1440\n");
        assert!(dir.path().join("victory-settings.txt").is_file());
        std::fs::write(&new, "PHOENIX_MENU_RES=4k\n").unwrap();
        carry_settings(dir.path());
        assert_eq!(std::fs::read_to_string(&new).unwrap(), "PHOENIX_MENU_RES=4k\n");
    }
}

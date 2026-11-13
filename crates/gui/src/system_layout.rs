use std::path::PathBuf;
use std::process::Command;

const INPUT_SOURCES_SCHEMA: &str = "org.gnome.desktop.input-sources";

pub const ESCAPE_TILDE_LAYOUT: &str = "ajazz+intl_escape_tilde";

pub const LAYOUT_CHOICES: [&str; 5] = [ESCAPE_TILDE_LAYOUT, "us+intl", "us+altgr-intl", "us", "br"];

const ESCAPE_TILDE_SYMBOLS: &str = r#"default partial alphanumeric_keys
xkb_symbols "intl_escape_tilde" {
    include "us(intl)"
    name[Group1] = "English (US, intl., with dead keys, Shift+Esc tilde)";
    key <ESC> { type[Group1] = "TWO_LEVEL", [ Escape, dead_tilde ] };
};
"#;

type InputSource = (String, String);

pub fn read_active_layout() -> Option<String> {
    read_sources("sources")
        .into_iter()
        .next()
        .filter(|(kind, _)| kind == "xkb")
        .map(|(_, layout)| layout)
}

pub fn apply_layout(layout: &str) -> Result<(), String> {
    if layout == ESCAPE_TILDE_LAYOUT {
        install_escape_tilde_symbols()?;
    }
    let sources = move_to_front(read_sources("sources"), layout);
    write_sources("sources", &sources)?;
    let recently_used = move_to_front(read_sources("mru-sources"), layout);
    write_sources("mru-sources", &recently_used)
}

fn install_escape_tilde_symbols() -> Result<(), String> {
    let configuration_directory = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
        .ok_or_else(|| "HOME is not set".to_string())?;
    let symbols_directory = configuration_directory.join("xkb").join("symbols");
    std::fs::create_dir_all(&symbols_directory).map_err(|error| error.to_string())?;
    std::fs::write(symbols_directory.join("ajazz"), ESCAPE_TILDE_SYMBOLS)
        .map_err(|error| error.to_string())
}

fn move_to_front(mut sources: Vec<InputSource>, layout: &str) -> Vec<InputSource> {
    let chosen = ("xkb".to_string(), layout.to_string());
    sources.retain(|source| *source != chosen);
    sources.insert(0, chosen);
    sources
}

fn read_sources(key: &str) -> Vec<InputSource> {
    let Ok(output) = Command::new("gsettings")
        .args(["get", INPUT_SOURCES_SCHEMA, key])
        .output()
    else {
        return Vec::new();
    };
    parse_sources(&String::from_utf8_lossy(&output.stdout))
}

fn parse_sources(text: &str) -> Vec<InputSource> {
    let quoted_values: Vec<&str> = text.split('\'').skip(1).step_by(2).collect();
    quoted_values
        .chunks_exact(2)
        .map(|pair| (pair[0].to_string(), pair[1].to_string()))
        .collect()
}

fn write_sources(key: &str, sources: &[InputSource]) -> Result<(), String> {
    let value = format!(
        "[{}]",
        sources
            .iter()
            .map(|(kind, identifier)| format!("('{kind}', '{identifier}')"))
            .collect::<Vec<_>>()
            .join(", ")
    );
    let status = Command::new("gsettings")
        .args(["set", INPUT_SOURCES_SCHEMA, key, &value])
        .status()
        .map_err(|error| error.to_string())?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("gsettings exited with {status}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn source(kind: &str, identifier: &str) -> InputSource {
        (kind.to_string(), identifier.to_string())
    }

    #[test]
    fn parses_gsettings_source_list() {
        assert_eq!(
            parse_sources("[('xkb', 'us+altgr-intl'), ('ibus', 'mozc')]\n"),
            vec![source("xkb", "us+altgr-intl"), source("ibus", "mozc")]
        );
        assert!(parse_sources("@a(ss) []\n").is_empty());
    }

    #[test]
    fn moves_chosen_layout_to_front_and_keeps_other_sources() {
        let sources = vec![source("xkb", "br"), source("ibus", "mozc"), source("xkb", "us+intl")];
        assert_eq!(
            move_to_front(sources, "us+intl"),
            vec![source("xkb", "us+intl"), source("xkb", "br"), source("ibus", "mozc")]
        );
    }
}

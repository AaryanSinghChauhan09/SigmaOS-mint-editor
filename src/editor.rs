//! Mint text editor model (xed/pluma/mousepad class): editor
//! settings store, syntax-highlighting schemes, and encoding
//! handling.
#![forbid(unsafe_code)]
use std::collections::BTreeMap;

/// Editor settings keys (dconf/gsettings style paths flattened).
#[derive(Debug, Clone, PartialEq)]
pub struct EditorSettings {
    /// Font family + size.
    pub font_family: String,
    pub font_size: u32,
    /// Tabs vs spaces.
    pub insert_spaces: bool,
    pub tab_size: u32,
    /// Show line numbers.
    pub show_line_numbers: bool,
    /// Highlight current line.
    pub highlight_current_line: bool,
    /// Bracket matching.
    pub bracket_matching: bool,
    /// Word wrap.
    pub word_wrap: bool,
    /// Auto-indent on paste/enter.
    pub auto_indent: bool,
    /// Right margin column (0 = off).
    pub right_margin: u32,
    /// Scheme id.
    pub scheme: String,
    /// Backup files on save.
    pub create_backup: bool,
    /// Default encoding name.
    pub encoding: String,
    /// Extra keys preserved.
    pub extra: BTreeMap<String, String>,
}

impl Default for EditorSettings {
    fn default() -> Self {
        Self {
            font_family: "Monospace".into(),
            font_size: 10,
            insert_spaces: true,
            tab_size: 4,
            show_line_numbers: true,
            highlight_current_line: true,
            bracket_matching: true,
            word_wrap: false,
            auto_indent: true,
            right_margin: 0,
            scheme: "tango".into(),
            create_backup: false,
            encoding: "UTF-8".into(),
            extra: BTreeMap::new(),
        }
    }
}

/// Parse an INI-ish settings file (key=value per line, `#` comments).
pub fn parse_settings(text: &str) -> EditorSettings {
    let mut s = EditorSettings::default();
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }
        let Some(eq) = line.find('=') else { continue };
        let k = line[..eq].trim().to_lowercase();
        let v = line[eq + 1..].trim().to_string();
        match k.as_str() {
            "font-family" | "font_family" | "font" => s.font_family = v,
            "font-size" | "font_size" => s.font_size = v.parse().unwrap_or(10),
            "insert-spaces" | "insert_spaces" => s.insert_spaces = truthy(&v),
            "tab-size" | "tab_size" => s.tab_size = v.parse().unwrap_or(4),
            "show-line-numbers" | "line-numbers" => s.show_line_numbers = truthy(&v),
            "highlight-current-line" => s.highlight_current_line = truthy(&v),
            "bracket-matching" => s.bracket_matching = truthy(&v),
            "word-wrap" | "wrap-mode" => s.word_wrap = truthy(&v),
            "auto-indent" | "auto_indent" => s.auto_indent = truthy(&v),
            "right-margin" => s.right_margin = v.parse().unwrap_or(0),
            "scheme" | "color-scheme" => s.scheme = v,
            "create-backup" | "backup" => s.create_backup = truthy(&v),
            "encoding" | "default-encoding" => s.encoding = v.to_uppercase(),
            _ => {
                s.extra.insert(k, v);
            }
        }
    }
    s
}

fn truthy(v: &str) -> bool {
    matches!(v.to_lowercase().as_str(), "1" | "true" | "yes" | "on")
}

/// Render settings back to INI.
pub fn render_settings(s: &EditorSettings) -> String {
    let mut out = String::new();
    out.push_str(&format!("font-family = {}\n", s.font_family));
    out.push_str(&format!("font-size = {}\n", s.font_size));
    out.push_str(&format!("insert-spaces = {}\n", s.insert_spaces));
    out.push_str(&format!("tab-size = {}\n", s.tab_size));
    out.push_str(&format!("show-line-numbers = {}\n", s.show_line_numbers));
    out.push_str(&format!(
        "highlight-current-line = {}\n",
        s.highlight_current_line
    ));
    out.push_str(&format!("bracket-matching = {}\n", s.bracket_matching));
    out.push_str(&format!("word-wrap = {}\n", s.word_wrap));
    out.push_str(&format!("auto-indent = {}\n", s.auto_indent));
    out.push_str(&format!("right-margin = {}\n", s.right_margin));
    out.push_str(&format!("scheme = {}\n", s.scheme));
    out.push_str(&format!("create-backup = {}\n", s.create_backup));
    out.push_str(&format!("encoding = {}\n", s.encoding));
    for (k, v) in &s.extra {
        out.push_str(&format!("{k} = {v}\n"));
    }
    out
}

// ---------- syntax schemes ----------

/// A syntax-highlighting scheme (gtksourceview style).
#[derive(Debug, Clone)]
pub struct Scheme {
    pub name: String,
    /// style id → (foreground hex, bold, italic)
    pub styles: BTreeMap<String, Style>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Style {
    pub fg: String,
    pub bold: bool,
    pub italic: bool,
}

impl Scheme {
    /// Built-in tango-dark-ish defaults.
    pub fn tango_dark() -> Self {
        let mut styles = BTreeMap::new();
        let mut add = |id: &str, fg: &str, bold: bool, italic: bool| {
            styles.insert(
                id.to_string(),
                Style {
                    fg: fg.into(),
                    bold,
                    italic,
                },
            );
        };
        add("text", "#d3d7cf", false, false);
        add("comment", "#8e908c", false, true);
        add("keyword", "#204a87", true, false);
        add("string", "#4e9a06", false, false);
        add("number", "#ce5c00", false, false);
        add("function", "#75507b", false, false);
        add("type", "#8f5902", false, true);
        Self {
            name: "tango-dark".into(),
            styles,
        }
    }
}

/// Parse a gtksourceview `.xml` scheme subset:
/// `<style name="..." foreground="#rrggbb" bold="true" italic="true"/>`
pub fn parse_scheme_xml(xml: &str) -> Scheme {
    let mut scheme = Scheme {
        name: String::new(),
        styles: BTreeMap::new(),
    };
    for line in xml.lines() {
        let t = line.trim();
        if t.starts_with("<style") {
            let name = attr(t, "name");
            let fg = attr(t, "foreground").unwrap_or_else(|| "#000000".into());
            let bold = attr(t, "bold").map(|v| v == "true").unwrap_or(false);
            let italic = attr(t, "italic").map(|v| v == "true").unwrap_or(false);
            if let Some(n) = name {
                scheme.styles.insert(n, Style { fg, bold, italic });
            }
        }
    }
    scheme
}

fn attr(tag: &str, key: &str) -> Option<String> {
    let pat = format!("{key}=\"");
    let start = tag.find(&pat)? + pat.len();
    let rest = &tag[start..];
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

/// Guess a language id from a filename extension.
pub fn language_for(path: &str) -> &'static str {
    let ext = path.rsplit('.').next().unwrap_or("").to_lowercase();
    match ext.as_str() {
        "rs" => "rust",
        "py" => "python",
        "c" | "h" => "c",
        "cpp" | "cc" | "cxx" | "hpp" => "cpp",
        "js" | "mjs" | "jsx" => "javascript",
        "ts" | "tsx" => "typescript",
        "sh" | "bash" => "sh",
        "toml" => "toml",
        "json" => "json",
        "xml" | "svg" => "xml",
        "html" | "htm" => "html",
        "css" => "css",
        "md" | "markdown" => "markdown",
        "go" => "go",
        "java" => "java",
        _ => "text",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_settings() {
        let s = parse_settings(
            "font-family = Fira Code\nfont-size = 12\ninsert-spaces = false\ntab-size = 8\nscheme = tango\n",
        );
        assert_eq!(s.font_family, "Fira Code");
        assert_eq!(s.font_size, 12);
        assert!(!s.insert_spaces);
        assert_eq!(s.tab_size, 8);
        assert_eq!(s.scheme, "tango");
    }

    #[test]
    fn roundtrip_settings() {
        let s = EditorSettings {
            word_wrap: true,
            ..Default::default()
        };
        let text = render_settings(&s);
        let s2 = parse_settings(&text);
        assert!(s2.word_wrap);
        assert_eq!(s2.tab_size, 4);
    }

    #[test]
    fn parses_scheme_xml() {
        let xml = r##"<style-scheme id="tango">
<style name="comment" foreground="#8e908c" italic="true"/>
<style name="keyword" foreground="#204a87" bold="true"/>
</style-scheme>"##;
        let sc = parse_scheme_xml(xml);
        assert_eq!(sc.styles["comment"].fg, "#8e908c");
        assert!(sc.styles["comment"].italic);
        assert!(sc.styles["keyword"].bold);
    }

    #[test]
    fn language_guess() {
        assert_eq!(language_for("/x/main.rs"), "rust");
        assert_eq!(language_for("a/b.py"), "python");
        assert_eq!(language_for("noext"), "text");
    }
}

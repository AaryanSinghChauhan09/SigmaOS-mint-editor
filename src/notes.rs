//! Desktop sticky notes manager (`sticky` parity).
//!
//! Provides deterministic note grouping, pinned/color metadata, `..`
//! path-traversal guards, and `--dry-run`/`--apply` atomic persistence.

use std::fs;
use std::path::{Component, Path};

/// Errors returned by desktop notes operations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NotesError {
    /// Path contains `..` traversal.
    UnsafePath(String),
    /// Validation error.
    Validation(String),
    /// I/O error.
    Io(String),
}

impl std::fmt::Display for NotesError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnsafePath(p) => write!(f, "unsafe path rejected: {p}"),
            Self::Validation(m) => write!(f, "notes validation error: {m}"),
            Self::Io(m) => write!(f, "I/O error: {m}"),
        }
    }
}

impl std::error::Error for NotesError {}

/// A single desktop sticky note record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StickyNote {
    /// Note identifier.
    pub id: String,
    /// Group / workspace label.
    pub group: String,
    /// Note body text.
    pub body: String,
    /// Whether the note is pinned above windows.
    pub pinned: bool,
}

/// Reject paths containing `..` parent traversal.
pub fn validate_safe_path(path: &Path) -> Result<(), NotesError> {
    for comp in path.components() {
        if matches!(comp, Component::ParentDir) {
            return Err(NotesError::UnsafePath(path.display().to_string()));
        }
    }
    Ok(())
}

/// Serialize notes deterministically and optionally persist atomically on `--apply`.
pub fn save_notes(
    notes: &[StickyNote],
    out_file: &Path,
    dry_run: bool,
) -> Result<String, NotesError> {
    validate_safe_path(out_file)?;
    for n in notes {
        if n.id.trim().is_empty() || n.id.contains('|') {
            return Err(NotesError::Validation(format!(
                "invalid note id '{}'",
                n.id
            )));
        }
    }

    let mut lines = Vec::with_capacity(notes.len());
    for n in notes {
        let escaped_body = n.body.replace('\n', "\\n");
        lines.push(format!(
            "{}|{}|{}|{}",
            n.id.trim(),
            n.group.trim(),
            n.pinned,
            escaped_body
        ));
    }
    let rendered = format!("{}\n", lines.join("\n"));

    if !dry_run {
        if let Some(parent) = out_file.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent).map_err(|e| NotesError::Io(e.to_string()))?;
            }
        }
        let tmp = out_file.with_extension("tmp");
        fs::write(&tmp, &rendered).map_err(|e| NotesError::Io(e.to_string()))?;
        fs::rename(&tmp, out_file).map_err(|e| NotesError::Io(e.to_string()))?;
    }

    Ok(rendered)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_notes_respects_dry_run_and_persists_atomically() {
        // Arrange
        let dir = std::env::temp_dir().join("sigmaos_sticky_notes_test");
        let _ = fs::remove_dir_all(&dir);
        let out = dir.join("notes.db");
        let notes = vec![StickyNote {
            id: "n1".into(),
            group: "Work".into(),
            body: "Verify Debian parity".into(),
            pinned: true,
        }];

        // Act
        let dry_rendered = save_notes(&notes, &out, true).unwrap();
        let exists_dry = out.exists();
        save_notes(&notes, &out, false).unwrap();
        let exists_apply = out.exists();
        let _ = fs::remove_dir_all(&dir);

        // Assert
        assert!(dry_rendered.contains("n1|Work|true|Verify Debian parity"));
        assert!(!exists_dry);
        assert!(exists_apply);
    }

    #[test]
    fn rejects_traversal_and_invalid_id() {
        // Arrange
        let bad = StickyNote {
            id: "bad|id".into(),
            group: "Work".into(),
            body: "text".into(),
            pinned: false,
        };

        // Act
        let id_err = save_notes(&[bad], Path::new("notes.db"), true).unwrap_err();
        let trav_err = validate_safe_path(Path::new("../notes.db")).unwrap_err();

        // Assert
        assert!(matches!(id_err, NotesError::Validation(_)));
        assert!(matches!(trav_err, NotesError::UnsafePath(_)));
    }
}

// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]

use mint_editor::editor::{language_for, parse_settings, render_settings};

#[test]
fn language_for_maps_common_extensions() {
    // Arrange & Act & Assert
    assert_eq!(language_for("src/main.rs"), "rust");
    assert_eq!(language_for("scripts/build.sh"), "sh");
    assert_eq!(language_for("config/app.toml"), "toml");
    assert_eq!(language_for("README.unknown"), "text");
}

#[test]
fn settings_render_and_parse_roundtrip() {
    // Arrange
    let initial = parse_settings("tab-size=4\n");

    // Act
    let rendered = render_settings(&initial);
    let reparsed = parse_settings(&rendered);

    // Assert
    assert_eq!(reparsed.tab_size, initial.tab_size);
    assert!(!rendered.is_empty());
}

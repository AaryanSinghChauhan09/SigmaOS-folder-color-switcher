// SPDX-License-Identifier: GPL-3.0-or-later
//! Integration tests for sigmaos-folder-color-switcher (AAA pattern).

use sigmaos_folder_color_switcher::{FolderColorError, FolderColorStore, MochaColor};
use std::path::PathBuf;

#[test]
fn all_13_mocha_colors_roundtrip_name_parse_hex() {
    // Arrange
    let colors = [
        MochaColor::Rosewater,
        MochaColor::Flamingo,
        MochaColor::Pink,
        MochaColor::Mauve,
        MochaColor::Red,
        MochaColor::Peach,
        MochaColor::Yellow,
        MochaColor::Green,
        MochaColor::Teal,
        MochaColor::Sky,
        MochaColor::Sapphire,
        MochaColor::Blue,
        MochaColor::Lavender,
    ];

    // Act & Assert
    for c in colors {
        assert_eq!(MochaColor::parse(c.name()), Ok(c));
        assert_eq!(MochaColor::from_any(c.hex()), Ok(c));
        assert!(c.hex().starts_with('#'));
    }
}

#[test]
fn from_any_accepts_mixed_case_names_and_hex() {
    // Arrange & Act & Assert
    assert_eq!(MochaColor::from_any("  TeAl  "), Ok(MochaColor::Teal));
    assert_eq!(MochaColor::from_any("#CBA6F7"), Ok(MochaColor::Mauve));
}

#[test]
fn from_any_rejects_unknown_color() {
    // Arrange & Act
    let err = MochaColor::from_any("chartreuse").unwrap_err();

    // Assert
    assert_eq!(err, FolderColorError::InvalidColorName("chartreuse".into()));
}

#[test]
fn parse_error_preserves_lowercased_input() {
    // Arrange & Act
    let err = MochaColor::parse("NeonOrange").unwrap_err();

    // Assert
    assert_eq!(err, FolderColorError::InvalidColorName("neonorange".into()));
}

#[test]
fn overwriting_a_color_replaces_assignment() {
    // Arrange
    let mut store = FolderColorStore::new();
    let p = PathBuf::from("/data/photos");

    // Act
    store.set_color(&p, MochaColor::Pink).unwrap();
    store.set_color(&p, MochaColor::Sapphire).unwrap();

    // Assert
    assert_eq!(store.get_color(&p), Some(MochaColor::Sapphire));
    assert_eq!(store.len(), 1);
}

#[test]
fn remove_color_on_unassigned_path_is_path_not_found() {
    // Arrange
    let mut store = FolderColorStore::new();

    // Act
    let err = store.remove_color("/nowhere").unwrap_err();

    // Assert
    assert_eq!(err, FolderColorError::PathNotFound("/nowhere".into()));
}

#[test]
fn count_by_color_aggregates_correctly() {
    // Arrange
    let mut store = FolderColorStore::new();
    for (path, color) in [
        ("/a", MochaColor::Red),
        ("/b", MochaColor::Red),
        ("/c", MochaColor::Blue),
        ("/d", MochaColor::Green),
        ("/e", MochaColor::Green),
        ("/f", MochaColor::Green),
    ] {
        store.set_color(path, color).unwrap();
    }

    // Act
    let counts = store.count_by_color();

    // Assert
    assert_eq!(counts.get(&MochaColor::Red), Some(&2));
    assert_eq!(counts.get(&MochaColor::Green), Some(&3));
    assert_eq!(counts.get(&MochaColor::Blue), Some(&1));
    assert_eq!(counts.len(), 3);
}

#[test]
fn distinct_paths_do_not_collide() {
    // Arrange
    let mut store = FolderColorStore::new();

    // Act
    store.set_color("/home/u/docs", MochaColor::Teal).unwrap();
    store
        .set_color("/home/u/docs/sub", MochaColor::Peach)
        .unwrap();
    store.set_color("docs", MochaColor::Sky).unwrap(); // relative path is distinct

    // Assert
    assert_eq!(store.len(), 3);
    assert_eq!(store.get_color("/home/u/docs"), Some(MochaColor::Teal));
}

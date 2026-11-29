//! Port de `tests/gems/eopkg/test_parsers.py` de la versión Python: mismas salidas de eopkg, mismos casos.

use super::*;

const SEARCH_OUTPUT: &str = "vlc - The cross-platform open-source multimedia framework and player
vlc-devel - Development files for vlc
";

const LIST_INSTALLED_CLASSIC: &str = "a2ps - Any to PostScript filter
vlc - The cross-platform open-source multimedia framework and player
";

const LIST_INSTALLED_TABLE: &str =
    "Package Name          |St|        Version|  Rel.|  Distro|             Date
a2ps                  | i|          4.14|     1|   Solus| 2016-01-01
vlc                   | i|        3.0.20|    78|   Solus| 2024-05-02
";

const LIST_INSTALLED_SPACED: &str =
    "vlc 3.0.20 78 The cross-platform open-source multimedia framework
discord 1.0.155 176 All-in-one voice and text chat
";

const NO_UPGRADES_OUTPUT: &str = "No packages to upgrade.\n";
const NO_UPGRADES_OUTPUT_ES: &str = "No hay paquetes para actualizar.\n";

const UPGRADES_OUTPUT: &str = "vlc - The cross-platform open-source multimedia framework and player
discord - All-in-one voice and text chat
";

const INFO_OUTPUT: &str = "Installed package:
Name            : vlc, version: 3.0.20, release: 78
Summary         : The cross-platform open-source multimedia framework
Description     : VLC is a free and open source cross-platform multimedia player...
Licenses        : GPL-2.0-or-later, LGPL-2.1-or-later
Component       : multimedia.video
Dependencies    : ffmpeg, qt5-base
Distribution    : Solus, Distro Release: 1
Installed Size  : 45.20 MB

Package found in Solus repository:
Name            : vlc, version: 3.0.21, release: 79
Summary         : The cross-platform open-source multimedia framework
";

const REMOVE_OUTPUT_ES: &str = "La siguiente lista de paquetes será removida
en el orden indicado, para satisfacer las dependencias:
discord libayatana-appindicator libayatana-ido libayatana-indicator
Desea continuar ? (yes/no)yes
Disabling keyboard interrupts for file operations.
Eliminando paquete discord
Removido discord
Eliminando paquete libayatana-appindicator
Removido libayatana-appindicator
Removido libayatana-ido
Removido libayatana-indicator
 [✓] Syncing filesystems                                                success
Failed to record path /lib32
";

const REMOVE_OUTPUT_EN: &str = "The following list of packages will be removed
in the order they are listed:
discord libayatana-appindicator
Do you want to continue ? (yes/no)yes
Removing package discord
Removed discord
Removing package libayatana-appindicator
Removed libayatana-appindicator
";

fn removal_targets(output: &str) -> Vec<String> {
    let mut collector = TransactionTargetsCollector::removal();
    for line in output.lines() {
        collector.feed(line);
    }
    collector.targets
}

fn names(entries: &[Entry]) -> Vec<&str> {
    entries.iter().map(|e| e.name.as_str()).collect()
}

const FOUR: [&str; 4] = [
    "discord",
    "libayatana-appindicator",
    "libayatana-ido",
    "libayatana-indicator",
];

// --- búsqueda ---

#[test]
fn search_splits_by_dash_and_keeps_the_summary() {
    let result = parse_search(SEARCH_OUTPUT);
    assert_eq!(names(&result), ["vlc", "vlc-devel"]);
    assert_eq!(
        result[0].summary,
        "The cross-platform open-source multimedia framework and player"
    );
}

#[test]
fn search_keeps_a_summary_containing_a_colon() {
    let result = parse_search("foo - Tool: does things\n");
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].name, "foo");
    assert_eq!(result[0].summary, "Tool: does things");
}

#[test]
fn search_returns_nothing_for_an_empty_output() {
    assert!(parse_search("").is_empty());
}

// --- instalados ---

#[test]
fn package_list_classic_format() {
    let result = parse_package_list(LIST_INSTALLED_CLASSIC);
    assert_eq!(names(&result), ["a2ps", "vlc"]);
    assert_eq!(result[0].version, None);
}

#[test]
fn package_list_install_info_table() {
    let result = parse_package_list(LIST_INSTALLED_TABLE);
    assert_eq!(names(&result), ["a2ps", "vlc"]);
    assert_eq!(result[0].version.as_deref(), Some("4.14"));
    assert_eq!(result[0].release.as_deref(), Some("1"));
    assert_eq!(result[1].version.as_deref(), Some("3.0.20"));
    assert_eq!(result[1].release.as_deref(), Some("78"));
}

#[test]
fn package_list_ignores_the_table_header() {
    let result = parse_package_list(LIST_INSTALLED_TABLE);
    let names = names(&result);
    assert!(!names.contains(&"Package Name"));
    assert!(!names.contains(&"Package"));
}

#[test]
fn package_list_space_separated_columns() {
    let result = parse_package_list(LIST_INSTALLED_SPACED);
    assert_eq!(result[0].name, "vlc");
    assert_eq!(result[0].version.as_deref(), Some("3.0.20"));
    assert_eq!(result[0].release.as_deref(), Some("78"));
    assert_eq!(
        result[0].summary,
        "The cross-platform open-source multimedia framework"
    );
}

#[test]
fn package_list_ignores_headers_and_noise() {
    let output = "Installed packages:\nFailed to record path /lib32\n [OK] Syncing filesystems                    success\nvlc - player\n";
    assert_eq!(names(&parse_package_list(output)), ["vlc"]);
}

// --- actualizaciones ---

#[test]
fn upgradable_ignores_no_packages_to_upgrade() {
    assert!(parse_upgradable(NO_UPGRADES_OUTPUT).is_empty());
}

#[test]
fn upgradable_ignores_the_translated_no_packages_message() {
    assert!(parse_upgradable(NO_UPGRADES_OUTPUT_ES).is_empty());
}

#[test]
fn upgradable_does_not_invent_a_package_called_no() {
    let names = parse_upgradable(NO_UPGRADES_OUTPUT);
    assert!(!names.iter().any(|n| n.eq_ignore_ascii_case("no")));
}

#[test]
fn upgradable_returns_the_package_names() {
    assert_eq!(parse_upgradable(UPGRADES_OUTPUT), ["vlc", "discord"]);
}

#[test]
fn upgradable_does_not_use_the_dash_as_a_version() {
    for entry in parse_upgradable_entries(UPGRADES_OUTPUT) {
        assert_ne!(entry.version.as_deref(), Some("-"));
    }
}

#[test]
fn upgradable_ignores_any_informative_sentence() {
    assert!(parse_upgradable("Nothing to do here really.\n").is_empty());
}

// --- info ---

#[test]
fn info_splits_installed_and_repository() {
    let blocks = parse_info_blocks(INFO_OUTPUT);
    assert_eq!(blocks.len(), 2);
    assert_eq!(blocks[0].section, Some(Section::Installed));
    assert_eq!(blocks[1].section, Some(Section::Repository));
}

#[test]
fn info_reads_name_version_and_release() {
    let block = &parse_info_blocks(INFO_OUTPUT)[0];
    assert_eq!(block.name.as_deref(), Some("vlc"));
    assert_eq!(block.version.as_deref(), Some("3.0.20"));
    assert_eq!(block.release.as_deref(), Some("78"));
}

#[test]
fn info_reads_the_remaining_fields() {
    let block = &parse_info_blocks(INFO_OUTPUT)[0];
    assert_eq!(
        block.get("summary"),
        Some("The cross-platform open-source multimedia framework")
    );
    assert_eq!(
        block.get("licenses"),
        Some("GPL-2.0-or-later, LGPL-2.1-or-later")
    );
    assert_eq!(block.get("component"), Some("multimedia.video"));
    assert_eq!(block.get("dependencies"), Some("ffmpeg, qt5-base"));
    assert_eq!(block.get("installed_size"), Some("45.20 MB"));
    assert_eq!(block.get("distribution"), Some("Solus, Distro Release: 1"));
}

#[test]
fn info_index_exposes_the_available_version() {
    let index = index_info_blocks(parse_info_blocks(INFO_OUTPUT));
    let vlc = &index["vlc"];
    assert_eq!(
        vlc.installed.as_ref().unwrap().display_version().as_deref(),
        Some("3.0.20-78")
    );
    assert_eq!(
        vlc.repository
            .as_ref()
            .unwrap()
            .display_version()
            .as_deref(),
        Some("3.0.21-79")
    );
}

#[test]
fn info_spanish_output() {
    let output = "Paquete instalado:\nNombre          : vlc, versión: 3.0.20, release: 78\nResumen         : Reproductor multimedia\n";
    let blocks = parse_info_blocks(output);
    assert_eq!(blocks.len(), 1);
    assert_eq!(blocks[0].name.as_deref(), Some("vlc"));
    assert_eq!(blocks[0].version.as_deref(), Some("3.0.20"));
    assert_eq!(blocks[0].get("summary"), Some("Reproductor multimedia"));
}

#[test]
fn format_version_cases() {
    assert_eq!(
        format_version(Some("3.0.20"), Some("78")).as_deref(),
        Some("3.0.20-78")
    );
    assert_eq!(
        format_version(Some("3.0.20"), None).as_deref(),
        Some("3.0.20")
    );
    assert_eq!(format_version(None, Some("78")), None);
}

// --- salida de instalar ---

#[test]
fn installing_package_spanish() {
    assert_eq!(
        parse_installing_package("Instalando libayatana-ido, versión 0.10.4, release 5"),
        Some(Installing {
            name: "libayatana-ido".into(),
            version: "0.10.4".into(),
            release: "5".into()
        })
    );
}

#[test]
fn installing_package_english() {
    let parsed =
        parse_installing_package("Installing discord, version 1.0.155, release 176").unwrap();
    assert_eq!(parsed.name, "discord");
    assert_eq!(parsed.version, "1.0.155");
}

// --- salida de quitar ---

#[test]
fn removal_targets_spanish_output() {
    assert_eq!(removal_targets(REMOVE_OUTPUT_ES), FOUR);
}

#[test]
fn removal_targets_english_output() {
    assert_eq!(
        removal_targets(REMOVE_OUTPUT_EN),
        ["discord", "libayatana-appindicator"]
    );
}

#[test]
fn collector_reports_the_list_once_it_is_complete() {
    let mut collector = TransactionTargetsCollector::removal();
    let completed = REMOVE_OUTPUT_ES
        .lines()
        .filter(|line| collector.feed(line))
        .count();
    assert_eq!(completed, 1);
    assert_eq!(collector.targets, FOUR);
}

// --- ruido ---

#[test]
fn failed_to_record_path_is_not_an_error() {
    assert!(is_noise_line("Failed to record path /lib32"));
}

#[test]
fn progress_marks_are_noise() {
    assert!(is_noise_line(" [OK] Syncing filesystems      success"));
}

#[test]
fn a_package_line_is_not_noise() {
    assert!(!is_noise_line("vlc - a player"));
}

#[test]
fn strip_ansi_removes_colors() {
    assert_eq!(strip_ansi("\x1b[32mvlc\x1b[0m"), "vlc");
}

// --- resúmenes con los separadores del formato ---

#[test]
fn a_summary_with_a_dash_does_not_hide_the_package() {
    let entry =
        parse_package_line("gnome-shell 45.4 5 GNOME Shell - the core user interface").unwrap();
    assert_eq!(entry.name, "gnome-shell");
    assert_eq!(entry.version.as_deref(), Some("45.4"));
    assert_eq!(entry.release.as_deref(), Some("5"));
    assert_eq!(entry.summary, "GNOME Shell - the core user interface");
}

#[test]
fn a_summary_with_a_pipe_does_not_hide_the_package() {
    let entry = parse_package_line("ranger - Console file manager | vim-like").unwrap();
    assert_eq!(entry.name, "ranger");
    assert_eq!(entry.summary, "Console file manager | vim-like");
}

#[test]
fn informative_lines_are_still_discarded() {
    for line in [
        "No packages to upgrade.",
        "Total download size:",
        "Reinstalling:",
    ] {
        assert_eq!(parse_package_line(line), None, "{line:?}");
    }
}

#[test]
fn the_package_list_keeps_them() {
    let output =
        "gnome-shell 45.4 5 GNOME Shell - the core user interface\nvlc 3.0.20 1 VLC media player\n";
    assert_eq!(names(&parse_package_list(output)), ["gnome-shell", "vlc"]);
}

// --- línea Name partida (salida real de Solus 4.9, eopkg 5.0.0) ---

const WRAPPED: &str = "Installed package:
Name                : nvidia-580-glx-driver-common, version: 580.178.04,
                      release: 13
Summary             : Shared assets for the NVIDIA 580.xx Binary Driver
Component           : xorg.driver

Package found in Solus repository:
Name                : nvidia-580-glx-driver-common, version: 580.178.04,
                      release: 14
Summary             : Shared assets for the NVIDIA 580.xx Binary Driver
Component           : xorg.driver
";

#[test]
fn the_wrapped_name_line_yields_name_version_and_release() {
    let blocks = parse_info_blocks(WRAPPED);
    assert_eq!(blocks.len(), 2);
    for block in &blocks {
        assert_eq!(block.name.as_deref(), Some("nvidia-580-glx-driver-common"));
        assert_eq!(block.version.as_deref(), Some("580.178.04"));
    }
    assert_eq!(blocks[0].release.as_deref(), Some("13"));
    assert_eq!(blocks[1].release.as_deref(), Some("14"));
}

#[test]
fn the_wrapped_package_is_indexed_by_its_real_name() {
    let index = index_info_blocks(parse_info_blocks(WRAPPED));
    assert_eq!(
        index.keys().collect::<Vec<_>>(),
        ["nvidia-580-glx-driver-common"]
    );
    let entry = &index["nvidia-580-glx-driver-common"];
    assert_eq!(
        entry
            .installed
            .as_ref()
            .unwrap()
            .display_version()
            .as_deref(),
        Some("580.178.04-13")
    );
    assert_eq!(
        entry
            .repository
            .as_ref()
            .unwrap()
            .display_version()
            .as_deref(),
        Some("580.178.04-14")
    );
}

#[test]
fn the_fields_after_the_wrap_are_still_read() {
    let blocks = parse_info_blocks(WRAPPED);
    assert_eq!(blocks[0].get("component"), Some("xorg.driver"));
    assert_eq!(
        blocks[0].get("summary"),
        Some("Shared assets for the NVIDIA 580.xx Binary Driver")
    );
}

#[test]
fn a_name_line_that_does_not_wrap_keeps_working() {
    let block = &parse_info_blocks("Name                : vlc, version: 3.0.23, release: 203\n")[0];
    assert_eq!(
        (
            block.name.as_deref(),
            block.version.as_deref(),
            block.release.as_deref()
        ),
        (Some("vlc"), Some("3.0.23"), Some("203"))
    );
}

fn parse_one(output: &str) -> (String, String, String) {
    let block = parse_info_blocks(output).remove(0);
    (
        block.name.unwrap(),
        block.version.unwrap(),
        block.release.unwrap(),
    )
}

fn triple(name: &str, version: &str, release: &str) -> (String, String, String) {
    (name.into(), version.into(), release.into())
}

// Los tres puntos de corte de `align()` (pisi/cli/__init__.py), con paquetes reales del índice de Solus.
const CUT_AFTER_COMMA: &str = "Name                : anoise-media-community-extension1, version: 0.0.17,\n                      release: 10\n";
const CUT_AFTER_VERSION: &str = "Name                : gnome-shell-extension-native-window-placement, version:\n                      48.3, release: 58\n";
const CUT_AFTER_RELEASE: &str = "Name                : gstreamer-1.0-plugins-bad-libs, version: 1.26.7, release:\n                      120\n";

#[test]
fn a_cut_after_the_comma() {
    assert_eq!(
        parse_one(CUT_AFTER_COMMA),
        triple("anoise-media-community-extension1", "0.0.17", "10")
    );
}

#[test]
fn a_cut_after_the_version_key() {
    assert_eq!(
        parse_one(CUT_AFTER_VERSION),
        triple(
            "gnome-shell-extension-native-window-placement",
            "48.3",
            "58"
        )
    );
}

#[test]
fn a_cut_after_the_release_key() {
    // Antes se leía ('gstreamer-1.0-plugins-bad-libs 120', '1.26.7', ':').
    assert_eq!(
        parse_one(CUT_AFTER_RELEASE),
        triple("gstreamer-1.0-plugins-bad-libs", "1.26.7", "120")
    );
}

#[test]
fn a_line_that_does_not_wrap() {
    assert_eq!(
        parse_one("Name                : vlc, version: 3.0.21, release: 190\n"),
        triple("vlc", "3.0.21", "190")
    );
}

#[test]
fn the_release_is_never_a_stray_colon() {
    let half = "Name                : gstreamer-1.0-plugins-bad-libs, version: 1.26.7, release:";
    assert!(!RE_INFO_NAME_LINE.is_match(half));
}

#[test]
fn the_fields_after_a_release_cut_are_still_read() {
    let output = format!(
        "{CUT_AFTER_RELEASE}Summary             : GStreamer bad plugins libraries\nComponent           : multimedia.library\n"
    );
    let block = &parse_info_blocks(&output)[0];
    assert_eq!(
        block.name.as_deref(),
        Some("gstreamer-1.0-plugins-bad-libs")
    );
    assert_eq!(
        block.get("summary"),
        Some("GStreamer bad plugins libraries")
    );
    assert_eq!(block.get("component"), Some("multimedia.library"));
}

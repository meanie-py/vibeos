//! The CDs that people start themselves must ask before they install: unattended, setup formats the
//! first partition of the first disk. Only the install test's CD (bootcdregtest) runs by itself.

/// The values of `UnattendSetupEnabled` in an answer file, comments left out.
fn enabled(inf: &str) -> Vec<String> {
    inf.lines()
        .filter_map(|line| line.split(';').next()?.split_once('='))
        .filter(|(key, _)| key.trim().eq_ignore_ascii_case("UnattendSetupEnabled"))
        .map(|(_, value)| value.trim().trim_matches('"').to_ascii_lowercase())
        .collect()
}

#[test]
fn only_the_install_tests_cd_installs_without_asking() {
    assert_eq!(enabled(include_str!("../../../boot/bootdata/bootcd/unattend.inf")), ["no"]);
    assert_eq!(enabled(include_str!("../../../boot/bootdata/livecd/unattend.inf")), ["no"]);
    assert_eq!(enabled(include_str!("../../../boot/bootdata/bootcdregtest/unattend.inf")), ["yes"]);
}

#[test]
fn a_switch_that_is_on_is_seen_however_it_is_written() {
    assert_eq!(enabled("; UnattendSetupEnabled = no\r\nunattendsetupenabled=\"Yes\" ; on\r\n"), ["yes"]);
}

//! The stable toolchain pin, single-sourced from `rust-toolchain.toml` (compiled in, so a bump
//! rebuilds every consumer). Before this, `1.92.0` was copied into the artifact executor, its
//! cargo-identity audit and their fixtures, so a toolchain bump failed tooling on every copy
//! nobody remembered (rust-1.100-bump-plan.md §3a item 2). `.rust-nightly` was already
//! single-sourced the same way.

use std::sync::OnceLock;

const TOOLCHAIN_TOML: &str = include_str!("../../../rust-toolchain.toml");

/// The host triple the executor's toolchain directory is named for.
const HOST: &str = "x86_64-unknown-linux-gnu";

/// The `channel` of `[toolchain]` in `text`: the one `channel = "..."` line.
pub fn parse_channel(text: &str) -> Option<&str> {
    text.lines().map(str::trim).find_map(|l| {
        let rest = l.strip_prefix("channel")?.trim_start().strip_prefix('=')?.trim();
        rest.strip_prefix('"')?.strip_suffix('"')
    })
}

/// The pinned stable channel, e.g. `1.92.0`.
pub fn channel() -> &'static str {
    parse_channel(TOOLCHAIN_TOML)
        .expect("rust-toolchain.toml has no `channel = \"...\"` line under [toolchain]")
}

/// The rustup toolchain directory name, e.g. `1.92.0-x86_64-unknown-linux-gnu`.
pub fn rustup_name() -> &'static str {
    static NAME: OnceLock<String> = OnceLock::new();
    NAME.get_or_init(|| format!("{}-{HOST}", channel()))
}

/// The `rustc -V` prefix of the pinned compiler (`"rustc 1.92.0 "`).
pub fn rustc_identity_prefix() -> String {
    format!("rustc {} ", channel())
}

/// The `cargo -V` prefix of the pinned cargo (`"cargo 1.92.0 "`).
pub fn cargo_identity_prefix() -> String {
    format!("cargo {} ", channel())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_channel_is_the_toolchain_files_and_only_its() {
        assert_eq!(
            parse_channel("[toolchain]\n# channel = \"x\"\nchannel = \"1.100.1\"\nprofile = \"minimal\"\n"),
            Some("1.100.1")
        );
        assert_eq!(parse_channel("[toolchain]\nprofile = \"minimal\"\n"), None);
        // The compiled-in file parses, and the derived names agree with it.
        let c = channel();
        assert!(c.chars().next().is_some_and(|ch| ch.is_ascii_digit()), "{c}");
        assert_eq!(rustup_name(), format!("{c}-x86_64-unknown-linux-gnu"));
        assert_eq!(rustc_identity_prefix(), format!("rustc {c} "));
    }
}

//! Compatibility helpers for existing environment settings and saved artifacts.
use std::env::{self, VarError};
use std::ffi::OsString;

pub fn var_os(name: &str) -> Option<OsString> {
    env::var_os(name).or_else(|| {
        let suffix = name.strip_prefix("REDSPILER_")?;
        env::var_os(format!("MCHDL_{suffix}"))
    })
}

pub fn var(name: &str) -> Result<String, VarError> {
    var_os(name)
        .ok_or(VarError::NotPresent)?
        .into_string()
        .map_err(VarError::NotUnicode)
}

pub(crate) fn format_matches(actual: &str, expected: &str) -> bool {
    actual == expected
        || actual.strip_prefix("redstone-compiler.")
            .zip(expected.strip_prefix("redspiler."))
            .is_some_and(|(old, current)| old == current)
}

#[cfg(test)]
mod tests {
    use super::format_matches;

    #[test]
    fn accepts_legacy_format_identifiers_with_the_same_version() {
        assert!(format_matches("redspiler.mapping.v1", "redspiler.mapping.v1"));
        assert!(format_matches("redstone-compiler.mapping.v1", "redspiler.mapping.v1"));
        assert!(!format_matches("redstone-compiler.mapping.v2", "redspiler.mapping.v1"));
    }
}

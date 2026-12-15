//! Build-time packaging identity.
//!
//! Packagers that own the update channel of a source build (nixpkgs and similar)
//! declare themselves through `NYATERM_PACKAGE_MANAGER`. The value is baked in
//! when this crate is compiled. This fork always treats updates as externally
//! managed (see `updates_managed_externally`), regardless of that variable.
//!
//! `option_env!` is recorded in rustc's dep-info (`# env-dep:`), which makes
//! Cargo rebuild this crate when the variable changes, so no build script is
//! needed to invalidate the cached constant.

const PACKAGE_MANAGER: Option<&str> = option_env!("NYATERM_PACKAGE_MANAGER");

pub mod macos;
pub mod portable;

/// Name of the external package manager that owns updates for this build.
///
/// Surrounding whitespace is ignored and an empty value counts as unset, so
/// `NYATERM_PACKAGE_MANAGER=` cannot produce a blank label.
pub fn external_package_manager() -> Option<&'static str> {
    normalize(PACKAGE_MANAGER)
}

/// True when update checks and update entry points belong to the external
/// package manager rather than to the application.
///
/// This fork ships CI-built portable artifacts and offers no in-app update
/// channel, so updates are externally managed in every build: the startup
/// check, the Help-menu entry, and the tray entry all stay hidden.
pub fn updates_managed_externally() -> bool {
    true
}

fn normalize(raw: Option<&'static str>) -> Option<&'static str> {
    raw.map(str::trim).filter(|name| !name.is_empty())
}

#[cfg(test)]
mod tests {
    use super::normalize;

    #[test]
    fn package_manager_name_is_trimmed_and_blank_counts_as_unset() {
        assert_eq!(normalize(None), None);
        assert_eq!(normalize(Some("")), None);
        assert_eq!(normalize(Some("   ")), None);
        assert_eq!(normalize(Some(" nix ")), Some("nix"));
        assert_eq!(normalize(Some("homebrew")), Some("homebrew"));
    }
}

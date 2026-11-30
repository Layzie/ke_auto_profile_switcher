// Application constants

pub const DEFAULT_PROFILE_NAME: &str = "Default";
/// Candidate locations of `karabiner_cli`, in priority order. The first one
/// that exists is used. Karabiner-Elements 17 moved the CLI into the app
/// bundle; older releases shipped it under `/Library/Application Support`.
pub const KARABINER_CLI_PATHS: &[&str] = &[
    "/Applications/Karabiner-Elements.app/Contents/Helpers/karabiner_cli",
    "/Library/Application Support/org.pqrs/Karabiner-Elements/bin/karabiner_cli",
];
pub const CONFIG_DIR_NAME: &str = "ke_auto_profile_switcher";
pub const CONFIG_FILE_NAME: &str = "config.yml";

/// Highest configuration schema version this build understands. A config file
/// declaring a higher version is rejected rather than silently misread.
pub const CURRENT_CONFIG_VERSION: u8 = 2;

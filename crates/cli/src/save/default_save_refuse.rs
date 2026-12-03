//! DEFAULT_SAVE_REFUSE: the save rule's patterns when the config sets no save_refuse (SPEC-cli 02, "What may be
//! saved"). A bare const; save_rule_for_tests covers it.

/// SPEC-cli 02's default list in its order, read as .gitignore reads its lines (the last match decides, so the two
/// `!` lines let the example and sample env files through): secrets first, then build output snapshot does not
/// already leave out.
pub const DEFAULT_SAVE_REFUSE: [&str; 26] = [
    "**/.env",
    "**/.env.*",
    "!**/.env.example",
    "!**/.env.sample",
    "**/*.pem",
    "**/*.key",
    "**/*.p12",
    "**/*.pfx",
    "**/*.keystore",
    "**/id_rsa",
    "**/id_dsa",
    "**/id_ecdsa",
    "**/id_ed25519",
    "**/.netrc",
    "**/.npmrc",
    "**/.pypirc",
    "**/credentials.json",
    "**/*.o",
    "**/*.a",
    "**/*.so",
    "**/*.dylib",
    "**/*.dll",
    "**/*.exe",
    "**/*.class",
    "**/*.pyc",
    "**/__pycache__/**",
];

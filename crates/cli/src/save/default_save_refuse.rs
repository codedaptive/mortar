//! DEFAULT_SAVE_REFUSE: the save rule's patterns when the config sets no save_refuse (SPEC-cli 02, "What may be
//! saved"). Tested by default_save_refuse_tests (against SPEC-cli 02's list);
//! save_rule_for_tests reaches it through save_rule_for.

/// SPEC-cli 02's default list in its order: secrets first, then build output snapshot does not already leave out.
/// Each pattern here is matched against the whole path from the folder top, and reaches into subfolders only
/// through `**` (a leading `**/`, a `/**/` or a trailing `/**`; not .gitignore's reading). The list is read in
/// order, a leading `!` negates, and the last pattern that matches decides, so the two `!` lines let the example and
/// sample env files through.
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

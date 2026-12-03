//! DEFAULT_SAVE_REFUSE: the ordered default save-refusal patterns.

use super::DEFAULT_SAVE_REFUSE;

#[test]
fn bare_type_contract_default_save_refuse_matches_the_spec() {
    // SPEC-cli 02, "What may be saved".
    assert_eq!(
        DEFAULT_SAVE_REFUSE,
        [
            "**/.env", "**/.env.*", "!**/.env.example", "!**/.env.sample", "**/*.pem", "**/*.key", "**/*.p12",
            "**/*.pfx", "**/*.keystore", "**/id_rsa", "**/id_dsa", "**/id_ecdsa", "**/id_ed25519", "**/.netrc",
            "**/.npmrc", "**/.pypirc", "**/credentials.json", "**/*.o", "**/*.a", "**/*.so", "**/*.dylib",
            "**/*.dll", "**/*.exe", "**/*.class", "**/*.pyc", "**/__pycache__/**",
        ]
    );
}

use std::{fs, path::Path};

pub fn write_hook(common: &Path, name: &str, body: &[u8]) {
    let hooks = common.join("hooks");
    fs::create_dir_all(&hooks).unwrap();
    let path = hooks.join(name);
    fs::write(&path, body).unwrap();
    // An exec bit: git for Windows runs a hook through its own sh and neither sets nor reads one (SPEC-platforms, On Windows 4).
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
    }
}

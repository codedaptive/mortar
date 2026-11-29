//! The git shim body that can force join's replay onto its commit-by-commit fallback and traces which path ran.

/// A `write_path_shim` body. It answers the probe `replay -h` as an old git would (exit 129, so native replay
/// counts as unavailable) when MORTAR_FORCE_FALLBACK=1, and appends each replay (other than that probe),
/// merge-tree and commit-tree subcommand it runs to the file MORTAR_REPLAY_TRACE names. Every other call ends
/// in real git.
pub const REPLAY_FALLBACK_SHIM: &str = r#"if [ "$sub" = replay ] && [ "$after" = -h ]; then
  if [ "$MORTAR_FORCE_FALLBACK" = 1 ]; then
    printf 'forced unavailable replay\n' >&2
    exit 129
  fi
else
  case "$sub" in replay|merge-tree|commit-tree) printf '%s\n' "$sub" >>"$MORTAR_REPLAY_TRACE";; esac
fi
exec "$REAL_GIT" "$@"
"#;

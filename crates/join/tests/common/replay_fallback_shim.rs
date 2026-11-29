//! The git shim body that can force join's replay onto its commit-by-commit fallback and traces which path ran.

/// A `testkit::write_git_path_shim` body. It answers the probe `replay -h` as an old git would (exit 129, so native
/// replay counts as unavailable) when MORTAR_FORCE_FALLBACK=1, and otherwise lets real git answer it untraced. It
/// appends the subcommand name of every other replay, merge-tree and commit-tree call as one line to the file
/// MORTAR_REPLAY_TRACE names. Every call it does not answer itself ends in real git.
pub const REPLAY_FALLBACK_SHIM: &str = r#"if has_arg replay "$@" && has_arg -h "$@"; then
  if [ "${MORTAR_FORCE_FALLBACK:-}" = 1 ]; then
    printf 'forced unavailable replay\n' >&2
    exit 129
  fi
else
  for verb in replay merge-tree commit-tree; do
    if has_arg "$verb" "$@"; then printf '%s\n' "$verb" >>"$MORTAR_REPLAY_TRACE"; break; fi
  done
fi
exec "$real_git" "$@"
"#;

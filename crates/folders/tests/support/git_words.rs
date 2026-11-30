//! The shell shim_child puts before each git shim body it writes; tests/folders/shim_verbs.rs covers it.

/// POSIX sh defining `git_word <n> "$@"`: prints the nth non-option word of a git argv (word 1 the verb, word 2 the
/// first non-option word after it), or nothing when there is none, and always returns 0, so bodies under `set -eu`
/// can compare it directly. gitio runs `git -C <dir> <verb> ...` and ccvcslib runs `git -c k=v ... <verb> ...` with
/// the folder as its working directory, so a shim must find the verb by scanning, never by position.
/// Before the verb, `-C`, `-c`, `--git-dir` and `--work-tree` take the next word as their value and any other `-x`
/// word is a flag; after it, every `-x` word is skipped. The scan before the verb mirrors testkit's private `is_verb`
/// (testkit's write_git_path_verb_kill_shim.rs). Its variables carry the `gw_` prefix because sh functions share
/// globals with the body that calls them.
pub const GIT_WORDS: &[u8] = br#"git_word() {
  gw_want=$1
  shift
  gw_seen=0
  while [ "$#" -gt 0 ]; do
    case $1 in
      -C|-c|--git-dir|--work-tree)
        if [ "$gw_seen" -eq 0 ]; then
          [ "$#" -ge 2 ] || return 0
          shift 2
          continue
        fi
        shift
        continue
        ;;
      -*)
        shift
        continue
        ;;
    esac
    gw_seen=$((gw_seen + 1))
    if [ "$gw_seen" -eq "$gw_want" ]; then
      printf '%s\n' "$1"
      return 0
    fi
    shift
  done
  return 0
}
"#;

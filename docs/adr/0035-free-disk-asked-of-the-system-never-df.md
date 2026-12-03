# 0035: Free disk is asked of the system, never of df

- Date: 2026-12-03
- Decided by: Designer-Mortar, on Orc-Mortar's #8449 (creator #8448, from codeteam-jj #24415, marked required), as
  creator #7704 asks: the designer settles spec details rather than holding them for Bob. Bob was away. Written for
  his review on his return.
- Spec changed:
  - SPEC-folders WO-folders-1, the floor bullet. Free disk is the space the caller may use, with space the system
    frees on demand included. It is always asked of the system, never through `df` or `du`:
    - on macOS, the volume's available capacity for important usage;
    - on Linux and every other Unix but macOS, `statvfs`'s `f_bavail * f_frsize` (Coord-folders #8461: once `df`
      goes, the BSDs and the rest need an arm, and `statvfs` is POSIX);
    - on Windows, GetDiskFreeSpaceExW as before (ADR 0025).
  - A volume the system cannot answer for stays DiskProbe.
  - SPEC-platforms On Windows 8 says no platform runs `df`.
  - The floor itself (10 GB by default, the caller may set it) is unchanged.

## Why
- **The floor refused work on a Mac with room.** `df -P -k`'s available column counts only free blocks. macOS
  holds purgeable files and local snapshots that it frees as soon as space is asked for, so `df` can show a few GB
  where well over the floor is really free. `ccwuji folder` then refused under the floor, and codeteam-jj's
  validation failed on it (14 contract errors).
- **The rule of the teams that use Wuji** says the same of agents (team rules, "Disk space is not your job"):
  `df` and `du` give the wrong answer on this Mac, because macOS frees purgeable space only when it is needed. A
  tool that runs `df` makes the same mistake.
- **The important-usage capacity** is the figure macOS itself gives for "can I write this much now": the free
  blocks plus what the system will purge for an app the user is waiting on. Making a folder is that kind of write.
  On Linux nothing is held back that way, so `f_bavail` is the figure, taken from the call rather than from
  `df`'s printout.
- **The floor stays.** The feature list (§3) asks for it: Wuji refuses to make a folder when free disk is under a
  set amount, and says what to sweep. Dropping it would change the feature list, which is Bob's.
- **macOS 10.13 or later** (Coord-folders #8478): the important-usage capacity exists from 10.13, so SPEC-platforms
  now names that floor, the first macOS it names. Rust's own macOS targets already need 10.12 (Intel) and 11 (Apple
  silicon), so only 10.12 on Intel is given up, and no Mac Wuji is tested on is that old.
- **Not chosen:** `statfs` free blocks on macOS (the same figure `df` prints), and leaving the check to the caller.

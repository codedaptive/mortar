//! A step's throwaway repositories, their PATH (cargo's build output folder holding `ccwuji`, which the guard
//! hooks run too), and the runners for git, `ccwuji` and a killed program inside them.

mod crash;
mod crash_as_str;
mod ran;
mod ran_from_error;
mod ran_from_output;
mod ran_seen;
mod scratch;
mod scratch_close;
mod scratch_drop;
mod scratch_new;
mod scratch_path;
mod world;
mod world_bin_path;
mod world_ccwuji;
mod world_ccwuji_bin;
mod world_close;
mod world_command;
mod world_env;
mod world_git;
mod world_killed;
mod world_new;

#[cfg(test)]
mod ran_from_error_tests;
#[cfg(test)]
mod ran_seen_tests;
#[cfg(test)]
mod world_bin_path_tests;
#[cfg(test)]
mod world_env_tests;

pub use crash::Crash;
pub use ran::Ran;
pub use scratch::Scratch;
pub use world::World;
pub use world_bin_path::world_bin_path;
pub use world_env::world_env;

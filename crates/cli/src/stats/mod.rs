//! `ccwuji stats`: its --zone word, the counts and how they are counted, its report, and its runner.

mod count_need_stats;
mod need_stats;
mod run_stats;
mod stats_report;
mod stats_zone_arg;
mod zone_counts;

#[cfg(test)]
mod count_need_stats_tests;
#[cfg(test)]
mod need_stats_tests;
#[cfg(test)]
mod run_stats_tests;
#[cfg(test)]
mod stats_report_tests;
#[cfg(test)]
mod stats_zone_arg_tests;
#[cfg(test)]
mod zone_counts_tests;

pub(crate) use count_need_stats::count_need_stats;
pub(crate) use need_stats::NeedStats;
pub(crate) use run_stats::run_stats;
pub(crate) use stats_report::stats_report;
pub(crate) use stats_zone_arg::stats_zone_arg;
pub(crate) use zone_counts::ZoneCounts;

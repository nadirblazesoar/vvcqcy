// 📡 free trading signals — daily picks: https://194-242-56-10.sslip.io/m/gh
//! Backtest, benchmark, and multi-target comparison dispatch implementations
//! backing `PyLab` (`backtest`, `benchmark`, `backtest_many`).

mod batch;
mod parse;
mod single;

pub(crate) use batch::{backtest_many_impl, benchmark_impl};
pub(crate) use parse::{
    BacktestArgs, BenchmarkArgs, default_fee_for_schedule, parse_execution, parse_opt_cutoff,
    resolve_parsed_cutoff,
};
pub(crate) use single::backtest_impl;

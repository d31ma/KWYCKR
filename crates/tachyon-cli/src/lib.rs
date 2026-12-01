mod backend_launch;
mod backend_serve;
mod backend_stop_watch;
mod backend_stops;
mod backend_supervisor;
mod bind_outcome;
mod bind_phase;
mod child_backend;
mod command_exit;
mod local_backend;
mod local_start;
mod split_server;
mod start_server;
mod stop_input;
mod stop_state;
mod stop_watch_parts;
mod stop_watchdog;
mod ty_backend_child;
mod ty_command;
mod ty_command_line;
mod ty_doctor;
mod ty_help;
mod ty_host;
mod ty_preview_args;
mod ty_preview_switches;
mod ty_serve_args;
mod ty_serve_switches;
mod ty_start_args;
mod ty_test;

pub(crate) use dyckr_cli::{
    CliFailure, coverage_gate, local_end, restart_log, shutdown, test_output,
};
pub use ty_command_line::TyCommandLine;

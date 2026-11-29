#[cfg(test)]
#[allow(clippy::expect_used)]
mod controller_route_tests;
pub mod doctor;
#[cfg(test)]
mod layer_tests;
#[cfg(test)]
#[allow(clippy::expect_used)]
mod plain_handler_route_tests;
mod prepared_discovery;

pub use prepared_discovery::PreparedDiscovery;

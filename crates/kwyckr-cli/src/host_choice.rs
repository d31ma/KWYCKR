use dyckr_cli::CliFailure;
use kwyckr::KwyckrCode;
use kwyckr::{Failure, ServerHost};
use std::net::{IpAddr, Ipv4Addr};

pub struct HostChoice;

impl HostChoice {
    const REFUSED: u16 = 1301;
    const INVALID: u16 = 1302;

    pub fn resolve(
        explicit: Option<&str>,
        environment_names: &[&str],
    ) -> Result<ServerHost, Failure> {
        let value = Self::value(explicit, environment_names);
        Self::parsed(value)
    }

    pub fn port(
        explicit: Option<u16>,
        environment_names: &[&str],
        default: u16,
    ) -> Result<u16, Failure> {
        explicit.map_or_else(|| Self::environment_port(environment_names, default), Ok)
    }

    pub fn checked(
        host: Option<&str>,
        allow_non_loopback: bool,
    ) -> Result<Option<ServerHost>, Failure> {
        let host = host
            .map(|value| Self::resolve(Some(value), &[]))
            .transpose()?;
        Self::permitted(host, allow_non_loopback)
    }

    fn value(explicit: Option<&str>, environment_names: &[&str]) -> Option<String> {
        explicit
            .map(String::from)
            .or_else(|| Self::environment_text(environment_names))
    }

    fn environment_text(environment_names: &[&str]) -> Option<String> {
        environment_names
            .iter()
            .find_map(|name| Self::variable(name))
    }

    fn variable(name: &str) -> Option<String> {
        std::env::var(name)
            .ok()
            .filter(|value| !value.trim().is_empty())
    }

    fn parsed(value: Option<String>) -> Result<ServerHost, Failure> {
        let Some(value) = value else {
            return Ok(ServerHost::from(IpAddr::V4(Ipv4Addr::LOCALHOST)));
        };
        ServerHost::parse(&value).ok_or_else(|| Self::invalid_host(&value))
    }

    fn environment_port(environment_names: &[&str], default: u16) -> Result<u16, Failure> {
        let Some((name, value)) = Self::named_variable(environment_names) else {
            return Ok(default);
        };
        value.parse().map_err(|_| Self::invalid_port(&value, name))
    }

    fn named_variable<'a>(environment_names: &[&'a str]) -> Option<(&'a str, String)> {
        environment_names
            .iter()
            .find_map(|name| Self::variable(name).map(|value| (*name, value)))
    }

    fn permitted(
        host: Option<ServerHost>,
        allow_non_loopback: bool,
    ) -> Result<Option<ServerHost>, Failure> {
        let exposed = host
            .as_ref()
            .is_some_and(|host| !host.address().is_loopback());
        if [exposed, allow_non_loopback] == [true, false] {
            return Err(CliFailure::coded(
                KwyckrCode::from_number(Self::REFUSED),
                "Refusing to expose the server without explicit permission.",
                "Use a loopback host or pass --allow-non-loopback.",
            ));
        }
        Ok(host)
    }

    fn invalid_host(value: &str) -> Failure {
        CliFailure::coded(
            KwyckrCode::from_number(Self::INVALID),
            format!("Invalid host address '{value}'."),
            "Use an IPv4 or IPv6 address, localhost, or a name under .localhost.",
        )
    }

    fn invalid_port(value: &str, name: &str) -> Failure {
        CliFailure::coded(
            KwyckrCode::from_number(Self::INVALID),
            format!("Invalid port '{value}' from {name}."),
            "Use a TCP port from 0 through 65535.",
        )
    }
}

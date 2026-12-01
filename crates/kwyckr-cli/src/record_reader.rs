use crate::peer_link::PeerLink;
use dyckr_serve::backend_record::BackendRecord;
use dyckr_serve::rendezvous_folder::RendezvousFolder;
use std::net::SocketAddr;
use std::path::Path;

pub struct RecordReader;

impl RecordReader {
    const LARGEST_PID: u32 = 2_147_483_647;
    #[cfg(unix)]
    const KILL: &'static str = "/bin/kill";

    #[must_use]
    pub fn usable(root: &Path) -> Option<PeerLink> {
        let record = Self::record(root)?;
        let record = Self::alive(record)?;
        let address = Self::loopback(record.address.parse().ok()?)?;
        Some(PeerLink {
            address,
            secret: record.secret(),
        })
    }

    fn record(root: &Path) -> Option<BackendRecord> {
        let folder = RendezvousFolder::for_project(root).ok()?;
        BackendRecord::read(&folder).ok().flatten()
    }

    fn alive(record: BackendRecord) -> Option<BackendRecord> {
        let record = Self::single_process(record)?;
        Self::process_alive(record.pid).then_some(record)
    }

    fn single_process(record: BackendRecord) -> Option<BackendRecord> {
        Self::names_one_process(record.pid).then_some(record)
    }

    fn loopback(address: SocketAddr) -> Option<SocketAddr> {
        address.ip().is_loopback().then_some(address)
    }

    fn names_one_process(pid: u32) -> bool {
        (1..=Self::LARGEST_PID).contains(&pid)
    }

    #[cfg(unix)]
    fn process_alive(pid: u32) -> bool {
        std::process::Command::new(Self::KILL)
            .args(["-0", &pid.to_string()])
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .is_ok_and(|status| status.success())
    }

    #[cfg(not(unix))]
    fn process_alive(_pid: u32) -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::RecordReader;
    use std::net::SocketAddr;

    #[test]
    fn a_record_pid_of_zero_names_no_single_process() {
        assert!(!RecordReader::names_one_process(0));
    }

    #[test]
    fn a_record_pid_above_the_signed_range_names_no_single_process() {
        assert!(!RecordReader::names_one_process(4_294_967_295));
    }

    #[test]
    fn a_record_pid_in_range_names_one_process() {
        assert!(RecordReader::names_one_process(std::process::id()));
    }

    #[test]
    fn a_non_loopback_record_address_is_not_used() {
        let address: SocketAddr = "192.0.2.7:4000".parse().unwrap_or_else(|_| unreachable!());
        assert_eq!(RecordReader::loopback(address), None);
    }

    #[test]
    fn a_loopback_record_address_is_used() {
        let address: SocketAddr = "127.0.0.1:4000".parse().unwrap_or_else(|_| unreachable!());
        assert_eq!(RecordReader::loopback(address), Some(address));
    }

    #[cfg(unix)]
    #[test]
    fn the_running_test_process_is_alive_for_the_absolute_kill() {
        assert!(RecordReader::process_alive(std::process::id()));
    }

    #[cfg(not(unix))]
    #[test]
    fn without_unix_no_record_pid_counts_as_alive() {
        assert!(!RecordReader::process_alive(std::process::id()));
    }
}

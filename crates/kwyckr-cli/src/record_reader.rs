use crate::peer_link::PeerLink;
use std::net::SocketAddr;
use std::path::Path;
use yckr_serve::backend_record::BackendRecord;
use yckr_serve::rendezvous_folder::RendezvousFolder;

pub struct RecordReader;

impl RecordReader {
    const LARGEST_PID: u32 = 2_147_483_647;
    #[cfg(unix)]
    const KILL: &'static str = "/bin/kill";
    #[cfg(windows)]
    const SYSTEM_ROOT: &'static str = "SystemRoot";
    #[cfg(windows)]
    const DEFAULT_SYSTEM_ROOT: &'static str = "C:\\Windows";
    #[cfg(windows)]
    const TASKLIST: &'static str = "System32\\tasklist.exe";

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

    #[cfg(windows)]
    fn process_alive(pid: u32) -> bool {
        std::process::Command::new(Self::tasklist())
            .args(["/FI", &format!("PID eq {pid}"), "/FO", "CSV", "/NH"])
            .stdin(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .output()
            .is_ok_and(|output| Self::lists_pid(&output.stdout, pid))
    }

    #[cfg(windows)]
    fn tasklist() -> std::path::PathBuf {
        let root =
            std::env::var_os(Self::SYSTEM_ROOT).unwrap_or_else(|| Self::DEFAULT_SYSTEM_ROOT.into());
        Path::new(&root).join(Self::TASKLIST)
    }

    #[cfg(any(windows, test))]
    fn lists_pid(listing: &[u8], pid: u32) -> bool {
        String::from_utf8_lossy(listing).contains(&format!("\",\"{pid}\","))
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

    #[test]
    fn the_running_test_process_is_alive() {
        assert!(RecordReader::process_alive(std::process::id()));
    }

    #[test]
    fn a_finished_child_process_is_not_alive() {
        let mut child = finished_command()
            .spawn()
            .unwrap_or_else(|_| unreachable!());
        let pid = child.id();
        let _status = child.wait().unwrap_or_else(|_| unreachable!());
        assert!(!RecordReader::process_alive(pid));
    }

    #[test]
    fn a_csv_listing_with_the_pid_column_lists_the_pid() {
        let listing = b"\"kyckr.exe\",\"4242\",\"Console\",\"1\",\"10,000 K\"\r\n";
        assert!(RecordReader::lists_pid(listing, 4242));
    }

    #[test]
    fn a_listing_without_tasks_does_not_list_the_pid() {
        let listing = b"INFO: No tasks are running which match the specified criteria.\r\n";
        assert!(!RecordReader::lists_pid(listing, 4242));
    }

    #[test]
    fn a_pid_inside_another_number_is_not_listed() {
        let listing = b"\"kyckr.exe\",\"14242\",\"Console\",\"1\",\"4242 K\"\r\n";
        assert!(!RecordReader::lists_pid(listing, 4242));
    }

    #[cfg(unix)]
    fn finished_command() -> std::process::Command {
        std::process::Command::new("/usr/bin/true")
    }

    #[cfg(windows)]
    fn finished_command() -> std::process::Command {
        let mut command = std::process::Command::new("cmd");
        command.args(["/C", "exit"]);
        command
    }
}

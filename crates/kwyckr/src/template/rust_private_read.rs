use super::ServiceDefinition;
use super::nearest_name::NearestName;

pub(super) struct RustPrivateRead;

impl RustPrivateRead {
    pub(super) fn method(service: &ServiceDefinition, member: &str) -> Option<String> {
        let path = service
            .view_source()
            .filter(|path| path.extension().is_some_and(|extension| extension == "rs"))?;
        let source = std::fs::read_to_string(path).ok()?;
        let plain = NearestName::plain(member);
        source
            .lines()
            .filter_map(Self::private_method)
            .find(|name| NearestName::plain(name) == plain)
    }

    fn private_method(line: &str) -> Option<String> {
        let line = line.trim();
        let rest = line
            .strip_prefix("async ")
            .unwrap_or(line)
            .strip_prefix("fn ")?;
        let name = rest.split('(').next()?.trim();
        let receiver = rest[name.len()..].trim_start();
        let takes_self = [
            receiver.starts_with("(&self"),
            receiver.starts_with("(&mut self"),
        ];
        takes_self.contains(&true).then(|| name.to_owned())
    }
}

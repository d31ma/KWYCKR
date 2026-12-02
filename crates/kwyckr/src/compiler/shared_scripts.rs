use super::shared_assets::SharedAssets;
use crate::Failure;
use crate::annotation_layout::AuthoredDomGuard;
use std::path::{Path, PathBuf};
use yckr_core::native_site::SiteSettings;
use yckr_source::script_vendors::ScriptVendors;

pub(crate) struct SharedScripts;

impl SharedScripts {
    pub(super) fn prepare(
        root: &Path,
        assets: Vec<(PathBuf, Vec<u8>)>,
    ) -> Result<Vec<(PathBuf, Vec<u8>)>, Failure> {
        let site = SiteSettings::load(root)?;
        Self::require_vendor_files(&site, &assets)?;
        Self::prepare_assets(&site, assets)
    }

    pub(super) fn check_file(root: &Path, path: &Path, bytes: &[u8]) -> Result<(), Failure> {
        let site = SiteSettings::load(root)?;
        Self::check_source(&site, path, bytes)
    }

    fn prepare_assets(
        site: &SiteSettings,
        assets: Vec<(PathBuf, Vec<u8>)>,
    ) -> Result<Vec<(PathBuf, Vec<u8>)>, Failure> {
        assets
            .into_iter()
            .map(|(path, bytes)| Self::prepare_asset(site, path, bytes))
            .collect()
    }

    fn prepare_asset(
        site: &SiteSettings,
        path: PathBuf,
        bytes: Vec<u8>,
    ) -> Result<(PathBuf, Vec<u8>), Failure> {
        let source = PathBuf::from("client").join(&path);
        let vendor = ScriptVendors::verify_vendor(site, &source, &bytes)?;
        Self::check_authored(vendor, &source, &bytes)?;
        let bytes = Self::published_bytes(vendor, &path, bytes);
        Ok((path, bytes))
    }

    fn check_source(site: &SiteSettings, path: &Path, bytes: &[u8]) -> Result<(), Failure> {
        let vendor = ScriptVendors::verify_vendor(site, path, bytes)?;
        Self::check_authored(vendor, path, bytes)
    }

    fn require_vendor_files(
        site: &SiteSettings,
        assets: &[(PathBuf, Vec<u8>)],
    ) -> Result<(), Failure> {
        site.script_sources
            .keys()
            .try_for_each(|url| Self::require_vendor_file(url, assets))
    }

    fn require_vendor_file(url: &str, assets: &[(PathBuf, Vec<u8>)]) -> Result<(), Failure> {
        let path = Path::new(url.trim_start_matches('/'));
        if !assets.iter().any(|(asset, _)| asset == path) {
            return Err(ScriptVendors::failure(
                &PathBuf::from("client").join(path),
                "Declared script vendor is missing from captured client/shared resources.",
            ));
        }
        Ok(())
    }

    fn check_authored(vendor: bool, path: &Path, bytes: &[u8]) -> Result<(), Failure> {
        (!vendor)
            .then_some(())
            .map_or(Ok(()), |()| AuthoredDomGuard::check_bytes(path, bytes))
    }

    fn published_bytes(vendor: bool, path: &Path, bytes: Vec<u8>) -> Vec<u8> {
        if vendor {
            return bytes;
        }
        SharedAssets::strip_css_imports(path, bytes)
    }
}

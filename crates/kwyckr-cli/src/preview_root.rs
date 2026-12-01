use crate::build_target::BuildTarget;
use std::path::{Path, PathBuf};

pub struct PreviewRoot;

impl PreviewRoot {
    const DIST: &'static str = "dist";
    const WEB: &'static str = "web";
    const INDEX: &'static str = "index.html";
    const BUNDLE_PLACES: [&'static str; 3] = [
        "WebBundle",
        "Contents/Resources/WebBundle",
        "Resources/WebBundle",
    ];

    #[must_use]
    pub fn build_output(out_dir: &Path, target: BuildTarget) -> PathBuf {
        Self::output_for(out_dir, target)
    }

    #[must_use]
    pub fn resolve(project: &Path, out_dir: &Path, target: BuildTarget) -> PathBuf {
        let output = project.join(out_dir);
        let target_root = output.join(Self::target_name(target));
        let candidates = Self::candidates(&output, &target_root, target);
        Self::first_page(candidates).unwrap_or(target_root)
    }

    fn output_for(out_dir: &Path, target: BuildTarget) -> PathBuf {
        let web = target == BuildTarget::Web;
        let default_folder = out_dir == Path::new(Self::DIST);
        if [web, default_folder] == [true, true] {
            return out_dir.join(Self::WEB);
        }
        out_dir.to_path_buf()
    }

    fn candidates(output: &Path, target_root: &Path, target: BuildTarget) -> Vec<PathBuf> {
        let web = target == BuildTarget::Web;
        let mut candidates: Vec<PathBuf> =
            (!web).then(|| output.to_path_buf()).into_iter().collect();
        candidates.extend([target_root.join(Self::WEB), target_root.to_path_buf()]);
        candidates.extend(Self::app_bundles(target_root));
        candidates.extend(web.then(|| output.to_path_buf()));
        candidates
    }

    fn app_bundles(target_root: &Path) -> Vec<PathBuf> {
        std::fs::read_dir(target_root)
            .into_iter()
            .flatten()
            .flatten()
            .flat_map(|entry| Self::bundle_places(&entry.path()))
            .collect()
    }

    fn bundle_places(app: &Path) -> [PathBuf; 3] {
        Self::BUNDLE_PLACES.map(|place| app.join(place))
    }

    fn first_page(candidates: Vec<PathBuf>) -> Option<PathBuf> {
        candidates
            .into_iter()
            .find(|candidate| candidate.join(Self::INDEX).is_file())
    }

    const fn target_name(target: BuildTarget) -> &'static str {
        match target {
            BuildTarget::Web | BuildTarget::All => Self::WEB,
            BuildTarget::Macos => "macos",
            BuildTarget::Ios => "ios",
            BuildTarget::Linux => "linux",
            BuildTarget::Windows => "windows",
            BuildTarget::Android => "android",
        }
    }
}

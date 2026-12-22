#![allow(clippy::expect_used)]

use super::recording_backend::RecordingBackend;
use super::test_site::TestSite;

struct MarkerSite;

impl MarkerSite {
    const PAGE: &'static str = "client/pages/view.html";
    const PAGE_TAG: &'static str = "<test-view1 />";
    const VIEW_PATH: &'static str = "client/components/test/view1/view.html";
    const VIEW: &'static str = "<main aria-label=\"Home\"><h1>Home</h1></main>";
    const CONTROLLER_PATH: &'static str = "server/controllers/ObjectsController.js";
    const CONTROLLER: &'static str = "@RequestRoute('/{bucket}')\n@Public\nexport class ObjectsController {\n  @PutRoute('/{key...}')\n  putObject(@FromPath bucket, @FromPath key, @FromBodyFile file) {\n    return { bucket, key, file }\n  }\n\n  @GetRoute('/{key...}')\n  @FileAnswer('objects')\n  getObject(@FromPath bucket, @FromPath key) {\n    return `${bucket}/${key}`\n  }\n\n  @HeadRoute('/{key...}')\n  headObject(@FromPath key) {\n    return { key }\n  }\n\n  /** @returns {string} */\n  @PostRoute('/mirror')\n  @StartsJob('mirror')\n  postMirror(@FromPath bucket) {\n    return bucket\n  }\n\n  @GetRoute('/mirror/runs')\n  getRuns(@FromJobs('mirror') runs) {\n    return runs\n  }\n\n  @PatchRoute('/hosts')\n  @Allow(Admin)\n  @ChangesOutgoingHosts('buckets')\n  patchHosts(@FromPath bucket) {\n    return [bucket]\n  }\n}\n";
    const ROLE_PATH: &'static str = "server/roles/Admin.js";
    const ROLE: &'static str = "export default class Admin {}\n";
    const IDENTITY_PATH: &'static str = "server/controllers/AppIdentityProvider.js";
    const IDENTITY: &'static str = "@IdentityProvider\nexport class AppIdentityProvider {\n  identify(@FromHeader(\"x-test-user\") user, @FromHeader(\"x-test-roles\") roles) {\n    return { user, roles: roles.split(\",\") };\n  }\n}\n";
    const JOB_PATH: &'static str = "server/workers/mirror.js";
    const JOB: &'static str = "@Job({\"mostseconds\":60})\nexport class Handler {\n  /** @param {string} input */\n  static POST(input) { return { input }; }\n}\n";
}

#[tokio::test]
async fn page_server_accepts_controller_with_file_job_and_host_markers() {
    let root = tempfile::tempdir().expect("project");
    TestSite::write(root.path(), MarkerSite::PAGE, MarkerSite::PAGE_TAG);
    TestSite::write(root.path(), MarkerSite::VIEW_PATH, MarkerSite::VIEW);
    TestSite::write(
        root.path(),
        MarkerSite::CONTROLLER_PATH,
        MarkerSite::CONTROLLER,
    );
    TestSite::write(root.path(), MarkerSite::JOB_PATH, MarkerSite::JOB);
    TestSite::write(root.path(), MarkerSite::ROLE_PATH, MarkerSite::ROLE);
    TestSite::write(root.path(), MarkerSite::IDENTITY_PATH, MarkerSite::IDENTITY);
    let link = RecordingBackend::start(RecordingBackend::echo()).await;
    let bound = TestSite::bind_linked(root.path(), &TestSite::options(false), Some(link)).await;
    assert!(bound.is_ok(), "{:?}", bound.err());
}

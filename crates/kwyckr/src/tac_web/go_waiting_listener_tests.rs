#![allow(clippy::expect_used)]

use super::go_marker_proof_tests::GoMarkerProofs;
use serde_json::json;

struct GoWaitingListener;

impl GoWaitingListener {
    const FILES: [(&'static str, &'static str); 4] = [
        (
            "client/models/Note.go",
            "type Note struct {\n\tText string `json:\"text\"`\n}\n",
        ),
        (
            "client/setups/NoteSetup.go",
            "// @Setup\ntype NoteSetup struct{}\n\nfunc (NoteSetup) Configure(execution *BehaviorExecution) (*BehaviorConfiguration, error) {\n\treturn NewBehaviorConfiguration(), nil\n}\n",
        ),
        (
            "client/remotes/NoteClient.go",
            "// @HTTPClient(\"/api\")\ntype NoteClient interface {\n\t// @GetRequest(\"/note\")\n\tRead() (Note, error)\n}\n",
        ),
        (
            "client/services/InboxService.go",
            "// @Service\ntype InboxService struct {\n\t// @Needs\n\tnoteClient *NoteClient\n\tText       string\n\tStatus     float64\n}\n\n\
             // @OnEvent\nfunc (inbox *InboxService) Finished(finished UploadFinished) {\n\tinbox.Status = finished.Status\n\tnote, failure := inbox.noteClient.Read()\n\tif failure != nil {\n\t\tpanic(failure)\n\t}\n\tinbox.Text = note.Text\n}\n",
        ),
    ];

    const DRIVER: &'static str = "import { readFile } from 'node:fs/promises'\n\
         globalThis.fetch = async (url) => new Response(await readFile(url))\n\
         const answers = [{ value: { text: 'stored' } }, { error: { code: 'HTTP_NETWORK' } }]\n\
         const waiting = []\n\
         globalThis[Symbol.for('tachyon.tac.http')] = { start: () => ({ answer: new Promise((resolve) => { waiting.push(() => resolve(JSON.stringify(answers.shift()))) }), cancel() {} }) }\n\
         const { default: InboxService, __tachyon_event_plan__: plan } = await import('./InboxService.js')\n\
         const { default: ApplicationEvents } = await import('./application-events.mjs')\n\
         const drawn = []\n\
         let failures = 0\n\
         const inbox = new InboxService({})\n\
         const bus = new ApplicationEvents({ changed: () => { drawn.push(inbox.text) }, failed: () => { failures += 1 } })\n\
         bus.attach(inbox, plan.types[0], { applicationEventPublisher: null })\n\
         await bus.initialize(inbox)\n\
         const settle = () => new Promise((resolve) => setTimeout(resolve, 50))\n\
         const finish = async () => {\n\
         \x20 bus.send(inbox, 'UploadFinished', { upload: 'u1', id: 'f1', status: 201, body: '', truncated: false, error: '' })\n\
         \x20 await settle()\n\
         \x20 waiting.shift()()\n\
         \x20 await settle()\n\
         }\n\
         await finish()\n\
         const answered = { drawn: [...drawn], failures, status: inbox.status }\n\
         await finish()\n\
         console.log(JSON.stringify({ answered, refused: { drawn: [...drawn], failures } }))\n\
         process.exit(0)\n";
}

#[tokio::test]
async fn a_listener_that_waits_for_a_request_draws_the_view_after_the_answer() {
    if !GoMarkerProofs::tools_available() {
        assert!(
            std::env::var_os("CI").is_none(),
            "CI must provide go and node"
        );
        eprintln!("skipping: go or node is unavailable");
        return;
    }
    let root = tempfile::tempdir().expect("project");
    GoMarkerProofs::publish(root.path(), &GoWaitingListener::FILES, "InboxService").await;
    let report = GoMarkerProofs::drive(root.path(), GoWaitingListener::DRIVER);
    assert_eq!(
        report["answered"],
        json!({"drawn": ["stored"], "failures": 0, "status": 201}),
        "{report}"
    );
    assert_eq!(
        report["refused"],
        json!({"drawn": ["stored"], "failures": 1}),
        "{report}"
    );
}

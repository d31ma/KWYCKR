#![allow(clippy::expect_used)]

use super::go_marker_proof_tests::GoMarkerProofs;
use crate::required_toolchain::RequiredToolchain;
use serde_json::json;

struct GoFocusAfterWait;

impl GoFocusAfterWait {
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
            "client/services/SearchService.go",
            "import \"fmt\"\n\n// @Service\ntype SearchService struct {\n\t// @Needs\n\tnoteClient *NoteClient\n\t// @Needs\n\tfocus  Focus\n\tBefore string\n\tAfter  string\n}\n\n\
             func (search *SearchService) Open() {\n\tsearch.Before = fmt.Sprint(search.focus.Move(\"hit\"))\n\tsearch.noteClient.Read()\n\tsearch.After = fmt.Sprint(search.focus.Move(\"hit\"))\n}\n",
        ),
    ];

    const PAGE: &'static str = "import { readFile } from 'node:fs/promises'\n\
         globalThis.document = { activeElement: null, addEventListener: () => {} }\n";

    const CHECKS: &'static str = r"
const hit = { parentNode: null, getAttribute: () => 'hit', focus: () => { document.activeElement = hit } }
const host = { querySelectorAll: () => [hit] }
const waiting = []
globalThis.fetch = async (url) => new Response(await readFile(url))
globalThis[Symbol.for('tachyon.tac.http')] = { start: () => ({ answer: new Promise((resolve) => { waiting.push(() => resolve(JSON.stringify({ value: { text: 'stored' } }))) }), cancel() {} }) }
const { default: SearchService } = await import('./SearchService.js')
const shown = new SearchService({})
const hidden = new SearchService({})
TacFocus.connect({
  render: () => Promise.resolve(),
  views: (caller) => caller === shown ? [{ owner: 'view', host }] : [],
  owner: () => 'view',
})
const opened = [shown.open(), hidden.open()]
TacFocus.settle()
document.activeElement = null
for (const answer of waiting.reverse()) answer()
await Promise.all(opened)
TacFocus.settle()
console.log(JSON.stringify({
  shown: [shown.before, shown.after],
  hidden: [hidden.before, hidden.after],
  focused: document.activeElement === hit,
  released: TacWebApis.caller === null,
}))
process.exit(0)
";

    const REFUSED: &'static str = "Focus works only for a service that a shown component uses.";

    fn driver() -> String {
        [
            Self::PAGE,
            include_str!("../template/tac-focus.js"),
            include_str!("../template/tac-web.js"),
            Self::CHECKS,
        ]
        .join("\n")
    }
}

#[tokio::test]
async fn a_go_service_moves_focus_after_it_waited_for_a_request() {
    if !RequiredToolchain::checked("go or node", GoMarkerProofs::tools_available()) {
        return;
    }
    let root = tempfile::tempdir().expect("project");
    GoMarkerProofs::publish(root.path(), &GoFocusAfterWait::FILES, "SearchService").await;
    let report = GoMarkerProofs::drive(root.path(), &GoFocusAfterWait::driver());
    assert_eq!(report["shown"], json!(["<nil>", "<nil>"]), "{report}");
    assert_eq!(
        report["hidden"],
        json!([GoFocusAfterWait::REFUSED, GoFocusAfterWait::REFUSED]),
        "{report}"
    );
    assert_eq!(report["focused"], true, "{report}");
    assert_eq!(report["released"], true, "{report}");
}

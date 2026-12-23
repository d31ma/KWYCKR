use yckr_core::node_driver::NodeDriver;

struct EventFailureDriver;

impl EventFailureDriver {
    const RUNTIME: &'static str = include_str!("tac-client.js");
    const HARNESS: &'static str = r"
const marks = []
const reported = []
let renderFailure = null
const markDocument = (name, value) => { marks.push(`${name}=${value}`) }
globalThis.reportError = (error) => { reported.push(error.message) }
const render = async () => { if (renderFailure) { reportError(renderFailure); throw renderFailure } }
const memberTarget = (owner, path) => [owner, path]
const resolveEventArgument = async (argument) => argument
const NativeState = { methods: new Set() }
const Elements = { listeners: new Map() }
const TacEventOptions = {
  holder: () => null,
  listener: (binding, handle) => handle,
  listensAbove: () => false,
}
const owner = {
  works() {},
  throws() { throw new Error('the save failed') },
  async rejects() { throw new Error('the answer was refused') },
}
const click = async (handler, failure = null) => {
  marks.length = 0
  reported.length = 0
  renderFailure = failure
  const button = { addEventListener(type, deliver) { this.deliver = deliver } }
  bindEvent(button, 'click', { handler }, { owner }, 'key')
  await button.deliver({})
  return { marks: [...marks], reported: [...reported] }
}
console.log(JSON.stringify([
  await click('works'),
  await click('throws'),
  await click('rejects'),
  await click('missing'),
  await click('works', new Error('the page failed')),
]))
";

    fn run() -> serde_json::Value {
        let first = Self::RUNTIME
            .find("const bindEvent = ")
            .expect("event part");
        let last = Self::RUNTIME
            .find("class BoundAttribute {")
            .expect("attribute part");
        let source = format!("{}{}", &Self::RUNTIME[first..last], Self::HARNESS);
        let mut command = NodeDriver::command();
        command.args(["--input-type=module", "--eval", &source]);
        let output = NodeDriver::output(&mut command).expect("node harness");
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(
            output.status.success(),
            "{stdout}{}",
            String::from_utf8_lossy(&output.stderr)
        );
        serde_json::from_str(stdout.trim()).expect("results")
    }

    fn failed(message: &str) -> serde_json::Value {
        serde_json::json!({
            "marks": ["tachyonEventError=handler_failed"],
            "reported": [message],
        })
    }
}

#[test]
fn a_failed_event_handler_reports_its_error_once_to_the_page() {
    if !NodeDriver::available() {
        eprintln!("skipping: node is unavailable");
        return;
    }
    assert_eq!(
        EventFailureDriver::run(),
        serde_json::json!([
            {"marks": ["tachyonEvents=handled"], "reported": []},
            EventFailureDriver::failed("the save failed"),
            EventFailureDriver::failed("the answer was refused"),
            EventFailureDriver::failed("Handler 'missing' is not available."),
            EventFailureDriver::failed("the page failed"),
        ])
    );
}

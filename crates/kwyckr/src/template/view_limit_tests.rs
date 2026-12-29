use yckr_core::node_driver::NodeDriver;

struct ViewLimitDriver;

impl ViewLimitDriver {
    const RUNTIME: &'static str = include_str!("tac-client.js");
    const HARNESS: &'static str = r#"
const reported = []
const marks = []
globalThis.reportError = (error) => { reported.push(`${error.name}: ${error.message}`) }
globalThis.scrollX = 0
globalThis.scrollY = 0
globalThis.scrollTo = () => {}
const piece = () => ({ append() {} })
globalThis.document = { createDocumentFragment: piece, documentElement: { dataset: {} } }
const markDocument = (name, value) => { marks.push(`${name}=${value}`) }
const Rendering = { current: null, renderAgain: false, nodeCount: 0, iterationCount: 0 }
const NativeState = { writes: Promise.resolve() }
const Page = { owner: null }
const TacFocus = { settle() {} }
const Elements = { rootContext: {} }
const evaluate = async (value) => value
const childEnvironment = (environment) => environment
const ownedEnvironment = () => ({})
const renderText = async () => piece()
const finishRender = () => { Rendering.current = null }
const announceRendered = () => {}
let nodes = []
const renderDocument = async (environment) => {
  Rendering.nodeCount = 0
  Rendering.iterationCount = 0
  await renderNodes(nodes, environment, 'body')
}
const text = { k: 'text' }
const loop = (count, children) => ({ k: 'iteration', binding: 'row', iterable: Array(count).fill(0), children })
const counted = (to) => ({ k: 'counted', binding: 'i', from: 0, comparison: 'lt', to, step: 1, children: [] })
const draw = async (view) => {
  reported.length = 0
  marks.length = 0
  nodes = [view]
  await render().catch(() => {})
  return { marks: [...marks], reported: [...reported] }
}
console.log(JSON.stringify([
  await draw(loop(10000, [text])),
  await draw(counted(10000)),
  await draw(loop(10001, [text])),
  await draw(counted(10001)),
  await draw(loop(11, [loop(10000, [])])),
  await draw(loop(1000, Array(100).fill(text))),
]))
"#;

    fn part(start: &str, end: &str) -> &'static str {
        let first = Self::RUNTIME.find(start).expect("start of the part");
        let last = Self::RUNTIME.find(end).expect("end of the part");
        &Self::RUNTIME[first..last]
    }

    fn run() -> serde_json::Value {
        let source = format!(
            "{}{}{}",
            Self::part("const countIteration = ", "class TacElements {"),
            Self::part("const render = async ", "const finishRender = "),
            Self::HARNESS
        );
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

    fn drawn() -> serde_json::Value {
        serde_json::json!({ "marks": ["tachyonRendered=client"], "reported": [] })
    }

    fn refused(problem: &str) -> serde_json::Value {
        let message = format!(
            "RangeError: {problem} The view was not updated. Show fewer items at a time, for example one page of a long list."
        );
        serde_json::json!({
            "marks": ["tachyonRenderError=render_failed"],
            "reported": [message],
        })
    }
}

#[test]
fn a_view_over_a_limit_reports_the_loop_the_limit_and_what_to_do() {
    if !NodeDriver::available() {
        eprintln!("skipping: node is unavailable");
        return;
    }
    assert_eq!(
        ViewLimitDriver::run(),
        serde_json::json!([
            ViewLimitDriver::drawn(),
            ViewLimitDriver::drawn(),
            ViewLimitDriver::refused(
                "The loop \"row\" has 10001 items, but a loop can show at most 10000."
            ),
            ViewLimitDriver::refused("The loop \"i\" runs more than 10000 times."),
            ViewLimitDriver::refused("The loops of this view run more than 100000 times together."),
            ViewLimitDriver::refused("This view has more than 100000 nodes."),
        ])
    );
}

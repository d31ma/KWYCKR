use yckr_core::node_driver::NodeDriver;

struct EmptyAnswerDriver;

impl EmptyAnswerDriver {
    const RUNTIME: &'static str = include_str!("tac-client.js");
    const HARNESS: &'static str = r"
globalThis.location = { href: 'https://app.example/page' }
const answers = {
  '/empty': () => new Response('', { status: 200, headers: { 'content-length': '0', 'x-request': 'one' } }),
  '/text': () => new Response('[1]', { status: 200, headers: { 'content-length': '3' } }),
  '/refused': () => new Response('', { status: 404, headers: { 'content-length': '0' } }),
}
globalThis.fetch = async (request) => answers[new URL(request.url).pathname]()
const read = async (path) => {
  const response = await clientRequest(path, { method: 'DELETE' })
  return [response.status, await response.text(), response.headers.get('x-request')]
}
console.log(JSON.stringify([await read('/empty'), await read('/text'), await read('/refused')]))
";

    fn run() -> serde_json::Value {
        let first = Self::RUNTIME
            .find("const openStaticCache = ")
            .expect("cache part");
        let last = Self::RUNTIME
            .find("const webStorage = ")
            .expect("storage part");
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
}

#[test]
fn an_empty_ok_answer_reaches_the_service_as_an_answer_without_content() {
    if !NodeDriver::available() {
        eprintln!("skipping: node is unavailable");
        return;
    }
    assert_eq!(
        EmptyAnswerDriver::run(),
        serde_json::json!([[204, "", "one"], [200, "[1]", null], [404, "", null]])
    );
}

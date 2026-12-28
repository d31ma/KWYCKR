use yckr_core::node_driver::NodeDriver;

struct RequestCredentialsDriver;

impl RequestCredentialsDriver {
    const CLIENT: &'static str = include_str!("tac-client.js");
    const SERVICES: &'static str = include_str!("tac-http.js");
    const STUBS: &'static str = r#"
const [wanted, server] = process.argv.slice(1)
globalThis.location = new URL('https://app.example.com/notes')
const metas = {
  'meta[name="request-credentials"]': wanted,
  'meta[name="tachyon-yon-origin"]': server,
  'meta[name="tachyon-yon-origins"]': '{"files":"https://files.example.com"}',
}
globalThis.document = { querySelector: (selector) => metas[selector] ? { content: metas[selector] } : null }
const sent = []
globalThis.fetch = async (input, init) => {
  const request = new Request(input, init)
  sent.push(`${request.method} ${request.url} ${request.credentials}`)
  return new Response('{}', { headers: { 'content-type': 'application/json' } })
}
"#;
    const DRIVER: &'static str = r"
const exchange = (request, transport) => __tachyon_client_exchange__({ query: {}, headers: {}, maxResponseBytes: 1024, ...request }, transport)
const page = (method, path, extra = {}) => exchange({ method, path, ...extra }, clientRequest)
const service = async (method, path, extra = {}) => {
  const command = { method, path, redirect: 'error', credentials: 'omit', deadline: Date.now() + 5000, maxResponseBytes: 1024, ...extra }
  const answer = JSON.parse(await globalThis[Symbol.for('tachyon.tac.http')].start(JSON.stringify(command)).answer)
  if (answer.error) throw new Error(answer.error.code)
}
const report = {}
for (const [name, send] of Object.entries({ page, service })) {
  await send('GET', '/api/tasks')
  await send('POST', '/api/sessions', { body: { name: 'one' } })
  await send('GET', '/api/news', { publicRead: true })
  await send('GET', '/.tachyon/origin/files/list')
  report[name] = sent.splice(0)
}
console.log(JSON.stringify(report))
";

    fn client_request() -> &'static str {
        let start = Self::CLIENT.find("class EmptyAnswer").expect("EmptyAnswer");
        let end = Self::CLIENT
            .find("\nconst webStorage")
            .expect("clientRequest end");
        &Self::CLIENT[start..end]
    }

    fn run(wanted: &str, server: &str) -> serde_json::Value {
        let source = [
            Self::STUBS,
            yckr_source::shared_runtimes::SharedRuntimes::CLIENT_JAVASCRIPT,
            Self::client_request(),
            Self::SERVICES,
            Self::DRIVER,
        ]
        .join("\n");
        let mut command = NodeDriver::command();
        command.args(["--input-type=module", "--eval", &source, wanted, server]);
        let output = NodeDriver::output(&mut command).expect("node harness");
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(
            output.status.success(),
            "{stdout}{}",
            String::from_utf8_lossy(&output.stderr)
        );
        serde_json::from_str(stdout.trim()).expect("report")
    }

    fn assert_sent(wanted: &str, server: &str, expected: &[&str]) {
        if !NodeDriver::available() {
            eprintln!("skipping: node is unavailable");
            return;
        }
        let report = Self::run(wanted, server);
        for sender in ["page", "service"] {
            assert_eq!(report[sender], serde_json::json!(expected), "{sender}");
        }
    }
}

#[test]
fn a_page_that_asks_for_it_sends_cookies_to_its_own_origin_only() {
    RequestCredentialsDriver::assert_sent(
        "same-origin",
        "",
        &[
            "GET https://app.example.com/api/tasks same-origin",
            "POST https://app.example.com/api/sessions same-origin",
            "GET https://app.example.com/api/news omit",
            "GET https://files.example.com/list omit",
        ],
    );
}

#[test]
fn a_server_on_another_origin_never_gets_cookies() {
    RequestCredentialsDriver::assert_sent(
        "same-origin",
        "https://api.example.com",
        &[
            "GET https://api.example.com/api/tasks omit",
            "POST https://api.example.com/api/sessions omit",
            "GET https://api.example.com/api/news omit",
            "GET https://files.example.com/list omit",
        ],
    );
}

#[test]
fn a_page_without_the_setting_sends_no_cookies() {
    RequestCredentialsDriver::assert_sent(
        "",
        "",
        &[
            "GET https://app.example.com/api/tasks omit",
            "POST https://app.example.com/api/sessions omit",
            "GET https://app.example.com/api/news omit",
            "GET https://files.example.com/list omit",
        ],
    );
}

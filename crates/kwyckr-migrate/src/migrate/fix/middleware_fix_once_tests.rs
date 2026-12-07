use super::MigrationFix;
use std::fs;
use yckr_core::one_test_per_case;

struct OldMiddleware {
    extension: &'static str,
    source: &'static str,
}

impl OldMiddleware {
    const ALL: [Self; 9] = [
        Self {
            extension: "js",
            source: r"
export class Handler {
  static GET(request) {
    return new Response(null, { status: 204, headers: { 'x-phase': `seen-${request.method}` } })
  }

  static POST(request) {
    return new Response(null, { status: 204, headers: { 'x-phase': `seen-${request.method}` } })
  }
}
",
        },
        Self {
            extension: "ts",
            source: r"
export class Handler {
  static GET(request: Request): Response {
    return new Response(null, { status: 204, headers: { 'x-phase': `seen-${request.method}` } })
  }

  static POST(request: Request): Response {
    return new Response(null, { status: 204, headers: { 'x-phase': `seen-${request.method}` } })
  }
}
",
        },
        Self {
            extension: "py",
            source: r#"
class Handler:
    @staticmethod
    def GET(request):
        return (204, {"x-phase": "seen-" + request.get_method()}, "")

    @staticmethod
    def POST(request):
        return (204, {"x-phase": "seen-" + request.get_method()}, "")
"#,
        },
        Self {
            extension: "php",
            source: r"<?php
final class Handler
{
    public static function GET(): void
    {
        header('x-phase: seen-' . $_SERVER['REQUEST_METHOD']);
    }

    public static function POST(): void
    {
        header('x-phase: seen-' . $_SERVER['REQUEST_METHOD']);
    }
}
",
        },
        Self {
            extension: "java",
            source: r#"
class Handler {
    static void GET(com.sun.net.httpserver.HttpExchange exchange) throws java.io.IOException {
        exchange.getResponseHeaders().add("x-phase", "seen-" + exchange.getRequestMethod());
        exchange.sendResponseHeaders(204, -1);
    }

    static void POST(com.sun.net.httpserver.HttpExchange exchange) throws java.io.IOException {
        exchange.getResponseHeaders().add("x-phase", "seen-" + exchange.getRequestMethod());
        exchange.sendResponseHeaders(204, -1);
    }
}
"#,
        },
        Self {
            extension: "kt",
            source: r#"
object Handler {
    fun GET(exchange: com.sun.net.httpserver.HttpExchange) {
        exchange.responseHeaders.add("x-phase", "seen-" + exchange.requestMethod)
        exchange.sendResponseHeaders(204, -1)
    }

    fun POST(exchange: com.sun.net.httpserver.HttpExchange) {
        exchange.responseHeaders.add("x-phase", "seen-" + exchange.requestMethod)
        exchange.sendResponseHeaders(204, -1)
    }
}
"#,
        },
        Self {
            extension: "cs",
            source: r#"
sealed class Handler {
    public static HttpResponseMessage GET(HttpRequestMessage request)
    {
        var response = new HttpResponseMessage(System.Net.HttpStatusCode.NoContent);
        response.Headers.Add("x-phase", "seen-" + request.Method.Method);
        return response;
    }

    public static HttpResponseMessage POST(HttpRequestMessage request)
    {
        var response = new HttpResponseMessage(System.Net.HttpStatusCode.NoContent);
        response.Headers.Add("x-phase", "seen-" + request.Method.Method);
        return response;
    }
}
"#,
        },
        Self {
            extension: "rs",
            source: r#"
struct Handler;
impl Handler {
    #[allow(non_snake_case)]
    fn GET(request: &http::Request<Vec<u8>>) -> http::Response<Vec<u8>> {
        let phase = format!("seen-{}", request.method());
        http::Response::builder().status(204).header("x-phase", phase).body(Vec::new()).unwrap_or_default()
    }

    #[allow(non_snake_case)]
    fn POST(request: &http::Request<Vec<u8>>) -> http::Response<Vec<u8>> {
        let phase = format!("seen-{}", request.method());
        http::Response::builder().status(204).header("x-phase", phase).body(Vec::new()).unwrap_or_default()
    }
}
"#,
        },
        Self {
            extension: "dart",
            source: r"import 'package:shelf/shelf.dart';

class Handler {
  Response GET(Request request) =>
      Response(204, headers: {'x-phase': 'seen-${request.method}'});

  Response POST(Request request) =>
      Response(204, headers: {'x-phase': 'seen-${request.method}'});
}
",
        },
    ];

    const EXTENSIONS: [&'static str; 9] =
        ["js", "ts", "py", "php", "java", "kt", "cs", "rs", "dart"];

    fn source_of(wanted: &str) -> &'static str {
        Self::ALL
            .iter()
            .find(|case| case.extension == wanted)
            .map(|case| case.source)
            .expect("a case for the extension")
    }
}

fn old_middleware_is_fixed_once_and_then_stays_fixed(extension: &str) {
    let root = tempfile::tempdir().expect("project");
    let name = format!("middleware.{extension}");
    fs::write(root.path().join(&name), OldMiddleware::source_of(extension))
        .expect("middleware source");
    let plan = MigrationFix::plan(root.path()).expect("plan");
    assert_eq!(plan.change_count(), 1, "{}", plan.to_text(false));
    plan.write(root.path()).expect("write");
    let again = MigrationFix::plan(root.path()).expect("second plan");
    assert_eq!(again.change_count(), 0, "{}", again.to_text(false));
}

one_test_per_case!(
    old_middleware_is_fixed_in_one_change_that_a_second_plan_leaves_alone,
    old_middleware_is_fixed_once_and_then_stays_fixed,
    all OldMiddleware::ALL.iter().map(|case| case.extension),
    [
        javascript => OldMiddleware::EXTENSIONS[0],
        typescript => OldMiddleware::EXTENSIONS[1],
        python => OldMiddleware::EXTENSIONS[2],
        php => OldMiddleware::EXTENSIONS[3],
        java => OldMiddleware::EXTENSIONS[4],
        kotlin => OldMiddleware::EXTENSIONS[5],
        csharp => OldMiddleware::EXTENSIONS[6],
        rust => OldMiddleware::EXTENSIONS[7],
        dart => OldMiddleware::EXTENSIONS[8],
    ]
);

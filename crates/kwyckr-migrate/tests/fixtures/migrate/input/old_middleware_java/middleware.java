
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

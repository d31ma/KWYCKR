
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

private enum MacOsCapabilityRoute {
    static let path = "/__tachyon/capability/"
    static let prefixes = ["filePicker.", "loginItem.", "application."]
    nonisolated(unsafe) private static var pending: Set<ObjectIdentifier> = []

    static func start(_ webView: WKWebView, _ task: WKURLSchemeTask) -> Bool {
        guard let url = task.request.url, url.host == "bundle", url.path.hasPrefix(path) else { return false }
        let capability = String(url.path.dropFirst(path.count))
        guard task.request.httpMethod == "POST", prefixes.contains(where: capability.hasPrefix), capability.utf8.count <= 64,
              task.request.value(forHTTPHeaderField: "X-Tachyon-Capability") == capability,
              task.request.mainDocumentURL.map({ $0.scheme == "tachyon-app" && $0.host == "bundle" }) ?? false,
              let body = task.request.httpBody, body.count <= 65536,
              let request = String(data: body, encoding: .utf8).flatMap(kwyckrParseJSONRequest),
              let payload = kwyckrCanonicalJSONRequest(request) else {
            task.didFailWithError(NSError(domain: "KwyckrCapability", code: 1))
            return true
        }
        let key = ObjectIdentifier(task as AnyObject)
        pending.insert(key)
        DispatchQueue.main.async {
            let answer = MainActor.assumeIsolated {
                answers(webView, capability) ? NativeBridge.shared.handle(capability, payload) : "{\"status\":\"unavailable\"}"
            }
            guard pending.remove(key) != nil else { return }
            respond(task, answer)
        }
        return true
    }

    @MainActor
    private static func answers(_ webView: WKWebView, _ capability: String) -> Bool {
        NativeBridge.shared.webView === webView || capability.hasPrefix(MacOsLoginItem.prefix) || capability.hasPrefix(MacOsApplicationQuit.prefix)
    }

    static func stop(_ task: WKURLSchemeTask) {
        pending.remove(ObjectIdentifier(task as AnyObject))
    }

    private static func respond(_ task: WKURLSchemeTask, _ answer: String) {
        let data = Data(answer.utf8)
        guard let url = task.request.url, let response = HTTPURLResponse(
            url: url,
            statusCode: 200,
            httpVersion: "HTTP/1.1",
            headerFields: [
                "Content-Type": "application/json",
                "Content-Length": String(data.count),
                "Cache-Control": "no-store",
                "X-Content-Type-Options": "nosniff",
            ]
        ) else {
            task.didFailWithError(NSError(domain: "KwyckrCapability", code: 2))
            return
        }
        task.didReceive(response)
        task.didReceive(data)
        task.didFinish()
    }
}

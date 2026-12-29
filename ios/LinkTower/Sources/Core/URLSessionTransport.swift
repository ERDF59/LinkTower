import Foundation

private final class NoRedirectDelegate: NSObject, URLSessionTaskDelegate {
    func urlSession(
        _ session: URLSession,
        task: URLSessionTask,
        willPerformHTTPRedirection response: HTTPURLResponse,
        newRequest request: URLRequest,
        completionHandler: @escaping (URLRequest?) -> Void
    ) {
        completionHandler(nil)
    }
}

final class URLSessionTransport {
    private let session: URLSession
    private let delegate = NoRedirectDelegate()
    private let cookieLock = NSLock()
    private var cookiesByHost: [String: [String: HTTPCookie]] = [:]

    init() {
        let cfg = URLSessionConfiguration.ephemeral
        cfg.httpCookieStorage = nil
        cfg.httpShouldSetCookies = false
        cfg.urlCache = nil
        cfg.requestCachePolicy = .reloadIgnoringLocalAndRemoteCacheData
        cfg.connectionProxyDictionary = [:]
        self.session = URLSession(configuration: cfg, delegate: delegate, delegateQueue: nil)
    }

    func clearCookies() {
        cookieLock.lock()
        cookiesByHost.removeAll()
        cookieLock.unlock()
    }

    private func saveCookies(from response: HTTPURLResponse, for url: URL) {
        guard let host = url.host?.lowercased(),
              let rawHeaders = response.allHeaderFields as? [String: String] else { return }
        let parsed = HTTPCookie.cookies(withResponseHeaderFields: rawHeaders, for: url)
        guard !parsed.isEmpty else { return }
        cookieLock.lock()
        var hostMap = cookiesByHost[host] ?? [:]
        let now = Date()
        for cookie in parsed {
            if let exp = cookie.expiresDate, exp <= now {
                hostMap.removeValue(forKey: cookie.name)
            } else {
                hostMap[cookie.name] = cookie
            }
        }
        cookiesByHost[host] = hostMap
        cookieLock.unlock()
    }

    private func cookieHeader(for url: URL) -> String? {
        guard let host = url.host?.lowercased() else { return nil }
        cookieLock.lock()
        var hostMap = cookiesByHost[host] ?? [:]
        let now = Date()
        var pairs: [String] = []
        for (name, cookie) in hostMap {
            if let exp = cookie.expiresDate, exp <= now {
                hostMap.removeValue(forKey: name)
                continue
            }
            if cookie.path.isEmpty || url.path.hasPrefix(cookie.path) {
                pairs.append("\(cookie.name)=\(cookie.value)")
            }
        }
        cookiesByHost[host] = hostMap
        cookieLock.unlock()
        return pairs.isEmpty ? nil : pairs.joined(separator: "; ")
    }

    func execute(method: String, urlString: String, contentType: String, body: String, timeoutMs: UInt64) -> String {
        guard let url = URL(string: urlString) else {
            return encodeJson(["status": 0, "error": "Invalid URL"])
        }
        var request = URLRequest(url: url)
        request.httpMethod = method.uppercased()
        let timeoutSec = max(2.0, min(60.0, Double(timeoutMs) / 1000.0))
        request.timeoutInterval = timeoutSec
        request.setValue("application/json, text/plain, */*", forHTTPHeaderField: "Accept")

        if let cookieVal = cookieHeader(for: url) {
            request.setValue(cookieVal, forHTTPHeaderField: "Cookie")
        }

        if let scheme = url.scheme, let host = url.host {
            let formattedHost = host.contains(":") ? "[\(host)]" : host
            let defaultPort = (scheme == "http" && (url.port ?? 80) == 80) || (scheme == "https" && (url.port ?? 443) == 443)
            let origin = defaultPort ? "\(scheme)://\(formattedHost)" : "\(scheme)://\(formattedHost):\(url.port ?? 80)"
            if urlString.contains("/cgi-bin/luci/") || urlString.contains("/ubus/") {
                request.setValue("\(origin)/cgi-bin/luci/admin/modem/cmodem", forHTTPHeaderField: "Referer")
            } else if urlString.contains("/fh_api/")
                        || urlString.contains("/api/tmp/FH")
                        || urlString.contains("/api/sign/")
                        || urlString.contains("/tmp/FH")
                        || urlString.contains("/sign/DO_WEB_LOGIN") {
                request.setValue("XMLHttpRequest", forHTTPHeaderField: "X-Requested-With")
                let ref = urlString.contains("DO_WEB_LOGIN") ? "\(origin)/login.html" : "\(origin)/main.html"
                request.setValue(ref, forHTTPHeaderField: "Referer")
            }
        }

        let upper = request.httpMethod ?? "GET"
        if upper != "GET" && upper != "HEAD" {
            let ct = contentType.isEmpty ? "application/json;charset=UTF-8" : contentType
            request.setValue(ct, forHTTPHeaderField: "Content-Type")
            request.httpBody = body.data(using: .utf8)
        }

        let sema = DispatchSemaphore(value: 0)
        var outJson = encodeJson(["status": 0, "error": "Request did not complete"])
        let task = session.dataTask(with: request) { [weak self] data, response, error in
            defer { sema.signal() }
            if let error = error {
                outJson = self?.encodeJson(["status": 0, "error": error.localizedDescription]) ?? outJson
                return
            }
            guard let http = response as? HTTPURLResponse else {
                outJson = self?.encodeJson(["status": 0, "error": "Non-HTTP response"]) ?? outJson
                return
            }
            self?.saveCookies(from: http, for: url)
            let text = data.flatMap { String(data: $0, encoding: .utf8) } ?? ""
            outJson = self?.encodeJson(["status": http.statusCode, "body": text]) ?? outJson
        }
        task.resume()
        if sema.wait(timeout: .now() + timeoutSec + 1.0) == .timedOut {
            task.cancel()
            return encodeJson(["status": 0, "error": "Request timeout"])
        }
        return outJson
    }

    private func encodeJson(_ dict: [String: Any]) -> String {
        guard let data = try? JSONSerialization.data(withJSONObject: dict, options: []),
              let str = String(data: data, encoding: .utf8) else {
            return "{\"status\":0,\"error\":\"JSON encode error\"}"
        }
        return str
    }
}

func ltHttpTrampoline(
    ctx: UnsafeMutableRawPointer?,
    method: UnsafePointer<CChar>?,
    url: UnsafePointer<CChar>?,
    contentType: UnsafePointer<CChar>?,
    body: UnsafePointer<CChar>?,
    timeoutMs: UInt64
) -> UnsafeMutablePointer<CChar>? {
    guard let ctx = ctx else { return strdup("{\"status\":0,\"error\":\"Missing transport\"}") }
    let transport = Unmanaged<URLSessionTransport>.fromOpaque(ctx).takeUnretainedValue()
    let m = method.map { String(cString: $0) } ?? "GET"
    let u = url.map { String(cString: $0) } ?? ""
    let ct = contentType.map { String(cString: $0) } ?? ""
    let b = body.map { String(cString: $0) } ?? ""
    let res = transport.execute(method: m, urlString: u, contentType: ct, body: b, timeoutMs: timeoutMs)
    return strdup(res)
}

func ltFreeTrampoline(ptr: UnsafeMutablePointer<CChar>?) {
    if let ptr = ptr {
        free(ptr)
    }
}

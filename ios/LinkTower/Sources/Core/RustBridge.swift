import Foundation

enum RustBridge {
    static func version() -> String {
        guard let ptr = lt_version() else { return "2.0.0" }
        defer { lt_string_free(ptr) }
        return String(cString: ptr)
    }

    static func connect(
        transport: URLSessionTransport,
        host: String,
        user: String,
        pass: String,
        preferred: String
    ) -> ConnectResult {
        let ctx = Unmanaged.passUnretained(transport).toOpaque()
        let raw: String = host.withCString { hPtr in
            user.withCString { uPtr in
                pass.withCString { pPtr in
                    preferred.withCString { prPtr in
                        guard let resPtr = lt_connect(ctx, ltHttpTrampoline, ltFreeTrampoline, hPtr, uPtr, pPtr, prPtr) else {
                            return ""
                        }
                        defer { lt_string_free(resPtr) }
                        return String(cString: resPtr)
                    }
                }
            }
        }
        guard let data = raw.data(using: .utf8),
              let decoded = try? JSONDecoder().decode(ConnectResult.self, from: data) else {
            return ConnectResult(ok: false, handle: 0, family: "", label: "", errorCode: "DECODE", message: "解析内核响应失败", snapshot: nil)
        }
        return decoded
    }

    static func sample(handle: UInt64, transport: URLSessionTransport, forceFull: Bool) -> ApiEnvelope<DeviceSnapshot>? {
        let ctx = Unmanaged.passUnretained(transport).toOpaque()
        guard let resPtr = lt_sample(handle, ctx, ltHttpTrampoline, ltFreeTrampoline, forceFull) else { return nil }
        defer { lt_string_free(resPtr) }
        guard let data = String(cString: resPtr).data(using: .utf8) else { return nil }
        return try? JSONDecoder().decode(ApiEnvelope<DeviceSnapshot>.self, from: data)
    }

    static func speed(handle: UInt64, transport: URLSessionTransport) -> ApiEnvelope<SpeedSnapshot>? {
        let ctx = Unmanaged.passUnretained(transport).toOpaque()
        guard let resPtr = lt_speed(handle, ctx, ltHttpTrampoline, ltFreeTrampoline) else { return nil }
        defer { lt_string_free(resPtr) }
        guard let data = String(cString: resPtr).data(using: .utf8) else { return nil }
        return try? JSONDecoder().decode(ApiEnvelope<SpeedSnapshot>.self, from: data)
    }

    static func executeRaw(handle: UInt64, transport: URLSessionTransport, action: String, payloadJson: String) -> Data? {
        let ctx = Unmanaged.passUnretained(transport).toOpaque()
        let raw: String = action.withCString { aPtr in
            payloadJson.withCString { pPtr in
                guard let resPtr = lt_execute(handle, ctx, ltHttpTrampoline, ltFreeTrampoline, aPtr, pPtr) else { return "" }
                defer { lt_string_free(resPtr) }
                return String(cString: resPtr)
            }
        }
        return raw.data(using: .utf8)
    }

    static func disconnect(handle: UInt64) {
        if handle != 0 {
            lt_disconnect(handle)
        }
    }
}

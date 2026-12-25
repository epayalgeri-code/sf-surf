import Foundation

// MARK: - Assistant (bring your own key, user's choice — no imposed provider)

enum AssistantProvider: String, CaseIterable, Codable {
    case anthropic, gemini, openai, custom
    var displayName: String {
        switch self {
        case .anthropic: return "Muse (Anthropic)"
        case .gemini: return "Gemini (Google)"
        case .openai: return "ChatGPT (OpenAI)"
        case .custom: return "OpenAI-compatible (custom)"
        }
    }
    var defaultModel: String {
        switch self {
        case .anthropic: return "claude-sonnet-5-5"
        case .gemini: return "gemini-3.5-flash-lite"
        case .openai, .custom: return "gpt-5.4-mini"
        }
    }
}

enum Assistant {
    static func keychainKey(_ p: AssistantProvider) -> String { "assistant.key.\(p.rawValue)" }

    /// One chat turn. The key goes only to the provider the user chose,
    /// in a header (never in the URL), exactly like the Windows build.
    static func ask(provider: AssistantProvider, model: String, customBase: String,
                    prompt: String) async throws -> String {
        guard let key = Keychain.get(keychainKey(provider)), !key.isEmpty else {
            throw NSError(domain: "SFSurf", code: 1,
                          userInfo: [NSLocalizedDescriptionKey: "No API key saved"])
        }
        var request: URLRequest
        switch provider {
        case .anthropic:
            request = URLRequest(url: URL(string: "https://api.anthropic.com/v1/messages")!)
            request.setValue(key, forHTTPHeaderField: "x-api-key")
            request.setValue("2023-06-01", forHTTPHeaderField: "anthropic-version")
            request.httpBody = try JSONSerialization.data(withJSONObject: [
                "model": model, "max_tokens": 1024,
                "messages": [["role": "user", "content": prompt]],
            ])
        case .gemini:
            let url = "https://generativelanguage.googleapis.com/v1beta/models/\(model):generateContent"
            request = URLRequest(url: URL(string: url)!)
            request.setValue(key, forHTTPHeaderField: "x-goog-api-key")
            request.httpBody = try JSONSerialization.data(withJSONObject: [
                "contents": [["parts": [["text": prompt]]]],
            ])
        case .openai, .custom:
            let base = provider == .openai ? "https://api.openai.com/v1"
                : customBase.trimmingCharacters(in: CharacterSet(charactersIn: "/"))
            guard base.hasPrefix("https://") || base.hasPrefix("http://localhost"),
                  let url = URL(string: base + "/chat/completions") else {
                throw NSError(domain: "SFSurf", code: 2,
                              userInfo: [NSLocalizedDescriptionKey: "Custom base must be HTTPS"])
            }
            request = URLRequest(url: url)
            request.setValue("Bearer \(key)", forHTTPHeaderField: "Authorization")
            request.httpBody = try JSONSerialization.data(withJSONObject: [
                "model": model,
                "messages": [["role": "user", "content": prompt]],
            ])
        }
        request.httpMethod = "POST"
        request.setValue("application/json", forHTTPHeaderField: "Content-Type")
        request.timeoutInterval = 40
        let (data, response) = try await URLSession.shared.data(for: request)
        let status = (response as? HTTPURLResponse)?.statusCode ?? 0
        guard status == 200 else {
            throw NSError(domain: "SFSurf", code: status,
                          userInfo: [NSLocalizedDescriptionKey: "HTTP \(status)"])
        }
        return extractText(provider: provider, data: data)
    }

    static func extractText(provider: AssistantProvider, data: Data) -> String {
        guard let obj = try? JSONSerialization.jsonObject(with: data) as? [String: Any]
        else { return "" }
        switch provider {
        case .anthropic:
            let content = obj["content"] as? [[String: Any]] ?? []
            return content.compactMap { $0["text"] as? String }.joined(separator: "\n")
        case .gemini:
            let candidates = obj["candidates"] as? [[String: Any]] ?? []
            let parts = ((candidates.first?["content"] as? [String: Any])?["parts"]
                as? [[String: Any]]) ?? []
            return parts.compactMap { $0["text"] as? String }.joined(separator: "\n")
        case .openai, .custom:
            let choices = obj["choices"] as? [[String: Any]] ?? []
            let message = choices.first?["message"] as? [String: Any]
            return message?["content"] as? String ?? ""
        }
    }
}

// MARK: - Translation (free MyMemory, explicit press only — like Windows)

enum Translator {
    static func translate(_ text: String, to lang: Lang) async throws -> String {
        let trimmed = String(text.prefix(450))
        var comps = URLComponents(string: "https://api.mymemory.translated.net/get")!
        comps.queryItems = [
            URLQueryItem(name: "q", value: trimmed),
            URLQueryItem(name: "langpair", value: "autodetect|\(lang.rawValue)"),
        ]
        let (data, _) = try await URLSession.shared.data(from: comps.url!)
        let obj = try JSONSerialization.jsonObject(with: data) as? [String: Any]
        let response = obj?["responseData"] as? [String: Any]
        return response?["translatedText"] as? String ?? ""
    }
}

// MARK: - Speed test (on press only; Fast.com has no public API)

struct SpeedResult { var pingMs: Double = 0; var downMbps: Double = 0; var upMbps: Double = 0 }

enum SpeedTest {
    /// Same honest design as Windows 0.1.41: measure against
    /// speed.cloudflare.com only when the user presses, disclose data use,
    /// and offer Fast.com as a clearly labelled external link (no fake API).
    static func run() async throws -> SpeedResult {
        var result = SpeedResult()
        let pingURL = URL(string: "https://speed.cloudflare.com/__down?bytes=0")!
        let t0 = Date()
        _ = try await URLSession.shared.data(from: pingURL)
        result.pingMs = Date().timeIntervalSince(t0) * 1000

        let downBytes = 25_000_000
        let downURL = URL(string: "https://speed.cloudflare.com/__down?bytes=\(downBytes)")!
        let t1 = Date()
        let (downData, _) = try await URLSession.shared.data(from: downURL)
        let downSecs = max(Date().timeIntervalSince(t1), 0.001)
        result.downMbps = Double(downData.count) * 8 / downSecs / 1_000_000

        let upBytes = 5_000_000
        var upRequest = URLRequest(url: URL(string: "https://speed.cloudflare.com/__up")!)
        upRequest.httpMethod = "POST"
        upRequest.httpBody = Data(count: upBytes)
        let t2 = Date()
        _ = try await URLSession.shared.data(for: upRequest)
        let upSecs = max(Date().timeIntervalSince(t2), 0.001)
        result.upMbps = Double(upBytes) * 8 / upSecs / 1_000_000
        return result
    }
}

// MARK: - Address bar input

enum AddressInput {
    /// URL if it looks like one, otherwise a search on the chosen engine.
    static func resolve(_ raw: String, engine: SearchEngine) -> URL? {
        let text = raw.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !text.isEmpty else { return nil }
        if let url = URL(string: text), let scheme = url.scheme?.lowercased(),
           ["http", "https"].contains(scheme), url.host != nil {
            return url
        }
        let looksLikeHost = !text.contains(" ") && text.contains(".")
            && text.rangeOfCharacter(from: CharacterSet(charactersIn: "<>\"'")) == nil
        if looksLikeHost, let url = URL(string: "https://" + text), url.host != nil {
            return url
        }
        return engine.searchURL(query: text)
    }
}

enum SearchEngine: String, CaseIterable, Codable {
    case duckduckgo, google, bing
    var displayName: String {
        switch self {
        case .duckduckgo: return "DuckDuckGo"
        case .google: return "Google"
        case .bing: return "Bing"
        }
    }
    func searchURL(query: String) -> URL? {
        let q = query.addingPercentEncoding(withAllowedCharacters: .urlQueryAllowed) ?? query
        switch self {
        case .duckduckgo: return URL(string: "https://duckduckgo.com/?q=\(q)")
        case .google: return URL(string: "https://www.google.com/search?q=\(q)")
        case .bing: return URL(string: "https://www.bing.com/search?q=\(q)")
        }
    }
}

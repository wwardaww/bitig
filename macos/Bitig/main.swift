import Cocoa
import InputMethodKit

/// Global IMK server and shared candidate popup window for Bitig.
final class BitigAppContext {
    static var server: IMKServer?
    static var candidatesWindow: IMKCandidates?
}

let connectionName = Bundle.main.infoDictionary?["InputMethodConnectionName"] as? String
    ?? "com.cagataysama.inputmethod.Bitig_Connection"
let bundleIdentifier = Bundle.main.bundleIdentifier
    ?? "com.cagataysama.inputmethod.Bitig"

let app = NSApplication.shared
BitigAppContext.server = IMKServer(name: connectionName, bundleIdentifier: bundleIdentifier)
if let server = BitigAppContext.server {
    BitigAppContext.candidatesWindow = IMKCandidates(
        server: server,
        panelType: kIMKSingleColumnScrollingCandidatePanel
    )
}

app.run()

import Cocoa
import InputMethodKit

/// Global IMK server, shared candidate popup window, and active script mode for Bitig.
final class BitigAppContext {
    static var server: IMKServer?
    static var candidatesWindow: IMKCandidates?
    static var activeMode: UInt8 = UInt8(BITIG_MODE_CHAGATAI.rawValue)
}

final class BitigAppDelegate: NSObject, NSApplicationDelegate {
    func applicationDidFinishLaunching(_ notification: Notification) {
        let connectionName = Bundle.main.infoDictionary?["InputMethodConnectionName"] as? String
            ?? "org.bitig.inputmethod.Bitig_Connection"
        let bundleIdentifier = Bundle.main.bundleIdentifier
            ?? "org.bitig.inputmethod.Bitig"

        guard let server = IMKServer(name: connectionName, bundleIdentifier: bundleIdentifier) else {
            NSLog("[Bitig] ERROR: Failed to create IMKServer for %@ (%@)", connectionName, bundleIdentifier)
            return
        }

        BitigAppContext.server = server
        BitigAppContext.candidatesWindow = IMKCandidates(
            server: server,
            panelType: kIMKSingleColumnScrollingCandidatePanel
        )
        NSLog(
            "[Bitig] IMKServer ready: connection=%@ bundle=%@ controller=%@",
            connectionName,
            bundleIdentifier,
            String(describing: NSClassFromString("BitigController"))
        )
    }
}

let app = NSApplication.shared
let delegate = BitigAppDelegate()
app.delegate = delegate
app.run()

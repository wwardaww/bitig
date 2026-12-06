import Cocoa
import InputMethodKit

private struct BitigCandidateDTO: Decodable {
    let text: String
    let label: String
    let note: String

    var displayString: String {
        if !label.isEmpty && !note.isEmpty {
            return "\(text)   \(label) · \(note)"
        } else if !label.isEmpty {
            return "\(text)   (\(label))"
        } else if !note.isEmpty {
            return "\(text)   · \(note)"
        }
        return text
    }
}

private struct BitigPreeditStateDTO: Decodable {
    let preedit: String
    let mode: String
    let mode_id: UInt8
    let selected_index: Int
    let candidates: [BitigCandidateDTO]
}

@objc(BitigController)
final class BitigController: IMKInputController {
    private var engine: OpaquePointer?
    private var lastCandidates: [BitigCandidateDTO] = []

    override init!(server: IMKServer!, delegate: Any!, client inputClient: Any!) {
        super.init(server: server, delegate: delegate, client: inputClient)
        self.engine = bitig_engine_new()
        if let eng = self.engine {
            bitig_set_mode(eng, BitigAppContext.activeMode)
        }
    }

    deinit {
        if let eng = self.engine {
            bitig_engine_free(eng)
            self.engine = nil
        }
    }

    override func activateServer(_ sender: Any!) {
        super.activateServer(sender)
        if let eng = engine, bitig_get_mode(eng) != BitigAppContext.activeMode {
            bitig_set_mode(eng, BitigAppContext.activeMode)
        }
    }

    override func deactivateServer(_ sender: Any!) {
        if let eng = engine {
            bitig_clear(eng)
        }
        lastCandidates = []
        BitigAppContext.candidatesWindow?.hide()
        super.deactivateServer(sender)
    }

    private func switchMode(_ newMode: UInt8, client: Any!) {
        BitigAppContext.activeMode = newMode
        guard let eng = engine else { return }
        if newMode == UInt8(BITIG_MODE_LATIN.rawValue),
           let state = currentState(), !state.preedit.isEmpty {
            let committed = consumeRustString(bitig_commit_raw(eng))
            commitText(committed, client: client)
        }
        bitig_set_mode(eng, newMode)
        syncUI(client: client)
    }

    private func consumeRustString(_ ptr: UnsafeMutablePointer<CChar>?) -> String {
        guard let ptr = ptr else { return "" }
        defer { bitig_string_free(ptr) }
        return String(cString: ptr)
    }

    private func currentState() -> BitigPreeditStateDTO? {
        guard let eng = engine else { return nil }
        let json = consumeRustString(bitig_get_preedit_json(eng))
        guard let data = json.data(using: .utf8) else { return nil }
        return try? JSONDecoder().decode(BitigPreeditStateDTO.self, from: data)
    }

    private func syncUI(client: Any!) {
        guard let textInput = client as? IMKTextInput,
              let state = currentState() else {
            return
        }

        lastCandidates = state.candidates

        if state.preedit.isEmpty {
            textInput.setMarkedText(
                "",
                selectionRange: NSRange(location: 0, length: 0),
                replacementRange: NSRange(location: NSNotFound, length: 0)
            )
            BitigAppContext.candidatesWindow?.hide()
            return
        }

        let marked = NSAttributedString(
            string: state.preedit,
            attributes: [.underlineStyle: NSUnderlineStyle.single.rawValue]
        )
        let len = (state.preedit as NSString).length
        textInput.setMarkedText(
            marked,
            selectionRange: NSRange(location: len, length: 0),
            replacementRange: NSRange(location: NSNotFound, length: 0)
        )

        if !state.candidates.isEmpty, let window = BitigAppContext.candidatesWindow {
            window.update()
            window.show(kIMKLocateCandidatesBelowHint)
            let idx = min(max(state.selected_index, 0), state.candidates.count - 1)
            let candId = window.candidateIdentifier(atLineNumber: idx)
            if candId != NSNotFound {
                window.selectCandidate(withIdentifier: candId)
            }
        } else {
            BitigAppContext.candidatesWindow?.hide()
        }
    }

    private func commitText(_ text: String, client: Any!) {
        guard let textInput = client as? IMKTextInput else { return }
        if !text.isEmpty {
            textInput.insertText(
                text,
                replacementRange: NSRange(location: NSNotFound, length: 0)
            )
        } else {
            textInput.setMarkedText(
                "",
                selectionRange: NSRange(location: 0, length: 0),
                replacementRange: NSRange(location: NSNotFound, length: 0)
            )
        }
        lastCandidates = []
        BitigAppContext.candidatesWindow?.hide()
    }

    override func handle(_ event: NSEvent!, client sender: Any!) -> Bool {
        guard let event = event, event.type == .keyDown, let eng = engine else {
            return false
        }

        // Keep engine mode synchronized with the global active mode across windows/apps
        if bitig_get_mode(eng) != BitigAppContext.activeMode {
            bitig_set_mode(eng, BitigAppContext.activeMode)
        }

        // Mask only core modifiers so `.function` on F1-F12 and `.capsLock` never break hotkeys
        let mods = event.modifierFlags.intersection([.shift, .control, .option, .command])
        let keyCode = event.keyCode

        // Quick mode hotkeys: Shift+F6(97), F7(98), F8(100), F9(101)
        if mods == .shift {
            switch keyCode {
            case 97:
                switchMode(UInt8(BITIG_MODE_LATIN.rawValue), client: sender)
                return true
            case 98:
                switchMode(UInt8(BITIG_MODE_CHAGATAI.rawValue), client: sender)
                return true
            case 100:
                switchMode(UInt8(BITIG_MODE_OTTOMAN.rawValue), client: sender)
                return true
            case 101:
                switchMode(UInt8(BITIG_MODE_GOKTURK.rawValue), client: sender)
                return true
            default:
                break
            }
        }

        // Ctrl+Shift+M cycles input modes
        if mods == [.control, .shift], event.charactersIgnoringModifiers?.lowercased() == "m" {
            let nextMode = (bitig_get_mode(eng) + 1) % 4
            switchMode(nextMode, client: sender)
            return true
        }

        // Never intercept Command / Control / Option shortcuts
        if !mods.intersection([.command, .control, .option]).isEmpty {
            return false
        }

        // Direct pass-through in Latin mode
        if bitig_get_mode(eng) == UInt8(BITIG_MODE_LATIN.rawValue) {
            return false
        }

        let mode = bitig_get_mode(eng)
        let hasPreedit = !(currentState()?.preedit.isEmpty ?? true)

        if hasPreedit {
            switch keyCode {
            case 53: // Escape
                bitig_clear(eng)
                syncUI(client: sender)
                return true
            case 51: // Backspace
                _ = bitig_backspace(eng)
                syncUI(client: sender)
                return true
            case 125: // Down
                _ = bitig_move_selection(eng, 1)
                syncUI(client: sender)
                return true
            case 126: // Up
                _ = bitig_move_selection(eng, -1)
                syncUI(client: sender)
                return true
            case 121: // Page Down
                _ = bitig_move_selection(eng, 3)
                syncUI(client: sender)
                return true
            case 116: // Page Up
                _ = bitig_move_selection(eng, -3)
                syncUI(client: sender)
                return true
            case 48 where mods == .shift: // Shift+Tab -> previous candidate
                _ = bitig_move_selection(eng, -1)
                syncUI(client: sender)
                return true
            case 48, 36, 76: // Tab / Return / Enter — pure commit without trailing space or ⁚
                let text = consumeRustString(bitig_commit_raw(eng))
                commitText(text, client: sender)
                return true
            default:
                break
            }

            if let chars = event.characters, chars.count == 1,
               let digit = Int(chars), (1...9).contains(digit),
               digit - 1 < lastCandidates.count {
                let text = consumeRustString(bitig_select_index(eng, digit - 1))
                commitText(text, client: sender)
                return true
            }
        }

        // Space key: Göktürkçe -> Orkhon separator ⁚ (\u{205A}) even on empty preedit;
        // Chagatai/Ottoman -> candidate + " " when composing, pass-through when empty.
        if keyCode == 49 {
            if mode == UInt8(BITIG_MODE_GOKTURK.rawValue) {
                if hasPreedit {
                    let text = consumeRustString(bitig_commit_raw(eng))
                    commitText(text + "\u{205A}", client: sender)
                } else {
                    commitText("\u{205A}", client: sender)
                }
                return true
            } else if hasPreedit {
                let text = consumeRustString(bitig_commit_raw(eng))
                commitText(text + " ", client: sender)
                return true
            }
            return false
        }

        guard let chars = event.characters, !chars.isEmpty else {
            return false
        }

        if chars.unicodeScalars.allSatisfy({ CharacterSet.letters.contains($0) }) {
            let pushed = chars.withCString { cstr in
                bitig_push_utf8(eng, cstr)
            }
            if pushed {
                syncUI(client: sender)
                return true
            }
        }

        if hasPreedit && chars.count == 1 && ".,!?;:()[]{}\"'/-".contains(chars) {
            let text = consumeRustString(bitig_commit_raw(eng))
            commitText(text + chars, client: sender)
            return true
        }

        return false
    }

    override func candidates(_ sender: Any!) -> [Any]! {
        return lastCandidates.map { $0.displayString }
    }

    override func candidateSelected(_ candidateString: NSAttributedString!) {
        guard let eng = engine, let selected = candidateString?.string else { return }
        if let idx = lastCandidates.firstIndex(where: { $0.displayString == selected }) {
            let committed = consumeRustString(bitig_select_index(eng, idx))
            commitText(committed, client: self.client())
        }
    }

    override func commitComposition(_ sender: Any!) {
        guard let eng = engine else { return }
        let committed = consumeRustString(bitig_commit_raw(eng))
        if !committed.isEmpty {
            commitText(committed, client: sender)
        }
    }

    override func menu() -> NSMenu! {
        let menu = NSMenu(title: "Bitig")
        let current = BitigAppContext.activeMode

        let items: [(String, UInt8, Selector)] = [
            ("Latin (Aa)", UInt8(BITIG_MODE_LATIN.rawValue), #selector(selectLatinMode)),
            ("Çağatayca (چ)", UInt8(BITIG_MODE_CHAGATAI.rawValue), #selector(selectChagataiMode)),
            ("Osmanlıca (ع)", UInt8(BITIG_MODE_OTTOMAN.rawValue), #selector(selectOttomanMode)),
            ("Göktürkçe (𐱅)", UInt8(BITIG_MODE_GOKTURK.rawValue), #selector(selectGokturkMode)),
        ]

        for (title, modeId, action) in items {
            let item = NSMenuItem(title: title, action: action, keyEquivalent: "")
            item.target = self
            item.state = (current == modeId) ? .on : .off
            menu.addItem(item)
        }
        return menu
    }

    @objc private func selectLatinMode() {
        switchMode(UInt8(BITIG_MODE_LATIN.rawValue), client: self.client())
    }

    @objc private func selectChagataiMode() {
        switchMode(UInt8(BITIG_MODE_CHAGATAI.rawValue), client: self.client())
    }

    @objc private func selectOttomanMode() {
        switchMode(UInt8(BITIG_MODE_OTTOMAN.rawValue), client: self.client())
    }

    @objc private func selectGokturkMode() {
        switchMode(UInt8(BITIG_MODE_GOKTURK.rawValue), client: self.client())
    }
}

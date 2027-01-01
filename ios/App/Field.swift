import SwiftUI
import AVFoundation
import UniformTypeIdentifiers

@main struct Field: App {
    var body: some Scene { WindowGroup { Intake() } }
}

struct EncryptedDocument: FileDocument {
    static var readableContentTypes: [UTType] { [.data] }
    let bytes: Data
    init(_ bytes: Data) { self.bytes = bytes }
    init(configuration: ReadConfiguration) throws {
        guard let data = configuration.file.regularFileContents else { throw CocoaError(.fileReadCorruptFile) }
        bytes = data
    }
    func fileWrapper(configuration: WriteConfiguration) throws -> FileWrapper {
        FileWrapper(regularFileWithContents: bytes)
    }
}

struct Phrasebook: View {
    private let languages = ["English", "اردو", "العربية", "Español", "Italiano", "Português", "Français", "Deutsch"]
    @State private var selected = 1
    private var rows: [[String]] {
        guard let url = Bundle.main.url(forResource: "phrases", withExtension: "tsv"),
              let source = try? String(contentsOf: url, encoding: .utf8) else { return [] }
        return source.split(separator: "\n").map { $0.components(separatedBy: "\t") }
    }
    var body: some View {
        List {
            Picker("Show alongside English", selection: $selected) {
                ForEach(1..<languages.count, id: \.self) { i in Text(languages[i]).tag(i) }
            }
            ForEach(rows, id: \.self) { row in
                if row.count > selected {
                    VStack(alignment: .leading, spacing: 10) {
                        Text(row[0]).foregroundStyle(.secondary)
                        Text(row[selected]).font(.title2).foregroundStyle(.teal)
                            .frame(maxWidth: .infinity, alignment: selected <= 2 ? .trailing : .leading)
                    }
                }
            }
        }.navigationTitle("Offline phrases")
    }
}

struct Intake: View {
    @State private var pass = ""
    @State private var turns = ""
    @State private var concern = ""
    @State private var location = ""
    @State private var action = ""
    @State private var secret = ""
    @State private var endpoint = ""
    @State private var token = ""
    @State private var status = ""
    @State private var history: [String] = []
    @State private var search = ""
    private var filtered: [String] {
        history.filter { search.isEmpty || $0.localizedCaseInsensitiveContains(search) }
    }
    @State private var language = ""
    @State private var reviewed = false
    @State private var consent = false
    @State private var busy = false
    @State private var group = false
    @State private var recorder: AVAudioRecorder?
    @State private var picking = false
    @State private var saving = false
    @State private var sharing = false
    @State private var operation = ""
    @State private var document: EncryptedDocument?
    @State private var generation = UUID()
    @Environment(\.scenePhase) private var phase
    private let root = FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask)[0]
    private var audio: URL { root.appendingPathComponent("capture.wav") }

    var body: some View {
        NavigationStack {
            Form {
                Section {
                    Image(decorative: "field").resizable().scaledToFit().clipShape(RoundedRectangle(cornerRadius: 12))
                    Label("Offline notebook", systemImage: "lock.shield")
                        .foregroundStyle(.teal).font(.headline)
                    Text("Verify every transcript with the speaker. No diagnosis or emergency dispatch.")
                        .font(.footnote).foregroundStyle(.secondary)
                    SecureField("Notebook passphrase (12+ characters)", text: $pass)
                    Button("Open notebook") { call("list") }
                    NavigationLink("Offline phrasebook") { Phrasebook() }
                }.disabled(recorder != nil)
                voice
                Section("Encounter") {
                    TextField("Reported symptoms or needs", text: $concern)
                    TextField("Safe meeting point", text: $location)
                    TextField("Next action", text: $action)
                    Toggle("Verified and consented to storage", isOn: $reviewed)
                    Button("Save locally") { call("save") }.disabled(!reviewed || concern.isEmpty)
                }.disabled(recorder != nil)
                if !history.isEmpty {
                    Section("Saved on this device") {
                        TextField("Search saved notes", text: $search)
                        ForEach(Array(filtered.enumerated()), id: \.offset) { entry in
                            Text(entry.element).privacySensitive()
                        }
                        if filtered.isEmpty { Text("No matching records") }
                    }
                }
                handoff.disabled(recorder != nil)
                Button("Clear workspace view", role: .destructive) { lock() }
            }
            .disabled(busy)
            .scrollDismissesKeyboard(.interactively)
            .autocorrectionDisabled()
            .toolbar {
                ToolbarItemGroup(placement: .keyboard) {
                    Spacer()
                    Button("Done") {
                        UIApplication.shared.sendAction(#selector(UIResponder.resignFirstResponder),
                                                        to: nil, from: nil, for: nil)
                    }
                }
            }
            .navigationTitle("DISARGENCY")
            .tint(.teal)
            .safeAreaInset(edge: .bottom) {
                if !status.isEmpty {
                    HStack { if busy { ProgressView() }; Text(status).font(.callout) }
                        .padding().frame(maxWidth: .infinity).background(.regularMaterial)
                }
            }
            .onChange(of: pass) { _ in history = []; search = "" }
            .onChange(of: [turns, concern, location, action]) { _ in reviewed = false }
            .onAppear {
                do {
                    try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true,
                        attributes: [.protectionKey: FileProtectionType.complete])
                    var storage = root
                    var attributes = URLResourceValues()
                    attributes.isExcludedFromBackup = true
                    try storage.setResourceValues(attributes)
                    try FileManager.default.setAttributes([.protectionKey: FileProtectionType.complete],
                                                          ofItemAtPath: root.path)
                    for name in ["field.sqlite", "field.sqlite-wal", "field.sqlite-shm"] {
                        let path = root.appendingPathComponent(name).path
                        if FileManager.default.fileExists(atPath: path) {
                            try FileManager.default.setAttributes([.protectionKey: FileProtectionType.complete],
                                                                  ofItemAtPath: path)
                        }
                    }
                    if !busy && recorder == nil { discardFiles() }
                } catch { status = error.localizedDescription }
            }
            .onReceive(NotificationCenter.default.publisher(for: AVAudioSession.interruptionNotification)) { notice in
                guard let raw = notice.userInfo?[AVAudioSessionInterruptionTypeKey] as? UInt,
                      raw == AVAudioSession.InterruptionType.began.rawValue, recorder != nil else { return }
                recorder?.stop()
                recorder = nil
                try? FileManager.default.removeItem(at: audio)
                try? AVAudioSession.sharedInstance().setActive(false)
                consent = false
                status = "Recording interrupted and discarded. Ask permission before recording again."
            }
            .onChange(of: phase) { value in if value == .background { lock() } }
            .overlay { if phase != .active { Color(uiColor: .systemBackground).ignoresSafeArea() } }
            .fileImporter(isPresented: $picking, allowedContentTypes: [.item]) { result in
                do { let url = try result.get(); call(operation, source: url) }
                catch { status = error.localizedDescription }
            }
            .fileExporter(isPresented: $saving, document: document, contentType: .data,
                          defaultFilename: "handoff.bundle") { result in
                document = nil
                do { _ = try result.get(); status = "Encrypted handoff exported" }
                catch { status = error.localizedDescription }
            }
            .confirmationDialog("Share all records?", isPresented: $sharing, titleVisibility: .visible) {
                Button(operation == "sync" ? "Exchange with server" : "Export all") { call(operation) }
                Button("Cancel", role: .cancel) {}
            } message: {
                Text("Confirm permission for every saved note. " + (operation == "sync" ? endpoint : "Send the transfer password separately."))
            }
        }
    }

    @ViewBuilder
    private var voice: some View {
        Section("Voice capture") {
            Picker("Language", selection: $language) {
                Text("Automatic").tag("")
                Text("اردو • Urdu").tag("ur")
                Text("English").tag("en")
                Text("العربية • Arabic").tag("ar")
                Text("Español").tag("es")
                Text("Italiano").tag("it")
                Text("Português").tag("pt")
                Text("Français").tag("fr")
                Text("Deutsch").tag("de")
            }.disabled(recorder != nil)
            Text("One language per clip. Choose Urdu for Urdu script.").font(.footnote)
            Toggle("Permission to record or process audio", isOn: $consent).disabled(recorder != nil)
            Toggle("Estimate voice groups with permission", isOn: $group).disabled(recorder != nil)
            Button(recorder == nil ? "Record up to 30 seconds" : "Stop and transcribe") {
                if recorder == nil { record() } else { stop() }
            }.disabled(!consent)
            Button("Import 16 kHz mono WAV") { pick("wav") }.disabled(!consent || recorder != nil)
        }
        Section("Review the transcript and label speakers") {
            TextEditor(text: $turns).frame(minHeight: 110)
                .accessibilityLabel("Editable transcript").privacySensitive()
            Button("Translate English to Spanish") { call("translate") }.disabled(turns.isEmpty || recorder != nil)
            Button("Install English to Spanish .argosmodel") { pick("install") }.disabled(recorder != nil)
        }
    }

    private var handoff: some View {
        Section("Encrypted handoff") {
            SecureField("Separate transfer password (12+)", text: $secret)
            Button("Export all notes") { operation = "export"; sharing = true }
            Button("Import encrypted bundle") { pick("import") }
            TextField("HTTPS object URL", text: $endpoint)
                .keyboardType(.URL).textInputAutocapitalization(.never).autocorrectionDisabled()
            SecureField("Device token", text: $token)
            Button("Sync encrypted snapshots") { operation = "sync"; sharing = true }
        }
    }

    func pick(_ op: String) { operation = op; picking = true }
    func clear() {
        turns = ""; concern = ""; location = ""; action = ""; reviewed = false; consent = false; group = false
    }
    func lock() {
        generation = UUID()
        picking = false; sharing = false; saving = false; operation = ""
        recorder?.stop(); recorder = nil
        try? AVAudioSession.sharedInstance().setActive(false)
        if !busy { discardFiles() }
        pass = ""; secret = ""; token = ""; history = []; search = ""; endpoint = ""; document = nil
        status = ""; clear()
    }
    private func discardFiles() {
        for name in ["capture.wav", "handoff.bundle", "language.tmp"] {
            try? FileManager.default.removeItem(at: root.appendingPathComponent(name))
        }
    }
    func record() {
        let session = AVAudioSession.sharedInstance()
        session.requestRecordPermission { allowed in
            DispatchQueue.main.async {
                guard allowed, consent, recorder == nil, phase == .active else {
                    status = "Check microphone permission and try again"; return
                }
                do {
                    try session.setCategory(.record)
                    try session.setActive(true)
                    let r = try AVAudioRecorder(url: audio, settings: [
                        AVFormatIDKey: kAudioFormatLinearPCM, AVSampleRateKey: 16000,
                        AVNumberOfChannelsKey: 1, AVLinearPCMBitDepthKey: 16,
                        AVLinearPCMIsFloatKey: false, AVLinearPCMIsBigEndianKey: false])
                    guard r.record(forDuration: 30) else { throw CocoaError(.fileWriteUnknown) }
                    recorder = r
                    DispatchQueue.main.asyncAfter(deadline: .now() + 30) {
                        if recorder === r { stop() }
                    }
                } catch {
                    try? session.setActive(false)
                    try? FileManager.default.removeItem(at: audio)
                    status = "Recording unavailable. Check permission and storage."
                }
            }
        }
    }
    func stop() {
        recorder?.stop(); recorder = nil
        try? AVAudioSession.sharedInstance().setActive(false)
        call("wav")
    }

    func call(_ op: String, source: URL? = nil) {
        guard !busy, recorder == nil, op != "wav" || consent else { return }
        var request: [String: Any] = ["op": op, "root": root.path]
        if ["save","list","export","import","sync"].contains(op) { request["pass"] = pass }
        if ["export","import","sync"].contains(op) { request["secret"] = secret }
        if op == "save" {
            request["note"] = ["concern": concern, "location": location, "action": action,
                               "turns": turns, "reviewed": reviewed] as [String: Any]
        }
        if op == "sync" { request["url"] = endpoint; request["token"] = token; request["confirmed"] = true }
        if op == "translate" { request["text"] = turns }
        if op == "wav" {
            request["models"] = Bundle.main.resourcePath ?? ""
            request["language"] = language; request["group"] = group
        }
        guard let bytes = try? JSONSerialization.data(withJSONObject: request) else { return }
        busy = true; history = []; status = op == "sync" ? "Exchanging encrypted notes…" : "Working locally…"
        let snapshot = generation, folder = root
        DispatchQueue.global(qos: .userInitiated).async {
            let handoff = folder.appendingPathComponent("handoff.bundle")
            let temp = folder.appendingPathComponent(op == "install" ? "language.tmp" : op == "wav" ? "capture.wav" : "handoff.bundle")
            defer { try? FileManager.default.removeItem(at: temp) }
            do {
                if let file = source {
                    let granted = file.startAccessingSecurityScopedResource()
                    defer { if granted { file.stopAccessingSecurityScopedResource() } }
                    let limit = op == "install" ? 100000000 : op == "wav" ? 4194304 : 16777216
                    guard let length = try file.resourceValues(forKeys: [.fileSizeKey]).fileSize, length <= limit
                    else { throw CocoaError(.fileReadTooLarge) }
                    try FileManager.default.copyItem(at: file, to: temp)
                }
                let ptr = String(decoding: bytes, as: UTF8.self).withCString { field_call($0)! }
                let data = Data(String(cString: ptr).utf8)
                field_free(ptr)
                guard let reply = try JSONSerialization.jsonObject(with: data) as? [String: Any]
                    else { throw CocoaError(.fileReadCorruptFile) }
                let exported = op == "export" && reply["error"] == nil ? try Data(contentsOf: handoff) : nil
                DispatchQueue.main.async {
                    busy = false
                    guard generation == snapshot, phase != .background else { return }
                    if let error = reply["error"] as? String { status = error; return }
                    if let bytes = exported { document = EncryptedDocument(bytes); saving = true; status = "Choose a destination" }
                    if ["export","import","sync"].contains(op) { secret = ""; token = "" }
                    if op == "save" { clear(); status = "Saved locally" }
                    if op == "install" { status = "Translation pack installed" }
                    if op == "sync" || op == "import" {
                        status = (op == "sync" ? "Server accepted snapshot. " : "") + "\(reply["data"] as? Int ?? 0) new notes"
                    }
                    if op == "wav" || op == "translate" {
                        turns += op == "translate" ? "\n[ES • verify] " : "\n"
                        turns += reply["data"] as? String ?? ""
                        reviewed = false; consent = false; group = false; status = "Verify the draft"
                    }
                    if let rows = reply["data"] as? [[String: Any]] {
                        status = "\(rows.count) saved locally"
                        history = rows.compactMap { row -> String? in
                            guard let n = row["note"] as? [String: Any] else { return nil }
                            let ref = String((row["id"] as? String ?? "").prefix(10))
                            return ref + "\n" + ["concern","location","action","turns"].compactMap { n[$0] as? String }.joined(separator: "\n")
                        }
                    }
                }
            } catch {
                DispatchQueue.main.async { busy = false; if generation == snapshot { status = error.localizedDescription } }
            }
        }
    }
}

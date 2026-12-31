import SwiftUI
import AVFoundation

@main struct Field: App {
    var body: some Scene { WindowGroup { Intake() } }
}

struct Intake: View {
    @State private var pass = "", turns = "", concern = "", location = "", action = ""
    @State private var status = "", history = ""
    @State private var reviewed = false, consent = false, busy = false
    @State private var recorder: AVAudioRecorder?
    @Environment(\.scenePhase) private var phase
    private let root = FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask)[0]
    private var audio: URL { root.appendingPathComponent("capture.wav") }

    var body: some View {
        NavigationStack {
            Form {
                Section("Offline • Synthetic data only") {
                    SecureField("Notebook passphrase (12+ characters)", text: $pass)
                    Button("Open notebook") { call("list") }.disabled(recorder != nil)
                }
                Section("Voice note") {
                    Toggle("Permission to record", isOn: $consent)
                    Button(recorder == nil ? "Record up to 30 seconds" : "Stop and transcribe") {
                        if recorder == nil { record() } else { stop() }
                    }.disabled(!consent && recorder == nil)
                    Text("Correct the transcript and label speakers")
                    TextEditor(text: $turns).frame(minHeight: 80)
                }
                Section("Encounter") {
                    TextField("Reported symptoms or needs", text: $concern)
                    TextField("Safe meeting point", text: $location)
                    TextField("Next action", text: $action)
                    Toggle("Verified and consented to storage", isOn: $reviewed)
                    Button("Save locally") { call("save") }.disabled(!reviewed || recorder != nil)
                }
                Text(status)
                if !history.isEmpty { Text(history) }
                Button("Clear workspace view") {
                    pass = ""; history = ""; clear(); status = ""
                }.disabled(recorder != nil)
            }
            .disabled(busy)
            .navigationTitle("DISARGENCY")
            .tint(.teal)
            .onAppear { try? FileManager.default.createDirectory(at: root, withIntermediateDirectories: true) }
            .onChange(of: phase) { value in
                if value == .background, recorder != nil {
                    recorder?.stop(); recorder = nil
                    try? FileManager.default.removeItem(at: audio)
                }
            }
        }
    }
    func clear() {
        turns = ""; concern = ""; location = ""; action = ""; reviewed = false; consent = false
    }
    func record() {
        let session = AVAudioSession.sharedInstance()
        session.requestRecordPermission { allowed in
            DispatchQueue.main.async {
                guard allowed else { status = "Microphone permission required"; return }
                do {
                    try session.setCategory(.record)
                    try session.setActive(true)
                    let r = try AVAudioRecorder(url: audio, settings: [
                        AVFormatIDKey: kAudioFormatLinearPCM, AVSampleRateKey: 16000,
                        AVNumberOfChannelsKey: 1, AVLinearPCMBitDepthKey: 16,
                        AVLinearPCMIsFloatKey: false, AVLinearPCMIsBigEndianKey: false])
                    guard r.record(forDuration: 30) else { status = "Recording unavailable"; return }
                    recorder = r
                    DispatchQueue.main.asyncAfter(deadline: .now() + 30) {
                        if recorder === r { stop() }
                    }
                } catch { status = error.localizedDescription }
            }
        }
    }
    func stop() {
        recorder?.stop(); recorder = nil
        try? AVAudioSession.sharedInstance().setActive(false)
        call("wav")
    }
    func call(_ op: String) {
        let note: [String: Any] = ["concern": concern, "location": location, "action": action,
                                   "turns": turns, "reviewed": reviewed]
        let request: [String: Any] = ["op": op, "root": root.path, "pass": pass, "note": note,
                                      "models": Bundle.main.resourcePath ?? ""]
        guard let bytes = try? JSONSerialization.data(withJSONObject: request) else { return }
        busy = true; history = ""; status = "Working locally…"
        let file = audio
        DispatchQueue.global(qos: .userInitiated).async {
            let ptr = String(decoding: bytes, as: UTF8.self).withCString { field_call($0)! }
            let data = Data(String(cString: ptr).utf8)
            field_free(ptr)
            if op == "wav" { try? FileManager.default.removeItem(at: file) }
            DispatchQueue.main.async {
                busy = false
                guard let reply = try? JSONSerialization.jsonObject(with: data) as? [String: Any]
                    else { status = "Invalid response"; return }
                if let error = reply["error"] as? String { status = error; return }
                if op == "save" { clear(); status = "Saved locally" }
                if op == "wav" {
                    turns += reply["data"] as? String ?? ""
                    reviewed = false; consent = false; status = "Verify draft"
                }
                if let rows = reply["data"] as? [[String: Any]] {
                    status = "\(rows.count) saved locally"
                    history = rows.compactMap { row -> String? in
                        guard let n = row["note"] as? [String: Any] else { return nil }
                        return ["concern","location","action","turns"].compactMap { n[$0] as? String }.joined(separator: "\n")
                    }.joined(separator: "\n\n")
                }
            }
        }
    }
}

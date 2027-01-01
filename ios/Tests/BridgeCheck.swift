// Runs in the iOS simulator runtime, using the installed app's bundled models.
import Foundation

let root = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
defer { try? FileManager.default.removeItem(at: root) }
let models = CommandLine.arguments[1]
for file in ["tinylid.bin", "silero_vad.onnx","ar.tzf","hi-mr-ur.tzf","en-es-it-pt.tzf","fr-de.tzf"] {
    precondition(FileManager.default.fileExists(atPath: models + "/" + file))
}
func call(_ operation: String, _ fields: [String: Any] = [:]) throws -> Any {
    var query: [String: Any] = ["root": root.path, "pass": "synthetic simulator notebook", "op": operation,
                                "secret":"separate simulator transfer"]
    for (k,v) in fields { query[k] = v }
    let json = try JSONSerialization.data(withJSONObject: query)
    let result = String(decoding: json, as: UTF8.self).withCString { field_call($0)! }
    defer { field_free(result) }
    let reply = try JSONSerialization.jsonObject(with: Data(String(cString: result).utf8)) as! [String: Any]
    precondition(reply["error"] == nil, "Unexpected bridge error in \(operation)")
    return reply["data"]!
}
try FileManager.default.copyItem(at: URL(fileURLWithPath: CommandLine.arguments[2]),
                                 to: root.appendingPathComponent("capture.wav"))
let text = try call("wav", ["models": models, "language": ""]) as! String
precondition(text.contains("• en ") && text.lowercased().contains("water"))
let words = "پانی • water • ماء"
_ = try call("save", ["note": ["concern": words, "reviewed": true] as [String: Any]])
_ = try call("export")
let added = try call("import") as! Int
precondition(added == 0)
let entries = try call("list") as! [[String:Any]]
precondition(entries.count == 1 && (entries[0]["note"] as! [String:Any])["concern"] as? String == words)
print("iOS native transcription, multilingual storage and encrypted handoff passed")

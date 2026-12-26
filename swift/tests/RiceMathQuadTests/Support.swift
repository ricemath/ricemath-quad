import Foundation
import XCTest

/// The repository root, found from this file (swift/tests/RiceMathQuadTests/Support.swift).
let repoRoot: URL = URL(fileURLWithPath: #filePath)
    .deletingLastPathComponent().deletingLastPathComponent().deletingLastPathComponent().deletingLastPathComponent()

func readText(_ relative: String) throws -> String {
    try String(contentsOf: repoRoot.appendingPathComponent(relative), encoding: .utf8)
}

/// The names of the C functions in the header, read from the file. A header with no function fails the test.
func headerFunctions() throws -> [String] {
    var text = try readText("capi/include/ricemath_quad.h")
    text = text.replacingOccurrences(of: "/\\*.*?\\*/", with: "", options: .regularExpression)
    let pattern = try NSRegularExpression(pattern: "^(?:int32_t|uint32_t|const char) ?\\*?(rm_quad_\\w+)\\(", options: .anchorsMatchLines)
    let range = NSRange(text.startIndex..., in: text)
    let names = pattern.matches(in: text, range: range).compactMap { m -> String? in
        Range(m.range(at: 1), in: text).map { String(text[$0]) }
    }
    XCTAssertFalse(names.isEmpty, "no function found in capi/include/ricemath_quad.h")
    return names
}

/// "rm_quad_gauss_legendre_f32" gives ("gauss_legendre", true).
func splitName(_ cName: String) -> (String, Bool) {
    let base = String(cName.dropFirst("rm_quad_".count))
    return base.hasSuffix("_f32") ? (String(base.dropLast(4)), true) : (base, false)
}

/// Lines of docs/language-coverage.md for Swift: | Swift | rm_quad_name | reason |
func excusedFunctions() throws -> [String: String] {
    var result: [String: String] = [:]
    for line in try readText("docs/language-coverage.md").split(separator: "\n") {
        let cells = line.trimmingCharacters(in: CharacterSet(charactersIn: " |\t")).split(separator: "|", omittingEmptySubsequences: false).map { $0.trimmingCharacters(in: .whitespaces) }
        if cells.count == 3, cells[0] == "Swift", !cells[2].isEmpty { result[cells[1]] = cells[2] }
    }
    return result
}

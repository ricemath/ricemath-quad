import XCTest
import RiceMathQuad

final class PageTests: XCTestCase {
    func testPageStructureAndEveryFunction() throws {
        let page = try readText("swift/README.md")
        XCTAssertTrue(page.contains("<!-- user-page -->") && page.contains("## Release notes"), "page structure")
        XCTAssertNil(page.range(of: "Maven Central|Packagist|NuGet|Swift package index", options: [.regularExpression, .caseInsensitive]))
        let body = page.split(separator: "\n").filter { !$0.hasPrefix("**Languages:**") }.joined(separator: "\n")
        XCTAssertNil(body.range(of: "under construction", options: .caseInsensitive), "the page is not under construction")
        XCTAssertFalse(page.contains("Swift (under construction)"))
        XCTAssertTrue(page.contains("github.com/ricemath/ricemath-quad/tree/main/swift"), "link to the source folder")
        for name in try headerFunctions() {
            let base = splitName(name).0
            let words = base.split(separator: "_").map(String.init)
            let camel = words[0] + words.dropFirst().map { $0.prefix(1).uppercased() + $0.dropFirst() }.joined()
            XCTAssertTrue(page.contains("`\(camel)`"), "undocumented: \(camel)")
        }
    }

    func testNoSkipAndNoUnsafeFlagsInThePackage() throws {
        let fm = FileManager.default
        let folder = repoRoot.appendingPathComponent("swift")
        guard let walker = fm.enumerator(at: folder, includingPropertiesForKeys: nil) else { return XCTFail("no folder") }
        for case let url as URL in walker where url.pathExtension == "swift" && !url.path.contains("/.build/") {
            if url.lastPathComponent == "PageTests.swift" { continue }
            let text = try String(contentsOf: url, encoding: .utf8)
            XCTAssertFalse(text.contains("XCT" + "Skip"), "skip in \(url.lastPathComponent)")
            XCTAssertFalse(text.contains("unsafe" + "Flags"), "unsafe flags in \(url.lastPathComponent)")
        }
    }
}

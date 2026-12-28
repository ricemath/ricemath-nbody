import Foundation
import XCTest

final class CoverageTests: XCTestCase {
    /// Given the C headers, when the wrapper sources are read, then each function has a call or a reason.
    func testEveryCFunctionHasAWrapperOrAReason() throws {
        var expected = Set<String>()
        let headers = try FileManager.default.contentsOfDirectory(atPath: repoRoot.appendingPathComponent("capi/include").path)
            .filter { $0.hasSuffix(".h") }
        let declaration = try NSRegularExpression(pattern: #"\b(rm_nbody_\w+)\s*\([^;]*\);"#)
        for header in headers {
            let text = try readRepo("capi/include/" + header)
            for match in declaration.matches(in: text, range: NSRange(text.startIndex..., in: text)) {
                expected.insert(String(text[Range(match.range(at: 1), in: text)!]))
            }
        }
        XCTAssertFalse(expected.isEmpty, "the headers hold no function")
        var called = Set<String>()
        let sources = try FileManager.default.contentsOfDirectory(atPath: repoRoot.appendingPathComponent("swift/Sources/RiceMathNbody").path)
            .filter { $0.hasSuffix(".swift") }
        XCTAssertFalse(sources.isEmpty, "the wrapper sources are missing")
        let call = try NSRegularExpression(pattern: #"\b(rm_nbody_\w+)\("#)
        for source in sources {
            let text = try readRepo("swift/Sources/RiceMathNbody/" + source)
            for match in call.matches(in: text, range: NSRange(text.startIndex..., in: text)) {
                called.insert(String(text[Range(match.range(at: 1), in: text)!]))
            }
        }
        var reasons = Set<String>()
        for fields in try dataLines("swift/not-in-this-package.tsv") {
            XCTAssertEqual(fields.count, 2, "a line of not-in-this-package.tsv needs a function, a tab and a reason")
            reasons.insert(fields[0])
            XCTAssertTrue(expected.contains(fields[0]), "not-in-this-package.tsv names an unknown function: \(fields[0])")
        }
        let missing = expected.subtracting(called).subtracting(reasons).sorted()
        XCTAssertTrue(missing.isEmpty, "no Swift call and no reason for: \(missing)")
        let unknown = called.subtracting(expected).sorted()
        XCTAssertTrue(unknown.isEmpty, "Swift calls a function that is not in the headers: \(unknown)")
        print("coverage: \(expected.count - reasons.count) functions are called, \(reasons.count) have a reason")
    }
}

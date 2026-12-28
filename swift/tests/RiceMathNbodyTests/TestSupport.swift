import Foundation
import XCTest

/// The root of the repository, found from the place of this file.
let repoRoot: URL = URL(fileURLWithPath: #filePath)
    .deletingLastPathComponent().deletingLastPathComponent()
    .deletingLastPathComponent().deletingLastPathComponent()

/// Read a text file of the repository. A missing file is a failure, never a skip.
func readRepo(_ path: String) throws -> String {
    try String(contentsOf: repoRoot.appendingPathComponent(path), encoding: .utf8)
}

/// The lines of a TSV file without comment lines and blank lines.
func dataLines(_ path: String) throws -> [[String]] {
    try readRepo(path).split(separator: "\n", omittingEmptySubsequences: true)
        .filter { !$0.hasPrefix("#") }
        .map { $0.split(separator: "\t", omittingEmptySubsequences: false).map(String.init) }
}

/// Read a number as the reference files write it.
func number(_ text: String) -> Double {
    switch text {
    case "nan": return Double.nan
    case "inf": return Double.infinity
    case "-inf": return -Double.infinity
    default:
        guard let value = Double(text) else {
            XCTFail("not a number: \(text)")
            return Double.nan
        }
        return value
    }
}

/// Read a comma list of numbers. A dash means an empty list.
func numbers(_ text: String) -> [Double] {
    if text == "-" || text.isEmpty { return [] }
    return text.split(separator: ",").map { number(String($0)) }
}

/// One body list of a system: mass, position and velocity as three flat lists.
struct System {
    var mu: [Double] = []
    var pos: [Double] = []
    var vel: [Double] = []

    init(flat: [Double]) {
        for j in 0..<(flat.count / 7) {
            mu.append(flat[7 * j])
            pos += flat[7 * j + 1..<7 * j + 4]
            vel += flat[7 * j + 4..<7 * j + 7]
        }
    }
}

func systems() throws -> [String: [Double]] {
    var out: [String: [Double]] = [:]
    for fields in try dataLines("tests/fixtures/systems.tsv") where fields[0] != "system" {
        out[fields[0]] = numbers(fields[2])
    }
    return out
}

import CRiceMathNbody
import Foundation
import XCTest
@testable import RiceMathNbody

/// Call the replay dispatch in the chosen precision and give back Double values.
func dispatch(single: Bool, _ function: String, _ system: System, _ args: [Double]) throws -> [Double] {
    if single {
        return try replayFloat(function, mu: system.mu.map { Float($0) }, pos: system.pos.map { Float($0) },
                               vel: system.vel.map { Float($0) }, args: args.map { Float($0) }).map { Double($0) }
    }
    return try replayDouble(function, mu: system.mu, pos: system.pos, vel: system.vel, args: args)
}

/// Call a C function with a work array that is one body too short. Give back the error.
func shortWorkspace(single: Bool, function: String, label: String, system: System, args: [Double]) -> NBodyError? {
    let n = system.mu.count
    var detail = rm_nbody_error_detail()
    var code: Int32 = 0
    if single {
        let mu = system.mu.map { Float($0) }, pos = system.pos.map { Float($0) }, vel = system.vel.map { Float($0) }
        var a = [Float](repeating: 0, count: 3 * n), b = [Float](repeating: 0, count: 3 * n)
        if function == "accelerations" {
            code = rm_nbody_accelerations_f32(mu, n, pos, n, Float(args[0]), &a, n - 1, &detail)
        } else if label == "short_out" {
            code = rm_nbody_to_jacobi_f32(mu, n, pos, n, vel, n, &a, n - 1, &b, n - 1, &detail)
        } else {
            var p = pos, v = vel
            code = rm_nbody_leapfrog_kdk_f32(mu, n, &p, n, &v, n, &a, n - 1, Float(args[0]), Float(args[1]),
                                             UInt32(args[2]), &detail)
        }
    } else {
        var a = [Double](repeating: 0, count: 3 * n), b = [Double](repeating: 0, count: 3 * n)
        if function == "accelerations" {
            code = rm_nbody_accelerations(system.mu, n, system.pos, n, args[0], &a, n - 1, &detail)
        } else if label == "short_out" {
            code = rm_nbody_to_jacobi(system.mu, n, system.pos, n, system.vel, n, &a, n - 1, &b, n - 1, &detail)
        } else {
            var p = system.pos, v = system.vel
            code = rm_nbody_leapfrog_kdk(system.mu, n, &p, n, &v, n, &a, n - 1, args[0], args[1],
                                         UInt32(args[2]), &detail)
        }
    }
    return code == 0 ? nil : NBodyError(code: code, detail: detail)
}

final class ReplayTests: XCTestCase {
    /// Given the generated reference rows, when both precisions run, then each row holds at its own bound.
    func testFixtureReplay() throws {
        let all = try systems()
        var checked = 0
        for single in [false, true] {
            let files = single ? ["cases_f32.tsv", "yoshida6_f32.tsv"] : ["cases.tsv", "yoshida6.tsv"]
            var rows: [[String]] = []
            for file in files { rows += try dataLines("tests/fixtures/" + file) }
            var previous = ""
            var result: [Double]?
            var fault: NBodyError?
            for f in rows where f[0] != "function" {
                let key = [f[0], f[1], f[2], f[3]].joined(separator: "/")
                if key != previous {
                    result = nil
                    fault = nil
                    previous = key
                    var system = System(flat: all[f[3]] ?? [])
                    if f[1] == "short_pos" { system.pos.removeLast(min(3, system.pos.count)) }
                    if f[1] == "short_vel" { system.vel.removeLast(min(3, system.vel.count)) }
                    do {
                        if f[1] == "short_acc" || f[1] == "short_out" {
                            fault = shortWorkspace(single: single, function: f[0], label: f[1], system: system, args: numbers(f[2]))
                            if fault == nil { XCTFail("\(key): C accepted a short work array") }
                        } else {
                            result = try dispatch(single: single, f[0], system, numbers(f[2]))
                        }
                    } catch let error as NBodyError {
                        fault = error
                    }
                }
                if f[5] != "-" {
                    XCTAssertNotNil(fault, "\(key) expected \(f[5])")
                    if f[5].hasPrefix("InvalidInput:") {
                        XCTAssertEqual(fault?.kind, .invalidInput, key)
                        XCTAssertEqual(fault?.field, String(f[5].dropFirst(13)), key)
                    } else {
                        XCTAssertEqual(fault?.kind, .noValue, key)
                    }
                } else {
                    guard let result, fault == nil, let index = Int(f[4]), index < result.count else {
                        XCTFail("\(key): no result, fault \(String(describing: fault))")
                        continue
                    }
                    let got = result[index], want = number(f[6])
                    let bound = number(f[8]) * (single ? 0x1p-23 : 0x1p-52) * number(f[7])
                    XCTAssertTrue(got.isFinite && abs(got - want) <= bound, "\(key)[\(index)] \(got) != \(want) bound \(bound)")
                    if f[9] != "-" {
                        XCTAssertTrue(abs(got - number(f[9])) <= bound + abs(number(f[9]) - want), "\(key) route X")
                    }
                }
                checked += 1
            }
        }
        XCTAssertGreaterThan(checked, 0)
        print("fixtureReplay: \(checked) reference and error rows")
    }

    func dataRows(_ name: String) throws -> [[Double]] {
        try dataLines("tests/data/\(name).tsv").map { $0.map(number) }
    }

    /// Given the tree data, when the tiled and tree calls run, then both precisions match the reference.
    func testTreeReference() throws {
        let rows = try dataRows("tree")
        let mu = rows.map { $0[0] }, pos = rows.flatMap { Array($0[1...3]) }
        for single in [false, true] {
            var runs: [(String, [Double])] = []
            for tile in [1, 5, 48, 1000] {
                runs.append(("tiled \(tile)", single
                    ? try accelerationsTiledNhp07(mu: mu.map { Float($0) }, pos: pos.map { Float($0) }, softening: 0.05, tile: tile).map { Double($0) }
                    : try accelerationsTiledNhp07(mu: mu, pos: pos, softening: 0.05, tile: tile)))
            }
            runs.append(("tree", single
                ? try accelerationsTreeBh86(mu: mu.map { Float($0) }, pos: pos.map { Float($0) }, softening: 0.05, theta: 1e-10).map { Double($0) }
                : try accelerationsTreeBh86(mu: mu, pos: pos, softening: 0.05, theta: 1e-10)))
            for (name, got) in runs {
                for j in 0..<rows.count {
                    let norm = (rows[j][4] * rows[j][4] + rows[j][5] * rows[j][5] + rows[j][6] * rows[j][6]).squareRoot()
                    var error = 0.0
                    for c in 0..<3 { error = hypot(error, got[3 * j + c] - rows[j][4 + c]) }
                    XCTAssertLessThan(error / norm, single ? 2e-5 : 1e-12, "\(name) body \(j)")
                }
            }
        }
        XCTAssertEqual(treeNodeSize() % treeNodeAlign(), 0)
        XCTAssertEqual(treeNodeSizeF32() % treeNodeAlignF32(), 0)
    }

    /// Given the Henon data, when the system is scaled and converted back, then it follows the reference.
    func testUnitReference() throws {
        let rows = try dataRows("units")
        let n = rows.count - 1
        for single in [false, true] {
            let tol = single ? 2e-5 : 1e-12
            var mu = (0..<n).map { rows[$0][0] }
            var pos = (0..<n).flatMap { Array(rows[$0][1...3]) }
            var vel = (0..<n).flatMap { Array(rows[$0][4...6]) }
            var sizes = [0.0, 0.0, 0.0]
            var muF = mu.map { Float($0) }, posF = pos.map { Float($0) }, velF = vel.map { Float($0) }
            if single {
                let u = try toHenonHm86(mu: &muF, pos: &posF, vel: &velF)
                sizes = [Double(u.length), Double(u.mass), Double(u.time)]
                mu = muF.map { Double($0) }; pos = posF.map { Double($0) }; vel = velF.map { Double($0) }
            } else {
                let u = try toHenonHm86(mu: &mu, pos: &pos, vel: &vel)
                sizes = [u.length, u.mass, u.time]
            }
            let ref = rows[n]
            for (j, r) in [1, 0, 2].enumerated() {
                XCTAssertEqual(sizes[j], ref[r], accuracy: tol * abs(sizes[j]), "unit size \(j)")
            }
            for j in 0..<n {
                XCTAssertEqual(mu[j], rows[j][7], accuracy: tol * max(1e-3, abs(rows[j][7])), "scaled mass")
                for c in 0..<3 {
                    XCTAssertEqual(pos[3 * j + c], rows[j][8 + c], accuracy: tol * max(1e-3, abs(rows[j][8 + c])), "scaled position")
                    XCTAssertEqual(vel[3 * j + c], rows[j][11 + c], accuracy: tol * max(1e-3, abs(rows[j][11 + c])), "scaled velocity")
                }
            }
            let scaledPos = pos, scaledVel = vel
            var back: ([Double], [Double])
            if single {
                let (l, m, t) = (Float(sizes[0]), Float(sizes[1]), Float(sizes[2]))
                let c = try henonUnitsHm86(totalMass: m, virialRadius: l, g: 1)
                for (j, v) in [c.length, c.mass, c.time].enumerated() {
                    XCTAssertEqual(Double(v), sizes[j], accuracy: tol * abs(sizes[j]), "Henon constructor")
                }
                try toPhysical(length: l, mass: m, time: t, pos: &posF, vel: &velF)
                try fromPhysical(length: l, mass: m, time: t, pos: &posF, vel: &velF)
                back = (posF.map { Double($0) }, velF.map { Double($0) })
            } else {
                let c = try henonUnitsHm86(totalMass: sizes[1], virialRadius: sizes[0], g: 1)
                for (j, v) in [c.length, c.mass, c.time].enumerated() {
                    XCTAssertEqual(v, sizes[j], accuracy: tol * abs(sizes[j]), "Henon constructor")
                }
                try toPhysical(length: sizes[0], mass: sizes[1], time: sizes[2], pos: &pos, vel: &vel)
                try fromPhysical(length: sizes[0], mass: sizes[1], time: sizes[2], pos: &pos, vel: &vel)
                back = (pos, vel)
            }
            for j in 0..<scaledPos.count {
                XCTAssertEqual(back.0[j], scaledPos[j], accuracy: tol * max(1e-3, abs(scaledPos[j])), "position round trip")
                XCTAssertEqual(back.1[j], scaledVel[j], accuracy: tol * max(1e-3, abs(scaledVel[j])), "velocity round trip")
            }
        }
    }

    /// Given the encounter data, when either hybrid runs, then it meets the bounds of the core.
    func testHybridReference() throws {
        let rows = try dataRows("hybrid")
        let n = rows.count
        var mu = [Double](), pos = [Double](), vel = [Double]()
        for r in rows {
            mu.append(r[1]); pos += [r[2], r[3], 0]; vel += [r[4], r[5], 0]
        }
        let rc = [Double](repeating: 0.08, count: n)
        for single in [false, true] {
            for name in ["hybridC99", "hybridDll98"] {
                var p = pos, v = vel
                var pf = pos.map { Float($0) }, vf = vel.map { Float($0) }
                switch (single, name) {
                case (false, "hybridC99"):
                    try hybridC99(mu: mu, pos: &p, vel: &v, rCrit: rc, dt: 0.1, steps: 60, substeps: 8)
                case (false, _):
                    try hybridDll98(mu: mu, pos: &p, vel: &v, rCrit: rc, dt: 0.1, steps: 60, levels: 4, substeps: 3, ratio: 0.5)
                case (true, "hybridC99"):
                    try hybridC99(mu: mu.map { Float($0) }, pos: &pf, vel: &vf, rCrit: rc.map { Float($0) }, dt: 0.1, steps: 60, substeps: 8)
                default:
                    try hybridDll98(mu: mu.map { Float($0) }, pos: &pf, vel: &vf, rCrit: rc.map { Float($0) }, dt: 0.1, steps: 60,
                                    levels: 4, substeps: 3, ratio: 0.5)
                }
                if single { p = pf.map { Double($0) }; v = vf.map { Double($0) } }
                let tol = single ? 1e-4 : 5e-5
                for j in 0..<n {
                    for c in 0..<2 {
                        XCTAssertEqual(p[3 * j + c], rows[j][6 + c], accuracy: tol, "\(name) position")
                        XCTAssertEqual(v[3 * j + c], rows[j][8 + c], accuracy: tol, "\(name) velocity")
                    }
                }
            }
        }
    }
}

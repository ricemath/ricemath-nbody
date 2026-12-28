import XCTest
@testable import RiceMathNbody

final class UncertainTests: XCTestCase {
    func close(_ got: Double, _ want: Double, _ what: String) {
        let scale = max(abs(want), Double.leastNormalMagnitude)
        XCTAssertLessThanOrEqual(abs(got - want), 1e-9 * scale, "\(what): got \(got), want \(want)")
    }

    func measured(_ v: [Double], _ u: [Double]) -> [Measured<Double>] {
        zip(v, u).map { Measured(value: $0, stdDev: $1) }
    }

    /// Given the reference table, when the calls run, then value, standard deviation and gradient agree.
    func testReference() throws {
        var rows = 0
        for f in try dataLines("tests/data/uncertain_reference.tsv") where f[0] != "function" {
            let v = numbers(f[2]), u = numbers(f[3]), grad = numbers(f[5])
            let value = number(f[4]), sd = number(f[6])
            let m = measured(v, u)
            let what = "\(f[0]) case \(f[1])"
            let r: MeasuredOut<Double>
            let plain: Double
            var row = 0
            switch f[0] {
            case "hill_radius":
                r = try hillRadius(a: m[0], e: m[1], muBody: m[2], muCentral: m[3])
                plain = try hillRadius(a: v[0], e: v[1], muBody: v[2], muCentral: v[3])
            case "changeover_weight":
                r = try changeoverWeight(r: m[0], rCrit: m[1])
                plain = try changeoverWeight(r: v[0], rCrit: v[1])
            case "changeover_weight_derivative":
                r = try changeoverWeightDerivative(r: m[0], rCrit: m[1])
                plain = try changeoverWeightDerivative(r: v[0], rCrit: v[1])
            case "mutual_hill_radius":
                r = try mutualHillRadius(a1: m[0], a2: m[1], mu1: m[2], mu2: m[3], muCentral: m[4])
                plain = try mutualHillRadius(a1: v[0], a2: v[1], mu1: v[2], mu2: v[3], muCentral: v[4])
            default:
                let s = try henonUnitsHm86(totalMass: m[0], virialRadius: m[1], g: m[2])
                let p = try henonUnitsHm86(totalMass: v[0], virialRadius: v[1], g: v[2])
                switch f[0] {
                case "henon_units_hm86_length": r = s.length; plain = p.length; row = 0
                case "henon_units_hm86_mass": r = s.mass; plain = p.mass; row = 1
                default: r = s.time; plain = p.time; row = 2
                }
            }
            XCTAssertEqual(r.value.bitPattern, plain.bitPattern, "\(what): bits")
            close(r.value, value, what)
            close(r.stdDev, sd, what)
            let base = f[0].hasPrefix("henon") ? "henon_units_hm86" : f[0]
            let p = try propagate(base, v, u)
            let g = Array(p.gradient[row * v.count..<(row + 1) * v.count])
            XCTAssertEqual(g.count, grad.count, "\(what): gradient length")
            for i in 0..<min(g.count, grad.count) {
                if grad[i] == 0 { XCTAssertEqual(g[i], 0, "\(what) gradient \(i)") } else { close(g[i], grad[i], "\(what) gradient \(i)") }
            }
            rows += 1
        }
        XCTAssertGreaterThan(rows, 0)
    }

    func propagate(_ base: String, _ v: [Double], _ u: [Double]) throws -> Propagation<Double> {
        switch base {
        case "hill_radius": return try hillRadiusPropagate(value: v, stdDev: u)
        case "changeover_weight": return try changeoverWeightPropagate(value: v, stdDev: u)
        case "changeover_weight_derivative": return try changeoverWeightDerivativePropagate(value: v, stdDev: u)
        case "mutual_hill_radius": return try mutualHillRadiusPropagate(value: v, stdDev: u)
        default: return try henonUnitsHm86Propagate(value: v, stdDev: u)
        }
    }

    /// Given exact inputs in Float, when the uncertain call runs, then its value is the plain one.
    func testFloatForms() throws {
        let u = try hillRadius(a: Measured<Float>(value: 1, stdDev: 0), e: Measured<Float>(value: 0.1, stdDev: 0),
                               muBody: Measured<Float>(value: 1e-3, stdDev: 0), muCentral: Measured<Float>(value: 1, stdDev: 0))
        let plain = try hillRadius(a: Float(1), e: Float(0.1), muBody: Float(1e-3), muCentral: Float(1))
        XCTAssertEqual(u.value.bitPattern, plain.bitPattern)
        XCTAssertEqual(u.stdDev, 0)
        let p = try henonUnitsHm86Propagate(value: [Float(2), 3, 1], stdDev: [0, 0, 0])
        XCTAssertEqual(p.values.count, 3)
        XCTAssertEqual(p.gradient.count, 9)
    }

    /// Given bad inputs, when the calls run, then the error names the reason, or the result has a note.
    func testErrorsAndNotes() throws {
        func expect(_ kind: NBodyErrorKind, _ what: String, _ body: () throws -> Void) {
            do { try body(); XCTFail("\(what) was accepted") } catch let e as NBodyError {
                XCTAssertEqual(e.kind, kind, "\(what): \(e)")
            } catch { XCTFail("\(error)") }
        }
        expect(.badStdDev, "negative std_dev") {
            _ = try hillRadius(a: Measured(value: 1.0, stdDev: -1), e: Measured(value: 0.1, stdDev: 0),
                               muBody: Measured(value: 1e-3, stdDev: 0), muCentral: Measured(value: 1.0, stdDev: 0))
        }
        expect(.badStdDev, "infinite std_dev") {
            _ = try hillRadiusPropagate(value: [1, 0.1, 1e-3, 1], stdDev: [0, 0, Double.infinity, 0])
        }
        expect(.invalidInput, "e out of range") {
            _ = try hillRadius(a: Measured(value: 1.0, stdDev: 0), e: Measured(value: 1.5, stdDev: 0),
                               muBody: Measured(value: 1e-3, stdDev: 0), muCentral: Measured(value: 1.0, stdDev: 0))
        }
        expect(.badCorrelation, "bad correlation") {
            _ = try henonUnitsHm86Propagate(value: [1.0, 1, 1], stdDev: [0.0, 0, 0], corr: [1.0, 2, 0, 2, 1, 0, 0, 0, 1])
        }
        expect(.invalidInput, "wrong length") {
            _ = try hillRadiusPropagate(value: [1, 0.1], stdDev: [0, 0])
        }
        let near = try hillRadius(a: Measured(value: 1.0, stdDev: 0), e: Measured(value: 0.95, stdDev: 0.05),
                                  muBody: Measured(value: 1e-3, stdDev: 0), muCentral: Measured(value: 1.0, stdDev: 0))
        XCTAssertEqual(near.note?.kind, .nearLimit)
        XCTAssertEqual(near.note?.inputIndex, 1)
        XCTAssertTrue(near.note?.text.contains("near_limit") ?? false, "\(String(describing: near.note))")
        let inside = try hillRadius(a: Measured(value: 1.0, stdDev: 0), e: Measured(value: 0.5, stdDev: 0),
                                    muBody: Measured(value: 1e-3, stdDev: 0), muCentral: Measured(value: 1.0, stdDev: 0))
        XCTAssertNil(inside.note)
    }
}

import XCTest
@testable import RiceMathNbody

final class ErrorTests: XCTestCase {
    func fault(_ field: String, _ what: String, _ body: () throws -> Void) {
        do {
            try body()
            XCTFail("\(what) accepted an invalid \(field)")
        } catch let e as NBodyError {
            XCTAssertEqual(e.kind, .invalidInput, "\(what): \(e)")
            XCTAssertEqual(e.field, field, "\(what): \(e)")
        } catch {
            XCTFail("\(what): \(error)")
        }
    }

    /// Given invalid inputs, when the calls run, then the error names the field.
    func testErrorsNameTheField() throws {
        let mu: [Double] = [1], pos: [Double] = [1, 2, 3]
        var p = pos, v: [Double] = [0, 0, 0]
        let rc: [Double] = [0.1]
        fault("tile", "tiled") { _ = try accelerationsTiledNhp07(mu: mu, pos: pos, softening: 0, tile: 0) }
        fault("tile", "tiled negative") { _ = try accelerationsTiledNhp07(mu: mu, pos: pos, softening: 0, tile: -1) }
        fault("theta", "tree") { _ = try accelerationsTreeBh86(mu: mu, pos: pos, softening: 0, theta: -1) }
        fault("softening", "tree") { _ = try accelerationsTreeBh86(mu: mu, pos: pos, softening: -1, theta: 1) }
        fault("pos", "tiled short pos") { _ = try accelerationsTiledNhp07(mu: mu, pos: [1], softening: 0, tile: 1) }
        fault("substeps", "c99") { try hybridC99(mu: mu, pos: &p, vel: &v, rCrit: rc, dt: 1, steps: 1, substeps: 0) }
        fault("steps", "c99 negative") { try hybridC99(mu: mu, pos: &p, vel: &v, rCrit: rc, dt: 1, steps: -1, substeps: 1) }
        fault("steps", "c99 large") { try hybridC99(mu: mu, pos: &p, vel: &v, rCrit: rc, dt: 1, steps: 0x1_0000_0000, substeps: 1) }
        fault("levels", "dll98") { try hybridDll98(mu: mu, pos: &p, vel: &v, rCrit: rc, dt: 1, steps: 1, levels: 9, substeps: 3, ratio: 0.5) }
        fault("substeps", "dll98") { try hybridDll98(mu: mu, pos: &p, vel: &v, rCrit: rc, dt: 1, steps: 1, levels: 4, substeps: 256, ratio: 0.5) }
        fault("ratio", "dll98") { try hybridDll98(mu: mu, pos: &p, vel: &v, rCrit: rc, dt: 1, steps: 1, levels: 4, substeps: 3, ratio: 1) }
        fault("total_mass", "henon") { _ = try henonUnitsHm86(totalMass: 0.0, virialRadius: 1.0, g: 1.0) }
        fault("length", "from physical") { try fromPhysical(length: 0, mass: 1, time: 1, pos: &p, vel: &v) }
        fault("time", "to physical") { try toPhysical(length: 1, mass: 1, time: 0, pos: &p, vel: &v) }
        fault("a", "wrong vector length") { _ = try add(a: [1.0, 2.0], b: [1.0, 2.0, 3.0]) }
    }

    /// Given edge inputs, when the calls run, then no-op calls keep the state and the algebra holds.
    func testEdgesAndProperties() throws {
        let mu: [Double] = [1]
        var pos: [Double] = [1, 2, 3], vel: [Double] = [0, 0, 0]
        let rc: [Double] = [0.1]
        let start = pos
        try hybridC99(mu: mu, pos: &pos, vel: &vel, rCrit: rc, dt: 1, steps: 0, substeps: 1)
        try hybridDll98(mu: mu, pos: &pos, vel: &vel, rCrit: rc, dt: 1, steps: 0, levels: 4, substeps: 3, ratio: 0.5)
        XCTAssertEqual(pos, start)
        try suzuki4(mu: mu, pos: &pos, vel: &vel, softening: 0, dt: 0, steps: 0)
        try suzuki6(mu: mu, pos: &pos, vel: &vel, softening: 0, dt: 0, steps: 0)
        try wisdomHolman(mu: mu, pos: &pos, vel: &vel, dt: 0, steps: 0)
        XCTAssertEqual(pos, start)
        var pc = [Double](repeating: 0, count: 3), vc = [Double](repeating: 0, count: 3)
        try leapfrogKdkCompensated(mu: mu, pos: &pos, vel: &vel, posC: &pc, velC: &vc, softening: 0, dt: 0, steps: 0)
        let a: [Double] = [1, 2, 3], b: [Double] = [3, 2, 1]
        XCTAssertEqual(try add(a: a, b: b), [4, 4, 4])
        XCTAssertEqual(try sub(a: try add(a: a, b: b), b: b), a)
        XCTAssertEqual(try dot(a: a, b: b), 10)
        XCTAssertEqual(try norm(a: a), 14.0.squareRoot(), accuracy: 1e-12)
        XCTAssertEqual(try dot(a: a, b: try cross(a: a, b: b)), 0)
        XCTAssertEqual(try scale(s: 0.5, a: a)[0], 0.5)
        try kick(vel: &vel, acc: a, h: 1)
        XCTAssertEqual(vel, a)
        try drift(pos: &pos, vel: vel, h: 1)
        XCTAssertEqual(pos[0], 2)
        XCTAssertEqual(try changeoverWeight(r: 0.0, rCrit: 1.0), 0)
        XCTAssertEqual(try changeoverWeightDerivative(r: 0.0, rCrit: 1.0), 0)
        let hill = try hillRadius(a: 1.0, e: 0.0, muBody: 2.0, muCentral: 1.0)
        XCTAssertEqual(try mutualHillRadius(a1: 1.0, a2: 1.0, mu1: 1.0, mu2: 1.0, muCentral: 1.0), hill, accuracy: 1e-12)
        let pairMu: [Double] = [1, 1], pairPos: [Double] = [1, 2, 3, -1, -2, -3]
        let inertia = try momentOfInertia(mu: pairMu, pos: pairPos)
        XCTAssertEqual(inertia, 28)
        XCTAssertEqual(try momentOfInertiaRate(mu: pairMu, pos: pairPos, vel: pairPos), 56)
        let tensor = try inertiaTensor(mu: pairMu, pos: pairPos)
        XCTAssertEqual(tensor[0] + tensor[4] + tensor[8], 2 * inertia)
        let radius: [Double] = [1, 0, 0], speed: [Double] = [0, 1, 0]
        XCTAssertEqual(try pairSemiMajorAxis(muPair: 1, dr: radius, dv: speed), 1, accuracy: 1e-12)
        XCTAssertEqual(try pairEccentricity(muPair: 1, dr: radius, dv: speed), 0, accuracy: 1e-12)
        XCTAssertEqual(try keplerDrift(gm: 1, pos: radius, vel: speed, dt: 0), radius + speed)
        let period = try minPairPeriod(mu: [1.0, 0.0], pos: [0.0, 0, 0, 1, 0, 0], vel: [0.0, 0, 0, 0, 1, 0])
        XCTAssertEqual(period, 2 * Double.pi, accuracy: 1e-12)
        let hit = try linearCollisionTime(r1: [0, 0, 0], v1: radius, r2: radius, v2: [0, 0, 0], radiusSum: 0, dt: 1)
        XCTAssertTrue(hit.hit)
        XCTAssertEqual(hit.time, 1)
        let merged = try mergePair(mu1: 1, r1: radius, v1: speed, mu2: 1, r2: radius, v2: speed)
        XCTAssertEqual(merged[0], 2)
        XCTAssertEqual(Array(merged[1...3]), radius)
        XCTAssertEqual(Array(merged[4...6]), speed)
        XCTAssertFalse(version().isEmpty)
        XCTAssertFalse(errorKindName(0).isEmpty)
        XCTAssertEqual(errorKind(0), 0)
    }

    /// Given a failing call, when the error is read, then kind, code and reason are set.
    func testErrorFields() {
        do {
            _ = try energy(mu: [1.0, 1], pos: [0.0, 0, 0], vel: [0.0, 0, 0, 0, 0, 0], softening: 0)
            XCTFail("a short position list was accepted")
        } catch let e as NBodyError {
            XCTAssertEqual(e.kind, .invalidInput)
            XCTAssertFalse(e.reason.isEmpty)
            XCTAssertFalse(e.description.isEmpty)
        } catch {
            XCTFail("\(error)")
        }
    }
}

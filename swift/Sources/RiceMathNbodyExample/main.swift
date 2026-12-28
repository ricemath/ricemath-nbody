import RiceMathNbody

let mu: [Double] = [1.0, 0.001]
var pos: [Double] = [0, 0, 0, 1, 0, 0]
var vel: [Double] = [0, 0, 0, 0, 1, 0]
do {
    let acc = try accelerations(mu: mu, pos: pos, softening: 0.0)
    print("acceleration of body 1: \(acc[3]) \(acc[4]) \(acc[5])")
    let before = try energy(mu: mu, pos: pos, vel: vel, softening: 0.0)
    try leapfrogKdk(mu: mu, pos: &pos, vel: &vel, softening: 0.0, dt: 0.01, steps: 100)
    let after = try energy(mu: mu, pos: pos, vel: vel, softening: 0.0)
    print("energy before: \(before)")
    print("energy change is small: \(abs(after - before) < 1e-6)")
} catch let error as NBodyError {
    print("error: \(error.kind) \(error.field)")
}

import RiceMathTeos10

do {
    let rho = try Teos10.rhoT(35.0, 10.0, 1000.0)
    print("density: \(rho) kg/m^3")

    let sa = Measured(value: 35.0, stdDev: 0.1)
    let t = Measured(value: 10.0, stdDev: 0.05)
    let p = Measured(value: 1000.0, stdDev: 1.0)
    let m = try Teos10.rhoT(sa, t, p)
    let spread = Double(Int(m.stdDev * 1e6)) / 1e6
    print("density: \(m.value) +/- \(spread) kg/m^3, note: \(m.note?.text ?? "none")")

    _ = try Teos10.rhoT(-1.0, 10.0, 0.0)
} catch let error as Teos10Error {
    print("\(error.kind) in \(error.field): \(error.reason)")
}

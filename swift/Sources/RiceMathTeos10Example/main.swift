import RiceMathTeos10

do {
    let rho = try Teos10.rhoT(35.0, 10.0, 1000.0)
    print("density: \(rho) kg/m^3")
    let bad = try Teos10.rhoT(-1.0, 10.0, 0.0)
    print(bad)
} catch let error as Teos10Error {
    print("\(error.kind) in \(error.field): \(error.reason)")
}

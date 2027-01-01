//! Probe.
use ricemath_teos10::density::rho_t_u;
use ricemath_teos10::uncertain::Measured;
fn main() {
    let sa = Measured::new(35.0_f64, 0.1).unwrap();
    let t = Measured::exact(10.0);
    let p = Measured::exact(1000.0);
    println!("u {:?}", rho_t_u(sa, t, p));
}

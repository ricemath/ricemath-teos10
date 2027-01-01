//! Probe.
use num_core::Measured;
use ricemath_teos10::*;
fn main() {
    let sa = Measured::new(35.0_f64, 0.1).unwrap();
    let t = Measured::new(10.0_f64, 0.01).unwrap();
    let p = Measured::new(1000.0_f64, 1.0).unwrap();
    println!("u {:?}", rho_t_u(sa, t, p));
}

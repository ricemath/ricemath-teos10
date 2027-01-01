use ricemath_teos10::*;
fn main() {
    println!("f64 {:?}", rho_t(35.0_f64, 10.0, 1000.0));
    println!("f32 {:?}", rho_t(35.0_f32, 10.0_f32, 1000.0_f32));
    println!("ratio {:?}", rho_t_ratio(35_i32, 10_i32, 1000_i32));
    println!("ratio_frac {:?}", rho_t_ratio(Fraction::new(1, 3).unwrap(), 10_i32, 1000_i32));
}

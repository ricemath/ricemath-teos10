//! scratch
use ricemath_teos10::frazil as fz;
#[test]
fn dbg() {
    let x = [35.0_f64, 500.0, 0.1];
    let all = fz::frazil_ratios_adiabatic_propagate(x, [0.01, 0.0, 0.01], None).unwrap();
    for k in 0..3 {
        let g = all[k].as_ref().unwrap().gradient;
        for i in 0..3 {
            let h = [1e-3, 1.0, 1e-4][i];
            let (mut a, mut b) = (x, x);
            a[i] += h; b[i] -= h;
            let f = |v: [f64;3]| { let t = fz::frazil_ratios_adiabatic(v[0], v[1], v[2]).unwrap(); [t.0, t.1, t.2][k] };
            println!("k{k} i{i} grad {:e} fd {:e}", g[i], (f(a)-f(b))/(2.0*h));
        }
    }
}

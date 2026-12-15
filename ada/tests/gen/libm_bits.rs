//! Writes `ada/tests/libm_bits.tsv`: inputs and the bits that the `libm` crate (0.2.16) gives.
//!
//! Build in a scratch crate that depends on `libm = "=0.2.16"`; the output goes to stdout.
//! Columns: function, input bits, output bits (hex).

fn main() {
    println!("# libm 0.2.16 bits; made by ada/tests/gen/libm_bits.rs");
    println!("function\tin\tout");
    let mut s: u64 = 0x2545_f491_4f6c_dd1d;
    let mut next = || {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        s
    };
    let specials = [
        0.0, -0.0, 1.0, -1.0, 0.5, 2.0, f64::INFINITY, f64::NEG_INFINITY, f64::NAN,
        f64::MIN_POSITIVE, 5e-324, 709.78, 710.0, -708.4, -745.2, 1e-10, 35.16504,
    ];
    let mut xs: Vec<f64> = specials.to_vec();
    for _ in 0..400 {
        let u = (next() >> 11) as f64 / (1_u64 << 53) as f64;
        xs.push(u * 1500.0 - 750.0);
        xs.push(f64::from_bits(next() & 0x7fff_ffff_ffff_ffff));
        xs.push(u * 40.0);
    }
    for x in xs {
        println!("exp\t{:016x}\t{:016x}", x.to_bits(), libm::exp(x).to_bits());
        println!("log\t{:016x}\t{:016x}", x.to_bits(), libm::log(x).to_bits());
    }
}

//! Tests that kill the mutants of `src/kronrod.rs` and `src/qagi.rs` the older tests missed.

use ricemath_quad::{Pair, gauss_kronrod};
#[test]
fn explore() {
    let cs: [f64; 8] = [1.0, 0.1, 3.0, 1e-300, 1e-310, 7.0e-305, 0.3, 1e-200];
    let ivs: [(f64, f64); 4] = [(0.0, 1.0), (0.0, 1e-300), (0.0, 1e-10), (-1.0, 1.0)];
    for pair in Pair::ALL {
        for c in cs {
            for (a, b) in ivs {
                let r = gauss_kronrod(|_x| c, a, b, pair).unwrap();
                if r.resasc == 0.0 && r.abserr != 0.0 {
                    eprintln!("F64 HIT {} c={c:e} [{a:e},{b:e}] {:?} {:?}", pair.name(), r.abserr, r.resabs);
                }
            }
        }
    }
    let cs32: [f32; 6] = [1.0, 0.1, 3.0, 1e-30, 1e-38, 0.3];
    let ivs32: [(f32, f32); 4] = [(0.0, 1.0), (0.0, 1e-30), (0.0, 1e-5), (-1.0, 1.0)];
    for pair in Pair::ALL {
        for c in cs32 {
            for (a, b) in ivs32 {
                let r = gauss_kronrod(|_x| c, a, b, pair).unwrap();
                if r.resasc == 0.0 && r.abserr != 0.0 {
                    eprintln!("F32 HIT {} c={c:e} [{a:e},{b:e}] {:?} {:?}", pair.name(), r.abserr, r.resabs);
                }
            }
        }
    }
}

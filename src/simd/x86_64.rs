//! AVX2 arithmetic preserves the scalar operation order, including scalar tails.
use core::arch::x86_64::*;
macro_rules! kernel {
                ($t:ident, $lanes:literal, $load:ident, $store:ident, $set:ident, $add:ident, $sub:ident, $mul:ident, $name:ident, ($($arg:ident: $argty:ty),*), ($($constant:ident),*),
                 ($($v:ident: $input:ident),*), ($($s:ident: $output:ident = $expr:expr),+), ($($tail:ident),*)) => {
                    /// # Safety
                    /// The caller must ensure AVX2 is available on this CPU.
                    #[target_feature(enable = "avx2")]
                    pub(crate) unsafe fn $name($($arg: $argty),*) {
                        let n = [$($input.len(),)* $($output.len(),)+].into_iter().min().unwrap_or(0);
                        let n = n - n % $lanes;
                        $(let ($input, $v) = $input.split_at(n);)*
                        $(let ($output, $s) = $output.split_at_mut(n);)+
                        crate::batch::kernel::$name($($tail),*);
                        $(let mut $input = $input.chunks_exact($lanes);)*
                        $(let mut $output = $output.chunks_exact_mut($lanes);)+
                        $(let $constant = $set($constant);)*
                        while let ($ (Some($input),)* $(Some($output),)+) = ($($input.next(),)* $($output.next(),)+) {
                            $(// SAFETY: each chunk contains exactly one vector of readable elements.
                            let $v = unsafe { $load($input.as_ptr()) };)*
                            $(// SAFETY: each output chunk contains exactly one readable vector.
                            let $s = unsafe { $load($output.as_ptr()) };
                            let _ = $s;)+
                            $(// SAFETY: each output chunk contains exactly one writable vector.
                            unsafe { $store($output.as_mut_ptr(), $expr); })+
                        }
                    }
                };
            }

macro_rules! kernels {
    ($t:ident, $lanes:literal, $load:ident, $store:ident, $set:ident, $add:ident, $sub:ident, $mul:ident) => {
        pub(super) mod $t {
            use super::*;
            kernel!($t, $lanes, $load, $store, $set, $add, $sub, $mul, gl_nodes, (centr: &[$t], hlgth: &[$t], x: $t, minus: &mut [$t], plus: &mut [$t]), (x),
                (c: centr, h: hlgth), (m: minus = $sub(c, $mul(h, x)), p: plus = $add(c, $mul(h, x))), (c, h, x, m, p));
            kernel!($t, $lanes, $load, $store, $set, $add, $sub, $mul, gl_add_pair, (sum: &mut [$t], w: $t, f1: &[$t], f2: &[$t]), (w),
                (a: f1, b: f2), (s: sum = $add(s, $mul(w, $add(a, b)))), (s, w, a, b));
            kernel!($t, $lanes, $load, $store, $set, $add, $sub, $mul, gl_add_centre, (sum: &mut [$t], w: $t, fc: &[$t]), (w),
                (v: fc), (s: sum = $add(s, $mul(w, v))), (s, w, v));
            kernel!($t, $lanes, $load, $store, $set, $add, $sub, $mul, trapezoid_add, (value: &mut [$t], dx: &[$t], y0: &[$t], y1: &[$t]), (),
                (d: dx, a: y0, b: y1), (s: value = $add(s, $mul($mul(d, $add(a, b)), $set(<$t as crate::Float>::HALF)))), (s, d, a, b));
            kernel!($t, $lanes, $load, $store, $set, $add, $sub, $mul, simpson_add, (sum: &mut [$t], y0: &[$t], y1: &[$t], y2: &[$t]), (),
                (a: y0, b: y1, c: y2), (s: sum = $add(s, $add($add(a, $mul($set(<$t as crate::Float>::from_u32(4)), b)), c))), (s, a, b, c));
        }
    };
}
kernels!(f64, 4, _mm256_loadu_pd, _mm256_storeu_pd, _mm256_set1_pd, _mm256_add_pd, _mm256_sub_pd, _mm256_mul_pd);
kernels!(f32, 8, _mm256_loadu_ps, _mm256_storeu_ps, _mm256_set1_ps, _mm256_add_ps, _mm256_sub_ps, _mm256_mul_ps);

# WebAssembly module and JavaScript wrapper

The WebAssembly module is a thin layer over `capi/` and forwards its computations to the C ABI.
The module is not published.

## Status

| Part | Content | Status |
|---|---|---|
| 1 | crate `wasm/` | done |
| 2 | JavaScript wrapper `wasm/js/` | planned |
| 3 | gate step under Node | planned |
| 4 | fixture replay under Node | planned |
| 5 | document and example | planned |

## Module ABI

The only import is `env.rm_quad_host(handle: u32, x: f64) -> f64`.
It evaluates the JavaScript function identified by handle. The f32 trampoline widens x to f64 and rounds the return to f32.
One instance runs on one thread; callbacks may call the module again. Results from an inner call remain until the outer call finishes.
Read buffers before another call overwrites them. Alloc is the only allocation; a Rust panic traps as `WebAssembly.RuntimeError`.
All pointers are offsets into the module's linear memory. Strings are static and NUL terminated.

The 21 exports below use T = f64, or f32 for names ending in `_f32`.
Computational calls return an i32 code, write error on every return, and write results only for code 0.
Code 100 means `unknown_routine`; invalid routines do not call the host.

| Name | Arguments | Result | Buffer written |
|---|---|---|---|
| `rm_quad_wasm_integrate` | routine, handle: u32; a, b: f64; pair, limit: u32; epsabs, epsrel: f64; max_evaluations: u32 | i32 | integral, error |
| `rm_quad_wasm_integrate_f32` | routine, handle: u32; a, b: f32; pair, limit: u32; epsabs, epsrel: f32; max_evaluations: u32 | i32 | integral, error |
| `rm_quad_wasm_gauss_legendre` | handle: u32; a, b: f64; n: u32 | i32 | scalar[0], error |
| `rm_quad_wasm_gauss_legendre_f32` | handle: u32; a, b: f32; n: u32 | i32 | scalar[0], error |
| `rm_quad_wasm_gauss_kronrod` | handle: u32; a, b: f64; pair: u32 | i32 | rule, error |
| `rm_quad_wasm_gauss_kronrod_f32` | handle: u32; a, b: f32; pair: u32 | i32 | rule, error |
| `rm_quad_wasm_sampled` | rule: u32; x, y: *const f64; n: u32; dx: f64 | i32 | scalar[0], error |
| `rm_quad_wasm_sampled_f32` | rule: u32; x, y: *const f32; n: u32; dx: f32 | i32 | scalar[0], error |
| `rm_quad_wasm_epsilon_limit` | terms: *const f64; n: u32 | i32 | scalar[0..2], error |
| `rm_quad_wasm_epsilon_limit_f32` | terms: *const f32; n: u32 | i32 | scalar[0..2], error |
| `rm_quad_wasm_alloc` | bytes: u32 | *mut u8 | none |
| `rm_quad_wasm_free` | ptr: *mut u8; bytes: u32 | void | none |
| `rm_quad_wasm_buffers` | none | *const RmQuadWasmBuffers<f64> | none |
| `rm_quad_wasm_buffers_f32` | none | *const RmQuadWasmBuffers<f32> | none |
| `rm_quad_wasm_defaults` | none | u32 max_evaluations | scalar[0..2] |
| `rm_quad_wasm_defaults_f32` | none | u32 max_evaluations | scalar[0..2] |
| `rm_quad_wasm_code_name` | code: i32 | *const c_char | none |
| `rm_quad_wasm_status_name` | status: i32 | *const c_char | none |
| `rm_quad_wasm_version` | none | *const c_char | none |
| `rm_quad_wasm_gauss_legendre_order` | index: u32 | u32 | none |
| `rm_quad_wasm_pair_points` | pair: u32 | u32 | none |

Routines: 0 qag, 1 qags, 2 qagi, 3 tanh_sinh, 4 exp_sinh, 5 sinh_sinh, 6 romberg, 7 adaptive_simpson.
Only qag uses pair; routines 0 through 2 use limit (50, 200 or 1000); sinh_sinh ignores a and b.
Sampled rules: 0 trapezoid(y, dx), 1 trapezoid_x(x, y), 2 simpson(y, dx).
Required input arrays must be aligned, readable for n elements, and disjoint from buffers; unused arrays are ignored.
Alloc uses alignment 8; bytes = 0 returns null. Free ignores null; other pointers require the original byte count.

| Field | f64 offset (bytes) | f32 offset (bytes) |
|---|---|---|
| integral | 0 | 0 |
| rule | 32 | 20 |
| scalar | 72 | 40 |
| error | 88 | 48 |
| total size | 208 | 156 |

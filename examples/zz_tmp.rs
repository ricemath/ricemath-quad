//! tmp
use ricemath_quad::cubature::*;
use ricemath_quad::Options;
fn main(){
 for rel in [1e-1,1e-2,1e-3]{
  let mut o=Options::<f64>::default(); o.epsabs=0.0; o.epsrel=rel; o.max_evaluations=4_000_000;
  let mut b=vec![CubBox::<f64>::new();60000];
  let r=cubature(|x:&[f64]| x.iter().map(|v|(-25.0*(v-0.5)*(v-0.5)).exp()).product(),&[0.0;5],&[1.0;5],&o,&mut b).unwrap();
  println!("{rel} {:?}", r);
 }
}

// use polynomial_ring::{Polynomial, polynomial};
mod keygen;
mod utils;
mod encrypt;
mod decrypt;

fn main() {
    // let cyclo_poly = polynomial![1,0,0,0,1];
    // let x = polynomial![2,3,1,4];
    // let y = polynomial![4,5,7,8];
    //
    // let result1 = helper_functions::add_poly(&x, &y, 9);
    // let result2 = helper_functions::multiply_poly(&x, &y, &cyclo_poly, 9);
    //
    // println!("{result1:?}\n{result2:?}")
    let keys = keygen::keygen_string(&utils::Parameters::default());
    println!("{keys:?}");
}

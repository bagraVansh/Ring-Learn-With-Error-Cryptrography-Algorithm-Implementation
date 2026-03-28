use std::collections::HashMap;
use crate::utils::*;
use polynomial_ring::Polynomial;

pub fn key_gen(params: &Parameters) -> ([Polynomial<i32>; 2], Polynomial<i32>){
    let (n, q, t, f, sigma) = (params.n, params.q, params.t, &params.f, params.sigma);

    let secret_key = ternary_poly(n);
    let a = uniform_poly(q, n);
    let e = ternary_poly(n);

    let b = add_poly(&multiply_poly(&a, &secret_key, f, q), &e, q);

    ([b, a], secret_key)
}

pub fn keygen_string(params: &Parameters) -> HashMap<String, String>{
    let (pk, sk) = key_gen(params);

    let mut pk_coeffs: Vec<i32> = Vec::with_capacity(2 * params.n);
    pk_coeffs.extend(pk[0].coeffs());
    pk_coeffs.extend(pk[1].coeffs());

    // Store public/secret keys in a HashMap
    let mut keys: HashMap<String, String> = HashMap::new();
    keys.insert(String::from("secret"), compress(&sk.coeffs().to_vec()));
    keys.insert(String::from("public"), compress(&pk_coeffs));
    keys
}
use polynomial_ring::Polynomial;
use rand_distr::{Uniform, Normal, Distribution};
use rand::rng;
use base64::{engine::general_purpose, Engine as _};
use bincode;
pub struct Parameters{
    pub n: usize,
    pub q: i32,
    pub t: i32,
    pub f: Polynomial<i32>,
    pub sigma: f32
}

impl Default for Parameters{
    fn default()-> Self{
        let n = 1024;
        let mut coff = vec![0; n+1];
        coff[0] = 1;
        coff[n] = 1;
        Parameters{
            n: 1024,
            q: 12289,
            t: 2,
            f: Polynomial::new(coff),
            sigma: 8.0
        }
    }
}

pub fn reduce_coefficient(a: Polynomial<i32>, modulus: i32) -> Polynomial<i32>{
    let new_coefficient: Vec<i32> = a.coeffs()
        .iter()
        .map(|&i| ((i % modulus) + modulus ) % modulus)
        .collect();

    Polynomial::new(new_coefficient)
}
pub fn add_poly(a: &Polynomial<i32>, b: &Polynomial<i32>, modulus: i32) -> Polynomial<i32>{
    let result = reduce_coefficient(a+b, modulus);

    result
}

pub fn reduce_poly(a: Polynomial<i32>, cyclotomic_poly: &Polynomial<i32>) -> Polynomial<i32>{
    let result = a % cyclotomic_poly;

    result
}

pub fn multiply_poly(a: &Polynomial<i32>, b: &Polynomial<i32>, cyclotomic_poly: &Polynomial<i32>, modulus: i32) -> Polynomial<i32>{
    let result = reduce_coefficient(reduce_poly(a*b, cyclotomic_poly), modulus);

    result
}

pub fn ternary_poly(size: usize) -> Polynomial<i32>{
    let mut rng = rng();

    let uniform_distribution = Uniform::new(-1,2).unwrap();
    let mut coefficient = vec![0; size];

    for i in 0..size{
        coefficient[i] = uniform_distribution.sample(&mut rng);
    }
    Polynomial::new(coefficient)
}

pub fn binary_poly(size: usize) -> Polynomial<i32>{
    let mut rng = rng();

    let uniform_distribution = Uniform::new(0,2).unwrap();
    let mut coefficient = vec![0; size];

    for i in 0..size{
        coefficient[i] = uniform_distribution.sample(&mut rng);
    }
    Polynomial::new(coefficient)
}

pub fn uniform_poly(range: i32, size: usize) -> Polynomial<i32>{
    let mut rng = rng();

    let uniform_distribution = Uniform::new(0,range).unwrap();
    let mut coefficient = vec![0; size];

    for i in 0..size{
        coefficient[i] = uniform_distribution.sample(&mut rng);
    }
    Polynomial::new(coefficient)
}

pub fn normal_poly(size: usize, sigma: f32) -> Polynomial<i32>{
    let mut rng = rng();

    let normal_distribution = Normal::new(0.0f64, sigma as f64).unwrap();
    let mut coefficient = vec![0; size];

    for i in 0..size{
        coefficient[i] = normal_distribution.sample(& mut rng).round() as i32;
    }

    Polynomial::new(coefficient)

}

pub fn compress(data: &Vec<i32>) -> String {
    let serialized_data = bincode::serialize(data).expect("Failed to serialize data");
    general_purpose::STANDARD.encode(&serialized_data)
}
pub fn decode(base64_str: &str) -> Vec<i64> {
    let decoded_bytes = general_purpose::STANDARD.decode(base64_str).expect("Failed to decode base64 string");
    bincode::deserialize(&decoded_bytes).expect("Failed to deserialize data")
}
use ark_ed_on_bls12_381::Fr;
use ark_ff::Field;
use double_trouble::data::puzzle_data;
use double_trouble::inner_product_argument::utils::challenge;
use double_trouble::verify;
use double_trouble::PUZZLE_DESCRIPTION;
use prompt::{puzzle, welcome};

fn main() {
    welcome();
    puzzle(PUZZLE_DESCRIPTION);
    let (ck, [instance_and_proof_1, instance_and_proof_2]) = puzzle_data();
    let (instance1, proof1) = instance_and_proof_1;
    let (instance2, proof2) = instance_and_proof_2;
    assert!(verify(&ck, &instance1, &proof1));
    assert!(verify(&ck, &instance2, &proof2));
    
    let s1 = &proof1.response.s;
    let s2 = &proof2.response.s;
    let gamma1 = challenge(&ck, &instance1, &proof1.commitment);
    let gamma2 = challenge(&ck, &instance2, &proof2.commitment);
    
    // Compute differences
    let s_diff: Vec<Fr> = s2.iter().zip(s1.iter())
        .map(|(s2_i, s1_i)| *s2_i - *s1_i)
        .collect();
    
    // Since r2 = 2 * r1, we have: s2 - s1 = (2 * γ2 - γ1) * r1
    // Therefore: r1 = (s2 - s1) / (2 * γ2 - γ1)
    let denominator = Fr::from(2u64) * gamma2 - gamma1;
    let denominator_inv = denominator.inverse().unwrap();
    let r1: Vec<Fr> = s_diff.iter()
        .map(|s_diff_i| *s_diff_i * denominator_inv)
        .collect();
    
    // Compute secret vector: a = s1 - γ1 * r1
    let a: Vec<Fr> = s1.iter().zip(r1.iter())
        .map(|(s1_i, r1_i)| *s1_i - gamma1 * *r1_i)
        .collect();
    
    // Find randomness α using response values
    // From protocol: u1 = α + γ1 * ρ1, u2 = α + γ2 * ρ2
    // Assuming ρ2 = 2 * ρ1: ρ1 = (u2 - u1) / (2 * γ2 - γ1)
    let u_diff = proof2.response.u - proof1.response.u;
    let rho1 = u_diff * denominator_inv;
    let alpha = proof1.response.u - gamma1 * rho1;

    let (a, comm_a_rand): (Vec<Fr>, Fr) = {
        // Extract response vectors and challenges
        (a, alpha)
    };
    assert_eq!(
        ck.commit_with_explicit_randomness(&a, comm_a_rand),
        instance1.comm_a
    );
    assert_eq!(
        ck.commit_with_explicit_randomness(&a, comm_a_rand),
        instance2.comm_a
    );

    println!("Successfully verified the double trouble attack! ✅");
}
use ark_ed_on_bls12_381::Fr;
use ark_ff::{Zero, One};
use ark_ec::{AffineCurve, ProjectiveCurve};
use std::ops::Neg;
use double_trouble::data::puzzle_data;

fn main() {
    let (ck, [instance_and_proof_1, instance_and_proof_2]) = puzzle_data();
    let (instance1, proof1) = instance_and_proof_1;
    let (instance2, proof2) = instance_and_proof_2;

    println!("=== DETAILED ANALYSIS ===");
    
    // Check if the vectors are actually identical
    println!("Vectors b are identical: {}", instance1.b == instance2.b);
    
    // Check if the proofs are identical
    println!("Proofs are identical: {}", proof1.response.s == proof2.response.s);
    println!("Proof u values are identical: {}", proof1.response.u == proof2.response.u);
    println!("Proof t values are identical: {}", proof1.response.t == proof2.response.t);
    
    // Check if the commitments in the proofs are identical
    println!("Proof commitments are identical: {}", 
        proof1.commitment.comm_r == proof2.commitment.comm_r &&
        proof1.commitment.comm_1 == proof2.commitment.comm_1 &&
        proof1.commitment.comm_2 == proof2.commitment.comm_2
    );
    
    // Detailed analysis of C_r commitments
    println!("\n=== C_r COMMITMENT ANALYSIS ===");
    println!("C_r from proof 1: {:?}", proof1.commitment.comm_r);
    println!("C_r from proof 2: {:?}", proof2.commitment.comm_r);
    println!("C_r commitments are identical: {}", proof1.commitment.comm_r == proof2.commitment.comm_r);

    // Check if C_r1 is a scalar multiple of C_r2
    println!("\n=== C_r SCALAR MULTIPLE ANALYSIS ===");
    
    // We can't directly compute discrete log, but we can check if they're in the same subgroup
    // and look for patterns that might indicate a scalar relationship
    
    // Check if either commitment is the identity element (point at infinity)
    use ark_ed_on_bls12_381::EdwardsAffine;
    let identity = EdwardsAffine::zero();
    println!("C_r1 is identity: {}", proof1.commitment.comm_r == identity);
    println!("C_r2 is identity: {}", proof2.commitment.comm_r == identity);
    
    // Check if they're the same point (already checked above, but let's be explicit)
    if proof1.commitment.comm_r == proof2.commitment.comm_r {
        println!("C_r1 = C_r2 (scalar multiple with factor 1)");
    } else {
        // Try to detect if one is a scalar multiple of the other
        // We can't compute the discrete log directly, but we can check some properties
        
        // Check if they're both valid points on the curve
        println!("C_r1 is valid point: {}", proof1.commitment.comm_r.is_on_curve());
        println!("C_r2 is valid point: {}", proof2.commitment.comm_r.is_on_curve());
        
        // Check if they're in the same subgroup (both should be)
        println!("C_r1 is in prime subgroup: {}", proof1.commitment.comm_r.is_in_correct_subgroup_assuming_on_curve());
        println!("C_r2 is in prime subgroup: {}", proof2.commitment.comm_r.is_in_correct_subgroup_assuming_on_curve());
        
        // Try to find a scalar k such that C_r1 = k * C_r2
        // We'll try small scalar values first
        println!("\nTrying to find scalar relationship C_r1 = k * C_r2:");
        let mut found_relationship = false;
        
        for k in 1..=10 {
            let k_scalar = Fr::from(k as u64);
            let k_times_cr2 = proof2.commitment.comm_r.mul(k_scalar);
            if k_times_cr2.into_affine() == proof1.commitment.comm_r {
                println!("FOUND: C_r1 = {} * C_r2", k);
                found_relationship = true;
                break;
            }
        }
        
        if !found_relationship {
            println!("No simple scalar relationship found for k in 1..10");
            
            // Try negative values
            for k in 1..=10 {
                let neg_k = -Fr::from(k as u64);
                let k_times_cr2 = proof2.commitment.comm_r.mul(neg_k);
                if k_times_cr2.into_affine() == proof1.commitment.comm_r {
                    println!("FOUND: C_r1 = -{} * C_r2", k);
                    found_relationship = true;
                    break;
                }
            }
        }
        
        if !found_relationship {
            println!("No simple scalar relationship found for k in -10..-1");
            println!("The random vectors r1 and r2 appear to be independent");
        }
        
        // Also try the reverse: C_r2 = k * C_r1
        if !found_relationship {
            println!("\nTrying to find scalar relationship C_r2 = k * C_r1:");
            for k in 1..=10 {
                let k_scalar = Fr::from(k as u64);
                let k_times_cr1 = proof1.commitment.comm_r.mul(k_scalar);
                if k_times_cr1.into_affine() == proof2.commitment.comm_r {
                    println!("FOUND: C_r2 = {} * C_r1", k);
                    found_relationship = true;
                    break;
                }
            }
        }
    }
    
    
    if proof1.commitment.comm_r != proof2.commitment.comm_r {
        println!("C_r commitments are DIFFERENT - this is expected since they commit to different random vectors r1 and r2");
        
        // Check if they differ by a scalar multiple (which would be suspicious)
        // If C_r1 = C_r2 * k for some scalar k, then r1 = k * r2
        // This would mean the random vectors are linearly dependent
        println!("Analyzing relationship between C_r commitments...");
        
        // We can't directly check scalar multiplication without knowing the discrete log
        // But we can check if they're in the same subgroup and have different coordinates
        println!("C_r1 x-coordinate: {:?}", proof1.commitment.comm_r.x);
        println!("C_r2 x-coordinate: {:?}", proof2.commitment.comm_r.x);
        println!("C_r1 y-coordinate: {:?}", proof1.commitment.comm_r.y);
        println!("C_r2 y-coordinate: {:?}", proof2.commitment.comm_r.y);
        
        // Check if they're the same point (shouldn't be)
        if proof1.commitment.comm_r.x == proof2.commitment.comm_r.x && 
           proof1.commitment.comm_r.y == proof2.commitment.comm_r.y {
            println!("WARNING: C_r commitments are identical! This would be very suspicious.");
        } else {
            println!("C_r commitments are different as expected for independent random vectors.");
        }
    } else {
        println!("WARNING: C_r commitments are identical! This suggests r1 = r2, which would be suspicious.");
    }
    
    // Analysis of C_1 commitments (commitments to inner products)
    println!("\n=== C_1 COMMITMENT ANALYSIS ===");
    println!("C_1 from proof 1: {:?}", proof1.commitment.comm_1);
    println!("C_1 from proof 2: {:?}", proof2.commitment.comm_1);
    println!("C_1 commitments are identical: {}", proof1.commitment.comm_1 == proof2.commitment.comm_1);
    
    if proof1.commitment.comm_1 == proof2.commitment.comm_1 {
        println!("C_1 commitments are IDENTICAL - this means both proofs commit to the same inner product <a,b>");
        println!("This is expected since both proofs use the same vector a and same vector b");
    } else {
        println!("C_1 commitments are DIFFERENT - this would be unexpected since both should commit to <a,b>");
    }
    
    // Analysis of C_2 commitments (commitments to <r,b>)
    println!("\n=== C_2 COMMITMENT ANALYSIS ===");
    println!("C_2 from proof 1: {:?}", proof1.commitment.comm_2);
    println!("C_2 from proof 2: {:?}", proof2.commitment.comm_2);
    println!("C_2 commitments are identical: {}", proof1.commitment.comm_2 == proof2.commitment.comm_2);
    
    if proof1.commitment.comm_2 != proof2.commitment.comm_2 {
        println!("C_2 commitments are DIFFERENT - this is expected since they commit to <r1,b> and <r2,b> with different r vectors");
    } else {
        println!("WARNING: C_2 commitments are identical! This would suggest <r1,b> = <r2,b>, which could be suspicious.");
    }
    
    // Analyze the response vectors s
    println!("\n=== RESPONSE VECTOR ANALYSIS ===");
    println!("Proof 1 response s: {:?}", proof1.response.s);
    println!("Proof 2 response s: {:?}", proof2.response.s);
    
    // Check if s vectors are different
    if proof1.response.s != proof2.response.s {
        println!("Response vectors s are different!");
        
        // Check if they differ by a constant
        let mut constant_diff = true;
        let mut diff_ratio = None;
        
        for i in 0..proof1.response.s.len() {
            if proof1.response.s[i] != Fr::zero() {
                let ratio = proof2.response.s[i] / proof1.response.s[i];
                if let Some(prev_ratio) = diff_ratio {
                    if ratio != prev_ratio {
                        constant_diff = false;
                        break;
                    }
                } else {
                    diff_ratio = Some(ratio);
                }
            } else if proof2.response.s[i] != Fr::zero() {
                constant_diff = false;
                break;
            }
        }
        
        if constant_diff {
            println!("Response vectors differ by a constant factor: {:?}", diff_ratio);
        } else {
            println!("Response vectors have complex relationship");
        }
    } else {
        println!("Response vectors s are identical!");
    }
    
    // Check the relationship between s and the original vectors
    println!("\n=== RELATIONSHIP ANALYSIS ===");
    
    // From the protocol: s = a + γr
    // So if we have two proofs with same a but different r, we can solve for a
    // s1 = a + γ1 * r1
    // s2 = a + γ2 * r2
    // s1 - s2 = γ1 * r1 - γ2 * r2
    
    // Let's check if we can extract information about the challenge values
    println!("Challenge from proof 1: {:?}", 
        double_trouble::inner_product_argument::utils::challenge(&ck, &instance1, &proof1.commitment));
    println!("Challenge from proof 2: {:?}", 
        double_trouble::inner_product_argument::utils::challenge(&ck, &instance2, &proof2.commitment));
    
    // Check if challenges are different
    let challenge1 = double_trouble::inner_product_argument::utils::challenge(&ck, &instance1, &proof1.commitment);
    let challenge2 = double_trouble::inner_product_argument::utils::challenge(&ck, &instance2, &proof2.commitment);
    println!("Challenges are different: {}", challenge1 != challenge2);
    
    if challenge1 != challenge2 {
        println!("Challenge 1: {:?}", challenge1);
        println!("Challenge 2: {:?}", challenge2);
        println!("Challenge ratio: {:?}", challenge2 / challenge1);
    }
    
    // Now let's try to understand the structure
    // If both proofs use the same vector b, then the challenge should be the same
    // But if they use different b vectors, the challenges should be different
    println!("\n=== VECTOR B ANALYSIS ===");
    println!("Instance 1 b vector: {:?}", instance1.b);
    println!("Instance 2 b vector: {:?}", instance2.b);
    
    // Check if the b vectors are actually different
    let mut different_positions = Vec::new();
    for i in 0..instance1.b.len() {
        if instance1.b[i] != instance2.b[i] {
            different_positions.push(i);
        }
    }
    
    if different_positions.is_empty() {
        println!("WARNING: Both instances use the SAME vector b! This is unexpected for the challenge.");
        println!("This suggests both proofs were generated with the same public vector b.");
    } else {
        println!("Vectors differ at positions: {:?}", different_positions);
        for &pos in &different_positions {
            println!("  Position {}: b1 = {:?}, b2 = {:?}", pos, instance1.b[pos], instance2.b[pos]);
        }
    }
}

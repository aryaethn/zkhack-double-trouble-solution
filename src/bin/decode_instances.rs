use ark_ed_on_bls12_381::Fr;
use ark_ff::{Field, Zero, One};
use double_trouble::data::puzzle_data;

fn main() {
    let (ck, [instance_and_proof_1, instance_and_proof_2]) = puzzle_data();
    let (instance1, proof1) = instance_and_proof_1;
    let (instance2, proof2) = instance_and_proof_2;

    println!("=== COMMIT KEY ===");
    println!("Number of generators: {}", ck.generators.len());
    println!("Hiding generator: {:?}", ck.hiding_generator);
    
    println!("\n=== INSTANCE 1 ===");
    println!("Commitment C_a: {:?}", instance1.comm_a);
    println!("Public vector b length: {}", instance1.b.len());
    println!("Public vector b: {:?}", instance1.b);
    
    println!("\n=== INSTANCE 2 ===");
    println!("Commitment C_a: {:?}", instance2.comm_a);
    println!("Public vector b length: {}", instance2.b.len());
    println!("Public vector b: {:?}", instance2.b);
    
    // Check if both instances have the same commitment (they should)
    println!("\n=== VERIFICATION ===");
    println!("Both instances have same C_a: {}", instance1.comm_a == instance2.comm_a);
    
    // Check if the vectors b are different
    println!("Vectors b are different: {}", instance1.b != instance2.b);
    
    // Check if vectors have same length
    println!("Both vectors b have same length: {}", instance1.b.len() == instance2.b.len());
    
    // Show some properties of the vectors
    if instance1.b.len() == instance2.b.len() {
        let n = instance1.b.len();
        println!("\n=== VECTOR ANALYSIS ===");
        println!("Vector length: {}", n);
        
        // Check if any elements are zero
        let b1_zeros = instance1.b.iter().filter(|&&x| x == Fr::zero()).count();
        let b2_zeros = instance2.b.iter().filter(|&&x| x == Fr::zero()).count();
        println!("Instance 1 - zero elements: {}", b1_zeros);
        println!("Instance 2 - zero elements: {}", b2_zeros);
        
        // Check if any elements are one
        let b1_ones = instance1.b.iter().filter(|&&x| x == Fr::one()).count();
        let b2_ones = instance2.b.iter().filter(|&&x| x == Fr::one()).count();
        println!("Instance 1 - one elements: {}", b1_ones);
        println!("Instance 2 - one elements: {}", b2_ones);
        
        // Check if vectors are linearly independent (simplified check)
        let mut independent = true;
        for i in 0..n {
            if instance1.b[i] != Fr::zero() && instance2.b[i] != Fr::zero() {
                let ratio = instance2.b[i] / instance1.b[i];
                let mut all_same_ratio = true;
                for j in 0..n {
                    if instance1.b[j] != Fr::zero() {
                        if (instance2.b[j] / instance1.b[j]) != ratio {
                            all_same_ratio = false;
                            break;
                        }
                    } else if instance2.b[j] != Fr::zero() {
                        all_same_ratio = false;
                        break;
                    }
                }
                if all_same_ratio {
                    independent = false;
                    println!("Vectors appear to be linearly dependent (ratio: {})", ratio);
                    break;
                }
            }
        }
        if independent {
            println!("Vectors appear to be linearly independent");
        }
    }
    
    println!("\n=== PROOF ANALYSIS ===");
    println!("Proof 1 response s length: {}", proof1.response.s.len());
    println!("Proof 2 response s length: {}", proof2.response.s.len());
    println!("Proof 1 response u: {:?}", proof1.response.u);
    println!("Proof 2 response u: {:?}", proof2.response.u);
    println!("Proof 1 response t: {:?}", proof1.response.t);
    println!("Proof 2 response t: {:?}", proof2.response.t);
}

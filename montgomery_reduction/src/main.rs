/// Kyber prime modulus
const KYBER_Q: i16 = 3329;

/// Inverse of Q modulo 2^16
const QINV: i16 = -3327;

/// Montgomery reduction: reduces a 32-bit value to a 16-bit value modulo Q.
///
/// Computes `a * R^(-1) mod Q` where R = 2^16.
/// The result is in the range [-Q/2, Q/2].
///
/// # Arguments
/// * `a` - Input value in the range that doesn't cause overflow
///
/// # Returns
/// Reduced value in range [-Q/2, Q/2]
#[inline]
pub fn montgomery_reduce(a: i32) -> i16 {
    // Multiply by QINV and cast to i16 (keeps low 16 bits)
    let t = a.wrapping_mul(i32::from(QINV)) as i16;
    
    // Compute (a - t * KYBER_Q) >> 16
    // This is the Montgomery reduction formula
    let result = a.wrapping_sub(i32::from(t).wrapping_mul(i32::from(KYBER_Q)));
    
    // Arithmetic right shift by 16 bits
    (result >> 16) as i16
}

fn main() {
    println!("Montgomery Reduction Demo");
    println!("=========================\n");
    
    // Test with various input values
    let test_values = [
        0,
        1000,
        10000,
        100000,
        500000,
        1000000,
        -50000,
        i32::from(KYBER_Q) * 100,
    ];
    
    println!("Input      | Output | In Range?");
    println!("-----------|--------|----------");
    
    for &input in &test_values {
        let result = montgomery_reduce(input);
        let in_range = result.abs() <= KYBER_Q / 2;
        println!("{:10} | {:6} | {}", input, result, in_range);
    }
    
    println!("\nConstants:");
    println!("KYBER_Q = {}", KYBER_Q);
    println!("QINV = {}", QINV);
    println!("Valid output range: [{}, {}]", -KYBER_Q/2, KYBER_Q/2);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_montgomery_reduce_basic() {
        // Test with some known values
        let result = montgomery_reduce(100000);
        assert!(result.abs() <= KYBER_Q / 2);
    }

    #[test]
    fn test_montgomery_reduce_zero() {
        assert_eq!(montgomery_reduce(0), 0);
    }

    #[test]
    fn test_montgomery_reduce_identity() {
        // R mod Q where R = 2^16
        let r_mod_q = (65536 % i32::from(KYBER_Q)) as i32;
        let result = montgomery_reduce(r_mod_q);
        // Should reduce to something in valid range
        assert!(result.abs() <= KYBER_Q / 2);
    }
}
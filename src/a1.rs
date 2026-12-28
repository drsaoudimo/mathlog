//! Exact, immutable A1 reference data and a small audit engine.
//!
//! This module verifies selected algebraic facts with checked i128 arithmetic.
//! It does not claim to verify kernel, lattice, spectral or performance claims;
//! those remain separate audit stages.

pub const A1_ROWS: usize = 19;
pub const A1_COLS: usize = 6;

/// The source matrix is fixed. Do not edit these values without a new,
/// explicitly reviewed reference version and a new SHA-256 manifest.
pub const A1: [[u16; A1_COLS]; A1_ROWS] = [
    [7, 286, 200, 176, 120, 165],
    [206, 75, 129, 109, 123, 111],
    [43, 52, 99, 128, 111, 110],
    [98, 135, 112, 78, 118, 64],
    [77, 227, 93, 88, 69, 60],
    [34, 30, 73, 54, 45, 83],
    [182, 88, 75, 85, 54, 53],
    [89, 59, 37, 35, 38, 29],
    [18, 45, 60, 49, 62, 55],
    [78, 96, 29, 22, 24, 13],
    [14, 11, 11, 18, 12, 12],
    [30, 52, 52, 44, 28, 28],
    [20, 56, 40, 31, 50, 40],
    [46, 42, 29, 19, 36, 25],
    [22, 17, 19, 26, 30, 20],
    [15, 21, 11, 8, 8, 19],
    [5, 8, 8, 11, 11, 8],
    [3, 9, 5, 4, 7, 3],
    [6, 3, 5, 4, 5, 6],
];

pub const GRAM_TRACE: i128 = 661_098;
pub const GRAM_DETERMINANT: i128 = 2_791_565_409_721_962_556_837_460;
pub const CHARACTERISTIC_POLYNOMIAL: [i128; 7] = [
    1,
    -661_098,
    54_256_837_231,
    -1_199_302_766_307_317,
    5_371_625_075_593_074_358,
    -7_367_101_492_493_774_899_610,
    2_791_565_409_721_962_556_837_460,
];

pub const GRAM: [[i128; A1_COLS]; A1_COLS] = [
    [112_867, 86_522, 77_651, 70_478, 70_106, 60_464],
    [86_522, 191_854, 131_672, 116_921, 101_092, 101_809],
    [77_651, 131_672, 110_261, 99_030, 89_084, 90_352],
    [70_478, 116_921, 99_030, 91_795, 80_622, 82_433],
    [70_106, 101_092, 89_084, 80_622, 77_223, 73_495],
    [60_464, 101_809, 90_352, 82_433, 73_495, 77_098],
];

pub fn compute_gram() -> [[i128; A1_COLS]; A1_COLS] {
    let mut gram = [[0_i128; A1_COLS]; A1_COLS];
    for left in 0..A1_COLS {
        for right in 0..A1_COLS {
            let mut sum = 0_i128;
            for row in 0..A1_ROWS {
                sum += i128::from(A1[row][left]) * i128::from(A1[row][right]);
            }
            gram[left][right] = sum;
        }
    }
    gram
}

pub fn gram_trace() -> i128 {
    (0..A1_COLS).map(|index| GRAM[index][index]).sum()
}

/// Exact determinant for matrices whose Hadamard bound fits the CRT modulus.
///
/// Bareiss intermediates for the A1 Gram matrix exceed i128 even though the
/// final determinant fits. We therefore evaluate the determinant modulo four
/// primes and reconstruct it with CRT. The Hadamard bound is checked first;
/// unsupported larger matrices return an error instead of a wrapped result.
pub fn determinant(matrix: &[Vec<i128>]) -> Result<i128, String> {
    const MODULI: [i128; 4] = [1_000_000_007, 1_000_000_009, 998_244_353, 999_999_937];
    let n = matrix.len();
    if n == 0 || matrix.iter().any(|row| row.len() != n) {
        return Err("determinant requires a non-empty square matrix".to_string());
    }

    let modulus_product = MODULI.iter().try_fold(1_i128, |product, modulus| {
        product.checked_mul(*modulus)
    }).ok_or_else(|| "CRT modulus overflow".to_string())?;
    let bound = hadamard_bound(matrix);
    // A factor of four gives conservative room for floating-point rounding
    // in this bound check; the determinant itself never uses floating point.
    if !bound.is_finite() || bound >= (modulus_product as f64) / 4.0 {
        return Err("determinant exceeds the supported exact CRT range".to_string());
    }

    let residues = MODULI
        .iter()
        .map(|modulus| determinant_mod(matrix, *modulus))
        .collect::<Result<Vec<_>, _>>()?;
    let mut value = 0_i128;
    let mut modulus = 1_i128;
    for (prime, residue) in MODULI.iter().zip(residues) {
        let current = value.rem_euclid(*prime);
        let correction = (residue - current).rem_euclid(*prime);
        let inverse = mod_inverse(modulus.rem_euclid(*prime), *prime)
            .ok_or_else(|| "CRT modulus is not coprime".to_string())?;
        let factor = correction
            .checked_mul(inverse)
            .map(|item| item.rem_euclid(*prime))
            .ok_or_else(|| "integer overflow in CRT".to_string())?;
        value = value
            .checked_add(modulus.checked_mul(factor).ok_or_else(|| {
                "integer overflow in CRT reconstruction".to_string()
            })?)
            .ok_or_else(|| "integer overflow in CRT reconstruction".to_string())?;
        modulus = modulus
            .checked_mul(*prime)
            .ok_or_else(|| "integer overflow in CRT modulus".to_string())?;
        value = value.rem_euclid(modulus);
    }
    debug_assert_eq!(modulus, modulus_product);
    // Convert the non-negative CRT representative to a signed determinant.
    if value > modulus / 2 {
        value.checked_sub(modulus)
    } else {
        Some(value)
    }
    .ok_or_else(|| "integer overflow in signed determinant".to_string())
}

fn hadamard_bound(matrix: &[Vec<i128>]) -> f64 {
    matrix.iter().fold(1.0_f64, |bound, row| {
        let squared_norm = row.iter().fold(0.0_f64, |sum, value| {
            let value = *value as f64;
            sum + value * value
        });
        bound * squared_norm.sqrt()
    })
}

fn determinant_mod(matrix: &[Vec<i128>], modulus: i128) -> Result<i128, String> {
    let n = matrix.len();
    let mut a = matrix
        .iter()
        .map(|row| row.iter().map(|value| value.rem_euclid(modulus)).collect::<Vec<_>>())
        .collect::<Vec<_>>();
    let mut determinant = 1_i128;
    for column in 0..n {
        let Some(pivot) = (column..n).find(|row| a[*row][column] != 0) else {
            return Ok(0);
        };
        if pivot != column {
            a.swap(column, pivot);
            determinant = (-determinant).rem_euclid(modulus);
        }
        let pivot_value = a[column][column];
        determinant = determinant
            .checked_mul(pivot_value)
            .map(|value| value.rem_euclid(modulus))
            .ok_or_else(|| "integer overflow in modular determinant".to_string())?;
        let inverse = mod_inverse(pivot_value, modulus)
            .ok_or_else(|| "modular inverse does not exist".to_string())?;
        for row in column + 1..n {
            let factor = a[row][column]
                .checked_mul(inverse)
                .map(|value| value.rem_euclid(modulus))
                .ok_or_else(|| "integer overflow in modular determinant".to_string())?;
            for j in column + 1..n {
                let product = factor
                    .checked_mul(a[column][j])
                    .map(|value| value.rem_euclid(modulus))
                    .ok_or_else(|| "integer overflow in modular determinant".to_string())?;
                a[row][j] = (a[row][j] - product).rem_euclid(modulus);
            }
        }
    }
    Ok(determinant.rem_euclid(modulus))
}

fn mod_inverse(value: i128, modulus: i128) -> Option<i128> {
    // All CRT moduli are prime; Fermat inversion avoids a general BigInt
    // dependency while remaining exact for these small residues.
    let base = value.rem_euclid(modulus);
    if base == 0 {
        return None;
    }
    let inverse = mod_pow(base, modulus - 2, modulus)?;
    if inverse == 0 { None } else { Some(inverse) }
}

fn mod_pow(mut base: i128, mut exponent: i128, modulus: i128) -> Option<i128> {
    if modulus <= 1 || (base == 0 && exponent == 0) {
        return None;
    }
    let mut result = 1_i128;
    base = base.rem_euclid(modulus);
    while exponent > 0 {
        if exponent & 1 == 1 {
            result = result.checked_mul(base)?.rem_euclid(modulus);
        }
        base = base.checked_mul(base)?.rem_euclid(modulus);
        exponent >>= 1;
    }
    Some(result)
}

pub fn gram_determinant() -> Result<i128, String> {
    let matrix = GRAM.iter().map(|row| row.to_vec()).collect::<Vec<_>>();
    determinant(&matrix)
}

/// Faddeev–LeVerrier characteristic polynomial, using exact checked i128
/// matrix arithmetic. The result is ordered from lambda^6 to the constant.
pub fn characteristic_polynomial() -> Result<[i128; 7], String> {
    let gram = compute_gram();
    let mut b = identity();
    let mut coefficients = Vec::with_capacity(A1_COLS + 1);
    coefficients.push(1_i128);

    for k in 1..=A1_COLS {
        let gb = mat_mul(&gram, &b)?;
        let trace = mat_trace(&gb);
        if trace % k as i128 != 0 {
            return Err("non-integral characteristic coefficient".to_string());
        }
        let coefficient = trace
            .checked_div(k as i128)
            .and_then(|value| value.checked_neg())
            .ok_or_else(|| "integer overflow in characteristic polynomial".to_string())?;
        coefficients.push(coefficient);
        let mut next = gb;
        for index in 0..A1_COLS {
            next[index][index] = next[index][index]
                .checked_add(coefficient)
                .ok_or_else(|| "integer overflow in characteristic polynomial".to_string())?;
        }
        b = next;
    }

    coefficients
        .try_into()
        .map_err(|_| "internal characteristic polynomial size error".to_string())
}

pub fn verify() -> Result<(), String> {
    if compute_gram() != GRAM {
        return Err("A1 Gram matrix does not match the reference".to_string());
    }
    if gram_trace() != GRAM_TRACE {
        return Err("A1 Gram trace does not match the reference".to_string());
    }
    let determinant = gram_determinant()?;
    if determinant != GRAM_DETERMINANT {
        return Err("A1 Gram determinant does not match the reference".to_string());
    }
    // A nonzero 6x6 Gram determinant proves that the six columns are
    // independent; rank(A1) = 6 and nullity(A1) = 19 - 6 = 13.
    if determinant == 0 {
        return Err("A1 rank audit requires a nonzero Gram determinant".to_string());
    }
    if characteristic_polynomial()? != CHARACTERISTIC_POLYNOMIAL {
        return Err("A1 characteristic polynomial does not match the reference".to_string());
    }
    Ok(())
}

/// Rank is proved from the nonzero Gram determinant, not merely copied from
/// the specification. Nullity follows from rank-nullity for the 19-row matrix.
pub fn rank() -> Result<usize, String> {
    if gram_determinant()? == 0 {
        Err("A1 columns are linearly dependent".to_string())
    } else {
        Ok(A1_COLS)
    }
}

pub fn nullity() -> Result<usize, String> {
    Ok(A1_ROWS - rank()?)
}

fn identity() -> [[i128; A1_COLS]; A1_COLS] {
    let mut result = [[0_i128; A1_COLS]; A1_COLS];
    for index in 0..A1_COLS {
        result[index][index] = 1;
    }
    result
}

fn mat_mul(
    left: &[[i128; A1_COLS]; A1_COLS],
    right: &[[i128; A1_COLS]; A1_COLS],
) -> Result<[[i128; A1_COLS]; A1_COLS], String> {
    let mut result = [[0_i128; A1_COLS]; A1_COLS];
    for i in 0..A1_COLS {
        for j in 0..A1_COLS {
            for k in 0..A1_COLS {
                result[i][j] = result[i][j]
                    .checked_add(
                        left[i][k]
                            .checked_mul(right[k][j])
                            .ok_or_else(|| "integer overflow in matrix product".to_string())?,
                    )
                    .ok_or_else(|| "integer overflow in matrix product".to_string())?;
            }
        }
    }
    Ok(result)
}

fn mat_trace(matrix: &[[i128; A1_COLS]; A1_COLS]) -> i128 {
    (0..A1_COLS).map(|index| matrix[index][index]).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verifies_exact_reference_facts() {
        verify().unwrap();
        assert_eq!(rank().unwrap(), 6);
        assert_eq!(nullity().unwrap(), 13);
        assert_eq!(gram_trace(), 661_098);
    }

    #[test]
    fn computes_gram_from_source_matrix() {
        assert_eq!(compute_gram(), GRAM);
    }

    #[test]
    fn characteristic_polynomial_has_expected_coefficients() {
        assert_eq!(characteristic_polynomial().unwrap(), CHARACTERISTIC_POLYNOMIAL);
    }
}

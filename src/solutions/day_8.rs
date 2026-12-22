use super::*;

const ASCII_OFFSET: u32 = b'0' as u32 * 1111;
const BIG: f64 = 100_000_000_000_000.0;

const SEQF: f32x16 = {
    let mut arr = [0.0; _];
    const_iter! {arr, i; arr[i] = i as _}
    Simd::from_array(arr)
};

const SEQF2: f64x16 = {
    let mut arr = [0.0; _];
    const_iter! {arr, i; arr[i] = i as _}
    Simd::from_array(arr)
};

pub fn solve(inp: &str) -> (ArrayString<16>, ArrayString<16>) {
    let inp = inp.as_bytes();
    let seed = inp[6..14].as_array().unwrap();

    let start = (u8x4::from_slice(&inp[31..35]).cast() * u32x4::from_array([1000, 100, 10, 1]))
        .reduce_sum()
        - ASCII_OFFSET;

    let idxs = SEQF + f32x16::splat(start as _);
    let out_s = ArrayString(get_ch_small_x16(seed, idxs).to_array());

    let idxs = SEQF2 + f64x16::splat(start as f64 + BIG);
    let out2_s = ArrayString(get_ch_big_x16(seed, idxs).to_array());

    (out_s, out2_s)
}

// scalar version: (original)
//
// keep in mind using 1 based indexing
// #[inline]
// fn get_i(s: &[u8], mut i: usize) -> usize {
//     let sz = s.len();

//     while i > sz {
//         // 1 based offset
//         let offset = i - sz;
//         // x = n(n-1)/2 + 1 where x is the first added by nth step
//         // n^2 - n + 2 - 2x = 0
//         // n = (1 + sqrt(1 - 8 + 8x) ) / 2
//         let step_n = ((8 * offset - 7).isqrt() + 1) / 2;
//         // how far from the start of the block (0 based)
//         let i_block = offset - step_n * (step_n - 1) / 2;
//         // where it comes from (1 based again)
//         i = 2 * step_n - i_block;
//     }

//     i - 1
// }

macro_rules! simd_reduce {
    ( $indices:ident, $limit:expr, $size:expr, $ftype:ty ) => {
        let sz = Simd::splat($size as $ftype);
        let lim = Simd::splat($limit as $ftype);
        let half = Simd::splat(0.5);
        let one = Simd::splat(1.0);
        let three = Simd::splat(3.0);
    
        loop {
            let active = $indices.simd_gt(lim);
            if !active.any() {
                break;
            }
    
            // to ensure NaNs don't ruin my day
            let offset = active.select($indices - sz, one);
            let step_n = ((offset + offset).sqrt() + half).floor();
            let next = step_n * (step_n + three) * half - offset;
            $indices = active.select(next, $indices);
        }
    };
}

// rounding errors above this (I tested every number: 2,098,176 is first error)
const F32_LIM: u32 = 1 << 21;

#[inline]
fn get_ch_small_x16(s: &[u8; 8], mut i: f32x16) -> u8x16 {
    simd_reduce!(i, s.len(), s.len(), f32);
    u8x16::gather_or_default(s, (i - Simd::splat(1.0)).cast())
}

#[inline]
fn get_ch_big_x16(s: &[u8; 8], mut i: f64x16) -> u8x16 {
    simd_reduce!(i, F32_LIM, s.len(), f64);
    get_ch_small_x16(s, i.cast())
}

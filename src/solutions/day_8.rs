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

pub fn solve(inp: &str) -> (String, String) {
    let inp = inp.as_bytes();
    let seed = &inp[6..14];
    let mut out_s = String::with_capacity(16);
    let mut out2_s = String::with_capacity(16);

    let start = (u8x4::from_slice(&inp[31..35]).cast() * u32x4::from_array([1000, 100, 10, 1]))
        .reduce_sum()
        - ASCII_OFFSET;

    let idxs = SEQF + f32x16::splat(start as _);
    let bytes = get_ch_small_x16(seed, idxs);
    out_s.push_str(str::from_utf8(bytes.as_array()).unwrap_or_default());

    let idxs = SEQF2 + f64x16::splat(start as f64 + BIG);
    let bytes = get_ch_big_x16(seed, idxs);
    out2_s.push_str(str::from_utf8(bytes.as_array()).unwrap_or_default());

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

#[inline]
fn get_ch_small_x16(s: &[u8], mut i: f32x16) -> u8x16 {
    let sz = Simd::splat(s.len() as _);
    let half = Simd::splat(0.5);
    let one = Simd::splat(1.0);
    let two = Simd::splat(2.0);
    let seven = Simd::splat(7.0);
    let eight = Simd::splat(8.0);

    loop {
        let active = i.simd_gt(sz);
        if !active.any() {
            return u8x16::gather_or_default(s, (i - one).cast());
        }

        // to ensure NaNs don't ruin my day
        let offset = active.select(i - sz, one);
        let step_n = (((offset * eight - seven).sqrt().floor() + one) * half).floor();
        let i_block = offset - (step_n * (step_n - one) * half);
        let next = (step_n * two) - i_block;
        i = active.select(next, i);
    }
}

#[inline]
fn get_ch_big_x16(s: &[u8], mut i: f64x16) -> u8x16 {
    let sz = Simd::splat(s.len() as _);
    let half = Simd::splat(0.5);
    let one = Simd::splat(1.0);
    let two = Simd::splat(2.0);
    let seven = Simd::splat(7.0);
    let eight = Simd::splat(8.0);

    loop {
        let active = i.simd_gt(sz);
        if !active.any() {
            return u8x16::gather_or_default(s, (i - one).cast());
        }

        // to ensure NaNs don't ruin my day
        let offset = active.select(i - sz, one);
        let step_n = (((offset * eight - seven).sqrt().floor() + one) * half).floor();
        let i_block = offset - (step_n * (step_n - one) * half);
        let next = (step_n * two) - i_block;
        i = active.select(next, i);
    }
}

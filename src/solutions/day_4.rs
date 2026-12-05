use super::*;

pub fn solve(inp: &str) -> (usize, usize) {
    let inp = inp.as_bytes();

    let lines = simd_split::<4096, 64, b'\n'>(inp);

    let mut out = 0;
    let mut bigcode = Vec::with_capacity(inp.len());
    for bounds in lines.windows(2) {
        let line = &inp[bounds[0]..bounds[1] - 1];
        bigcode.extend_from_slice(line);
        out += count(line, None);
    }

    // padding for simd
    bigcode.extend_from_slice(&[b'?'; 64]);
    let out2 = count(&bigcode, Some(bigcode.len() - 64));

    (out, out2)
}

#[inline]
fn count(code: &[u8], true_len: Option<usize>) -> usize {
    let len = true_len.unwrap_or(code.len());
    'outer: for prog_l in 1..len {
        let n_64 = prog_l / 64;
        for i in 0..n_64 {
            if !simd_check::<64>(code, len, prog_l, i * 64) {
                continue 'outer;
            }
        }

        let mut offset = n_64 * 64;

        if prog_l >> 5 & 1 != 0 {
            if !simd_check::<32>(code, len, prog_l, offset) {
                continue 'outer;
            }
            offset += 32;
        }

        if prog_l >> 4 & 1 != 0 {
            if !simd_check::<16>(code, len, prog_l, offset) {
                continue 'outer;
            }
            offset += 16;
        }

        // the lines in part 1 are at most 8 long so it is ok to use simd_check with width 8.
        if prog_l >> 3 & 1 != 0 {
            if !simd_check::<8>(code, len, prog_l, offset) {
                continue 'outer;
            }
            offset += 8;
        }

        let rem = prog_l & 0b111;

        // normal unvectorised loop for remaining positions to check
        for i in offset..offset + rem {
            let mut c_it = code.iter().skip(i).step_by(prog_l);
            let Some(&cmp_t) = c_it.find(|&&b| b != b'?') else {
                continue;
            };
            if c_it.any(|&b| b != b'?' && b != cmp_t) {
                continue 'outer;
            }
        }

        return prog_l;
    }

    len
}

// simd check assumes barcode has been padded with enough "?"
#[inline]
fn simd_check<const SIMDSZ: usize>(code: &[u8], len: usize, prog_l: usize, offset: usize) -> bool {
    let q_v = Simd::splat(b'?');
    let one = Simd::splat(1);

    let mut hi = Simd::splat(0);
    let mut lo = Simd::splat(u8::MAX);
    for o in (offset..len).step_by(prog_l) {
        let v = Simd::<u8, SIMDSZ>::from_slice(&code[o..]) - q_v;

        hi = hi.simd_max(v);
        lo = lo.simd_min(v - one);

        // if any element in v is not equal (ie lower or higher than the same element in lo and hi),
        // then it would change either lo or hi (not both) breaking the equality.
        // The only element that doesn't do this is ? since I subtracted it changing all ? to 0.
        // 0 is the only number where n < n - 1 (mod 256) so it affects neither lo or hi  
        // since 0 can always smaller or equal, and 255 is always greater or equal
        // simd operation are wrapping by default (mod 256) for 8 bit elements
        if lo + one != hi {
            return false;
        }
    }

    true
}

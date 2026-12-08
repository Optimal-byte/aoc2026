use super::*;

pub fn solve(inp: &str) -> (String, String) {
    let (first, rest) = inp.as_bytes().split_once(|&b| b == b'\n').unwrap();

    let seed = &first[6..];

    let mut offset = 16;
    let mut start = parse_unsigned!(rest, offset, usize);
    offset += 18;
    let len = parse_unsigned!(rest, offset, usize);

    let out_s = (start..start + len)
        .map(|i| get_letter(seed, i))
        .collect::<String>();

    start += 100_000_000_000_000;

    let out2_s = (start..start + len)
        .map(|i| get_letter(seed, i))
        .collect::<String>();

    (out_s, out2_s)
}

// keep in mind using 1 based indexing which is annoying
#[inline]
fn get_letter(s: &[u8], mut i: usize) -> char {
    let sz = s.len();

    while i > sz {
        // 1 based offset
        let offset = i - sz;
        // x = n(n-1)/2 + 1 where x is the first added by nth step
        // n^2 - n + 2 - 2x = 0
        // n = (1 + sqrt(1 - 8 + 8x) ) / 2
        let step_n = ((8 * offset - 7).isqrt() + 1) / 2;
        // how far from the start of the block (0 based)
        let i_block = offset - step_n * (step_n - 1) / 2;
        // where it comes from (1 based again)
        i = 2 * step_n - i_block;
    }

    char::from(s[i - 1])
}

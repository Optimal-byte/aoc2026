const POS: [i32; 256] = {
    let mut m = [0; 256];
    m[b'r' as usize] = 0;
    m[b'o' as usize] = 1;
    m[b'y' as usize] = 2;
    m[b'g' as usize] = 3;
    m[b'b' as usize] = 4;
    m[b'v' as usize] = 5;
    m
};

const BIT_POS: [u8; 256] = {
    let mut arr = [0; 256];
    arr[b'r' as usize] = 1 << 0;
    arr[b'v' as usize] = 1 << 1;
    arr[b'b' as usize] = 1 << 2;
    arr[b'g' as usize] = 1 << 3;
    arr[b'y' as usize] = 1 << 4;
    arr[b'o' as usize] = 1 << 5;

    arr
};

pub fn solve(inp: &str) -> (i32, u32) {
    let prog = &inp.as_bytes()[..inp.len() - 1];

    let mut out = 0;
    let mut bmp = 0;

    let mut pos = 0;
    for &instruct in prog {
        bmp |= BIT_POS[usize::from(instruct)];
        let n = POS[usize::from(instruct)];

        out += if n - pos < 1 { n - pos + 6 } else { n - pos };
        pos = n;
    }

    // rvbgyo
    // If a letter is missing in the middle that is fine since you must change a group to the same as one neighbouring it,
    // the end with the same colour results in +1 distance and the other end results in -1 distance due to the lower gap.
    // This cancels out so the result is the same.
    // 7 - leading zeroes = number of transitions between different letters.
    let out2 = prog.len() as u32 * 6 - (7 - bmp.leading_zeros());

    (out, out2)
}

const POS: [u8; 256] = {
    let mut m = [0; 256];
    m[b'r' as usize] = 6; // avoiding edge case of first colour red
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

pub fn solve(inp: &str) -> (u32, u32) {
    let prog = &inp.as_bytes()[..inp.len() - 1];

    let f = usize::from(prog[0]);
    let l = usize::from(prog[prog.len() - 1]);

    // first step will always add 6 since red is 6
    // but since the start is 6 we subtract 6 so it cancels out
    let mut out = 0;
    let mut bmp = BIT_POS[f];

    // I would simd but the compiler is already
    // autovectorising and it would be a shame to ruin this nice and readable code
    for pair in prog.array_windows::<2>() {
        let [bef, aft] = pair.map(usize::from);
        bmp |= BIT_POS[aft];

        out += u32::from(POS[aft] <= POS[bef]);
    }
    
    // telescope lol
    // idk how I didn't notice before
    out *= 6;
    out += u32::from(POS[l]);
    
    // rvbgyo
    // If a letter is missing in the middle that is fine since you must change a group to the same as one neighbouring it,
    // the end with the same colour results in +1 distance and the other end results in -1 distance due to the lower gap.
    // This cancels out so the result is the same.
    // 7 - leading zeroes = number of transitions between different letters.
    let out2 = prog.len() as u32 * 6 - (7 - bmp.leading_zeros());
    // all this yap is redundant now because telescope explanation is much simpler but I'm keeping this.

    (out, out2)
}

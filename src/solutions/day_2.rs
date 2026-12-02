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

pub fn solve(inp: &str) -> (i32, i32) {
    let prog = inp.as_bytes().trim_ascii_end();

    let out = dist(prog);
    let out2 = o_dist(prog);

    (out, out2)
}

fn dist(prog: &[u8]) -> i32 {
    let mut d = 0;
    let mut pos = 0;
    for &instruct in prog {
        let n = POS[usize::from(instruct)];
        d += if n - pos < 1 { n - pos + 6 } else { n - pos };
        pos = n;
    }

    d
}

fn o_dist(prog: &[u8]) -> i32 {
    let mut counts = [0; 256];
    for &instr in prog {
        counts[usize::from(instr)] += 1;
    }
    
    let mut d = 0;
    let mut pos = 0;
    for chr in [b'r', b'v', b'b', b'g', b'y', b'o'] {
        let c = counts[usize::from(chr)];
        let n = POS[usize::from(chr)];
        if c > 0 {
            d += if n - pos < 1 { n - pos + 6 } else { n - pos };
            d += (c - 1) * 6;
            pos = n;
        }
    }

    d
}
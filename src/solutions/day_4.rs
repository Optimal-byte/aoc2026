pub fn solve(inp: &str) -> (usize, usize) {
    let mut out = 0;
    
    let mut n_s = Vec::with_capacity(inp.len());
    for line in inp.lines().map(str::as_bytes) {
        n_s.extend_from_slice(line);
        out += count(line);
    }
    
    let out2 = count(&n_s);


    (out, out2)
}

#[inline]
fn count(code: &[u8]) -> usize {
    for prog_l in 1..code.len() {
        let mut n_l = code.to_vec();
        let mut works = true; 
        for (i, &b) in code.iter().enumerate().skip(prog_l) {
            let o_i = i.rem_euclid(prog_l);
            let src = n_l[o_i];
            
            if b != b'?' && src != b'?' && b != src {
                works = false;
                break
            } 
            if src == b'?' {
                n_l[o_i] = b;
            }
        }

        if works {
            return prog_l;
        }
    }
    
    code.len()
}
use super::*;

enum Branch {
    Lt(i64, Instruct),
    Gt(i64, Instruct),
    Un(Instruct),
}

enum Instruct {
    Inc(i64),
    Sub(i64),
}

impl Branch {
    #[inline]
    fn apply(&self, n: i64) -> i64 {
        match self {
            Branch::Lt(c, instruct) if n < *c => instruct.apply(n),
            Branch::Gt(c, instruct) if n > *c => instruct.apply(n),
            Branch::Un(instruct) => instruct.apply(n),
            _ => n,
        }
    }

    fn rev_range(&self, (lo, hi): (i64, i64), out: &mut Vec<(i64, i64)>) {
        match self {
            Branch::Lt(c, i) => {
                let (p_lo, p_hi) = i.invert_r(lo, hi);
                let p_hi = p_hi.min(*c - 1); // n < c
                if p_lo <= p_hi {
                    out.push((p_lo, p_hi));
                }
                let s_lo = lo.max(*c); // skipped: n >= c (n == m)
                if s_lo <= hi {
                    out.push((s_lo, hi));
                }
            }
            Branch::Gt(c, i) => {
                let (p_lo, p_hi) = i.invert_r(lo, hi);
                let p_lo = p_lo.max(*c + 1); // n > c
                if p_lo <= p_hi {
                    out.push((p_lo, p_hi));
                }
                let s_hi = hi.min(*c); // skipped: n <= c (n == m)
                if lo <= s_hi {
                    out.push((lo, s_hi));
                }
            }
            Branch::Un(i) => out.push(i.invert_r(lo, hi)),
        }
    }
}

impl Instruct {
    #[inline]
    fn apply(&self, n: i64) -> i64 {
        match self {
            Instruct::Inc(a) => n + *a,
            Instruct::Sub(a) => *a - n,
        }
    }

    #[inline]
    fn invert_r(&self, lo: i64, hi: i64) -> (i64, i64) {
        match self {
            Instruct::Inc(a) => (lo - *a, hi - *a),
            Instruct::Sub(a) => (*a - hi, *a - lo),
        }
    }
}

pub fn solve(inp: &str) -> (i64, i64) {
    let inp = inp.as_bytes();
    let mut offset = 0;
    let mut prog = Vec::with_capacity(200);
    while offset < inp.len() {
        offset += 6;
        let i = match inp[offset] {
            b'a' => {
                offset += 6;
                let n = parse_signed!(inp, offset, i64);
                Instruct::Inc(n)
            }
            _ => {
                let n = parse_signed!(inp, offset, i64);
                offset += 6;
                Instruct::Sub(n)
            }
        };
        let a = if inp[offset] != b'\n' {
            let cmp = inp[offset + 8];
            offset += 10;
            let n = parse_signed!(inp, offset, i64);
            match cmp {
                b'>' => Branch::Gt(n, i),
                _ => Branch::Lt(n, i),
            }
        } else {
            Branch::Un(i)
        };

        offset += 1;

        prog.push(a);
    }

    let mut out = 2026;
    for intruct in prog.iter() {
        out = intruct.apply(out);
    }

    let mut ms = vec![(2026, 2026)];
    let mut temp = Vec::new();
    for instruct in prog.iter().rev() {
        for m in ms.drain(..) {
            instruct.rev_range(m, &mut temp);
        }

        temp.sort_unstable();
        for (lo, hi) in temp.drain(..) {
            if let Some(last) = ms.last_mut() {
                if lo <= last.1 + 1 {
                    last.1 = last.1.max(hi);
                    continue;
                }
            }
            ms.push((lo, hi));
        }
    }

    let mut out2 = 0;
    for (lo, hi) in ms {
        out2 += hi - lo + 1;
    }

    

    (out, out2)
}

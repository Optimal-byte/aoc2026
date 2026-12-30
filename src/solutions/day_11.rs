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
    fn apply_whole_range(&self, steps: &mut Vec<[i64; 2]>, temp: &mut Vec<[i64; 2]>) {
        match self {
            &Instruct::Inc(n) => temp.extend(steps.drain(..).map(|[b, s]| [b + n, s])),
            // inverting non inclusive to inclusive or vice versa requires adding 1
            &Instruct::Sub(n) => temp.extend(steps.drain(..).rev().map(|[b, s]| [n - b + 1, -s])),
        }
    }

    // applies to it2 and merges with it1 into temp
    #[inline]
    fn apply_merge_range<'a>(
        &self,
        it1: impl Iterator<Item = &'a [i64; 2]>,
        it2: impl Iterator<Item = &'a [i64; 2]> + DoubleEndedIterator,
        temp: &mut Vec<[i64; 2]>,
    ) {
        match self {
            &Instruct::Inc(n) => merge_order(it1, it2.map(|&[b, s]| [b + n, s]), temp),
            &Instruct::Sub(n) => merge_order(it1, it2.rev().map(|&[b, s]| [n - b + 1, -s]), temp),
        };
    }
}

// saturating maths is annoying and suboptimal so this should be far enough from numeric bounds to prevent overflow/underflow
// but also far enough from 0 to act effectively as +infinity and -infinity.
const POS_INF: i64 = i64::MAX / 2 + 2;
const NEG_INF: i64 = i64::MIN / 2;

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

    let out2 = forward_range(2026, &prog);

    (out, out2)
}

fn forward_range(num: i64, prog: &[Branch]) -> i64 {
    // upper bound on step count
    let mut steps = Vec::with_capacity(2 * (prog.len() + 1));
    let mut temp = Vec::with_capacity(2 * (prog.len() + 1));
    
    // starts with the range of all integers
    // note that ranges are half-open like: [start, end) 
    steps.extend([[NEG_INF, 1], [POS_INF, -1]]);

    for o_instruct in prog.iter() {
        match o_instruct {
            Branch::Un(instruct) => instruct.apply_whole_range(&mut steps, &mut temp),
            Branch::Lt(n, instruct) => {
                let (count, i) = get_count_at(*n, &steps);
                let [b1, b2] = [[*n, count], [*n, -count]];
                let it1 = once(&b1).chain(&steps[i..]);
                let it2 = steps[..i].iter().chain(once(&b2));
                instruct.apply_merge_range(it1, it2, &mut temp);
                steps.clear();
            }
            Branch::Gt(n, instruct) => {
                let (count, i) = get_count_at(*n, &steps);
                let [b1, b2] = [[*n + 1, -count], [*n + 1, count]];
                let it1 = steps[..i].iter().chain(once(&b1));
                let it2 = once(&b2).chain(&steps[i..]);
                instruct.apply_merge_range(it1, it2, &mut temp);
                steps.clear();
            }
        }

        [steps, temp] = [temp, steps];
    }

    get_count_at(num, &steps).0
}

#[inline]
fn merge_order<'a>(
    it1: impl Iterator<Item = &'a [i64; 2]>,
    it2: impl Iterator<Item = [i64; 2]>,
    temp: &mut Vec<[i64; 2]>,
) {
    let mut it1 = it1.peekable();
    let mut it2 = it2.peekable();
    while let (Some(a), Some(b)) = (it1.peek(), it2.peek()) {
        let next = if a[0] < b[0] {
            *it1.next().unwrap()
        } else {
            it2.next().unwrap()
        };
        if let Some(inn) = temp.last_mut() && inn[0] == next[0] {
            inn[1] += next[1];
        } else {
            temp.push(next);
        }
    }
    temp.extend(it1);
    temp.extend(it2);
}

#[inline]
fn get_count_at(num: i64, steps: &[[i64; 2]]) -> (i64, usize) {
    let mut c = 0;
    let mut i = 0;
    while num >= steps[i][0] {
        c += steps[i][1];
        i += 1;
    }
    (c, i)
}

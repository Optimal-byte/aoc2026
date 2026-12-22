use super::*;

// floats doing float things means we have to pretend some very small numbers are 0
const ZERO: f32 = 1e-9;
const SIZE: usize = 1024;

#[inline]
fn is_nonzero(n: f32) -> bool {
    n.abs() > ZERO
}

#[inline]
fn get_id<'a>(loc: &'a [u8], map_id: &mut HashMap<&'a [u8], usize>) -> usize {
    let l = map_id.len();
    *map_id.entry(loc).or_insert(l)
}

pub fn solve(inp: &str) -> (String, String) {
    let inp = inp.as_bytes();
    let mut map_id = HashMap::with_capacity(SIZE);

    // allocating the two desired variables indices 0 and 1
    // we choose pivots from right to left instead of left to right
    // to ensure variables SHOVEL and X are solved first so we can avoid
    // doing the backsubstitution step
    get_id(b"SHOVEL", &mut map_id);
    get_id(b"X", &mut map_id);

    let mut eqs = Vec::with_capacity(3000);
    let mut vals = [[0.0; 2]; SIZE];
    let mut pivots = array::from_fn::<_, SIZE, _>(|_| usize::MAX..0);

    let mut row = Vec::with_capacity(20);
    let mut temp = Vec::with_capacity(20);

    let lines = simd_split::<SIZE, 64, b'\n'>(inp);

    for &[start, end] in lines.array_windows::<2>() {
        let line = &inp[start..end];

        let mut point = parse_line(line, &mut row, &mut map_id);

        // elim
        while let Some(&(pivot_id, o_mul)) = row.first()
            && pivots[pivot_id].start != usize::MAX
        {
            let p_r = &eqs[pivots[pivot_id].clone()];

            // skip first because it is eliminated
            let [mut ri, mut pri] = [1; 2];
            while let [Some(&(id, e)), Some(&(id2, f))] = [row.get(ri), p_r.get(pri)] {
                match id.cmp(&id2) {
                    Greater => {
                        temp.push((id, e));
                        ri += 1;
                    }
                    Less => {
                        temp.push((id2, -f * o_mul));
                        pri += 1;
                    }
                    Equal => {
                        let nxt = e - f * o_mul;
                        if is_nonzero(nxt) {
                            temp.push((id, nxt));
                        }
                        ri += 1;
                        pri += 1;
                    }
                }
            }
            
            // leftovers
            temp.extend_from_slice(&row[ri..]);
            temp.extend(p_r[pri..].iter().map(|&(id, v)| (id, -v * o_mul)));

            point[0] -= vals[pivot_id][0] * o_mul;
            point[1] -= vals[pivot_id][1] * o_mul;

            row.clear();
            [row, temp] = [temp, row];
        }

        if let Some(&(p, c)) = row.first() {
            let r_c = 1.0 / c;
            for (_, v) in row.iter_mut() {
                *v *= r_c;
            }
            pivots[p] = eqs.len()..eqs.len() + row.len();
            eqs.append(&mut row);
            vals[p] = point.map(|n| n * r_c);
        }
    }

    let [y1, x1] = vals[0];
    let [y2, x2] = vals[1];
    let out_s = format!("{y1},{x1}");
    let out2_s = format!("{y2},{x2}");

    (out_s, out2_s)
}

#[inline]
fn parse_line<'a>(
    line: &'a [u8],
    row: &mut Vec<(usize, f32)>,
    map_id: &mut HashMap<&'a [u8], usize>,
) -> [f32; 2] {
    let (k, rest) = line.split_once(|&b| b == b' ').unwrap();
    let k_id = get_id(k, map_id);

    match rest[3] {
        b'a' => {
            let mut offset = 6;
            let y = parse_unsigned!(rest, offset, i32) as f32;
            offset += 1;
            let x = parse_unsigned!(rest, offset, i32) as f32;

            row.push((k_id, 1.0));
            [y, x]
        }
        b'b' => {
            let stuff = &rest[11..];
            let (p1, other) = stuff.split_once(|&b| b == b' ').unwrap();
            let p2 = &other[4..other.len() - 1];

            let p1_id = get_id(p1, map_id);
            let p2_id = get_id(p2, map_id);

            if k_id > p1_id {
                row.push((k_id, 2.0));
                row.push((p1_id, -1.0));
            } else {
                row.push((p1_id, -1.0));
                row.push((k_id, 2.0));
            }

            if p2_id > row[0].0 {
                row.insert(0, (p2_id, -1.0));
            } else if p2_id > row[1].0 {
                row.insert(1, (p2_id, -1.0));
            } else {
                row.push((p2_id, -1.0));
            }

            [0.0, 0.0]
        }
        _ => {
            let mut offset = 3;

            if rest[offset] == b'+' {
                offset += 1;
            }
            let y_o = f32::from(parse_signed!(rest, offset, i16));
            offset += 1;

            if rest[offset] == b'+' {
                offset += 1;
            }
            let x_o = f32::from(parse_signed!(rest, offset, i16));

            let k2 = &rest[offset + 6..rest.len() - 1];
            let p1_id = get_id(k2, map_id);

            if k_id > p1_id {
                row.push((k_id, 1.0));
                row.push((p1_id, -1.0));
            } else {
                row.push((p1_id, -1.0));
                row.push((k_id, 1.0));
            }
            [y_o, x_o]
        }
    }
}

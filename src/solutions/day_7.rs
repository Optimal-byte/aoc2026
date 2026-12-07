use super::*;

#[derive(Clone, Copy)]
struct Point(f32, f32);

impl SubAssign<Point> for Point {
    fn sub_assign(&mut self, rhs: Point) {
        self.0 -= rhs.0;
        self.1 -= rhs.1;
    }
}

impl Sub<Point> for Point {
    type Output = Point;
    fn sub(mut self, rhs: Point) -> Point {
        self -= rhs;
        self
    }
}

impl Mul<f32> for Point {
    type Output = Point;
    fn mul(self, rhs: f32) -> Self::Output {
        Point(self.0 * rhs, self.1 * rhs)
    }
}

impl DivAssign<f32> for Point {
    fn div_assign(&mut self, rhs: f32) {
        self.0 /= rhs;
        self.1 /= rhs;
    }
}

// floats doing float things means we have to pretend some very small numbers are 0
const ZERO: f32 = 1e-9;

#[inline]
fn is_nonzero(n: f32) -> bool {
    n.abs() > ZERO
}

#[inline]
fn get_id<'a>(loc: &'a [u8], map_id: &mut HashMap<&'a [u8], usize>) -> usize {
    let l = map_id.len();
    *map_id.entry(loc).or_insert(l)
}

const SIZE: usize = 1024;

pub fn solve(inp: &str) -> (String, String) {
    let inp = inp.as_bytes();
    let mut map_id = HashMap::with_capacity(SIZE);

    // allocating the two desired variables indexes 0 and 1
    // so we can skip solving for all
    get_id(b"SHOVEL", &mut map_id);
    get_id(b"X", &mut map_id);

    let mut eqs = vec![[0.0; SIZE]; SIZE];
    let mut idxs = [usize::MAX; SIZE];
    let mut vals = [Point(0.0, 0.0); SIZE];

    let lines = simd_split::<1000, 64, b'\n'>(inp);

    for (i, &[start, end]) in lines.array_windows::<2>().enumerate() {
        let line = &inp[start..end];

        let (eqs, row) = eqs.split_at_mut(i);
        let (vals, eq_t) = vals.split_at_mut(i);
        let row = &mut row[0];
        let eq_t = &mut eq_t[0];

        let mut stuf = line.split_inclusive(|&ch| ch == b' ');

        let k = stuf.next().unwrap().trim_ascii_end();
        let k_id = get_id(k, &mut map_id);

        stuf.next();
        let a = stuf.next().unwrap();

        *eq_t = match a[0] {
            b'a' => {
                let coords = stuf.next().unwrap();
                let mut offset = 0;
                let y = parse_unsigned!(coords, offset, i32) as f32;
                offset += 1;
                let x = parse_unsigned!(coords, offset, i32) as f32;

                row[k_id] = 1.0;

                Point(y, x)
            }
            b'b' => {
                let p1 = stuf.next().unwrap().trim_ascii_end();
                stuf.next();
                let p2 = stuf.next().unwrap().trim_ascii_end();

                let p1_id = get_id(p1, &mut map_id);
                let p2_id = get_id(p2, &mut map_id);

                row[k_id] = 2.0;
                row[p1_id] = -1.0;
                row[p2_id] = -1.0;

                Point(0.0, 0.0)
            }
            _ => {
                let mut offset = 0;
                
                if a[offset] == b'+' {
                    offset += 1;
                }
                let y_o = f32::from(parse_signed!(a, offset, i16));
                offset += 1;
                
                if a[offset] == b'+' {
                    offset += 1;
                }
                let x_o = f32::from(parse_signed!(a, offset, i16));
                stuf.next();

                let k2 = stuf.next().unwrap().trim_ascii_end();
                let p1_id = get_id(k2, &mut map_id);

                row[k_id] = 1.0;
                row[p1_id] = -1.0;

                Point(y_o, x_o)
            }
        };

        if k_id == 0 {
            idxs[0] = i;
            continue;
        }
        if k_id == 1 {
            idxs[1] = i;
            continue;
        }

        for (p, &i) in idxs
            .iter()
            .enumerate()
            .skip(2)
            .filter(|(_, i)| **i != usize::MAX)
        {
            let pr = &eqs[i];
            let pr_eq = vals[i];
            elim2(row, eq_t, pr, pr_eq, p);
        }

        if let Some(p) = row.iter().position(|&n| is_nonzero(n)) {
            let c = row[p];
            for k in row.iter_mut() {
                *k /= c;
            }
            *eq_t /= c;
            idxs[p] = i;
        }
    }

    let (Point(y1, x1), Point(y2, x2)) = get_solpair(&mut eqs, &mut vals, &idxs);
    let out_s = format!("{y1},{x1}");
    let out2_s = format!("{y2},{x2}");

    (out_s, out2_s)
}

fn get_solpair(
    eqs: &mut [[f32; SIZE]],
    vals: &mut [Point; SIZE],
    idxs: &[usize; SIZE],
) -> (Point, Point) {
    let id1 = idxs[0];
    let id2 = idxs[1];
    let mut row1 = eqs[id1];
    let mut row2 = eqs[id2];
    let mut eq_t1 = vals[id1];
    let mut eq_t2 = vals[id2];

    for (p, &i) in idxs
        .iter()
        .enumerate()
        .skip(2)
        .filter(|(_, i)| **i != usize::MAX)
    {
        let pr = &eqs[i];
        let pr_eq = vals[i];
        elim2(&mut row1, &mut eq_t1, pr, pr_eq, p);
    }
    eq_t1 /= row1[0];

    for (p, &i) in idxs
        .iter()
        .enumerate()
        .skip(2)
        .filter(|(_, i)| **i != usize::MAX)
    {
        let pr = &eqs[i];
        let pr_eq = vals[i];
        elim2(&mut row2, &mut eq_t2, pr, pr_eq, p);
    }
    eq_t2 /= row2[1];

    (eq_t1, eq_t2)
}

#[inline]
fn elim2<'a>(row: &mut [f32], eq_t: &mut Point, pivot_row: &[f32], val: Point, pivot: usize) {
    let f = row[pivot];
    if is_nonzero(f) {
        for (p_e, a_e) in pivot_row.iter().zip(row) {
            *a_e -= f * p_e;
        }
        *eq_t -= val * f;
    }
}

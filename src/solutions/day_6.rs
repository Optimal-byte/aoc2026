use super::*;

const P1: [isize; 2] = [47, 30];
const P2: [isize; 2] = [29, 59];

// not necessary but makes stuff easier
const P3: [isize; 2] = [56, 35];

pub fn solve(inp: &str) -> (usize, String) {
    let inp = inp.as_bytes();
    let mut adj_lst = [[0; 4]; 2027];
    let mut neighs = [0; 2027];

    let mut offset = 0;
    while offset < inp.len() {
        let src = parse_unsigned!(inp, offset, usize);

        while inp[offset] != b'\n' {
            offset += 1;

            let dst = parse_unsigned!(inp, offset, usize);
            adj_lst[src][neighs[src]] = dst;
            adj_lst[dst][neighs[dst]] = src;
            neighs[src] += 1;
            neighs[dst] += 1;
        }
        offset += 1;
    }

    let mut grid = [[0; 50]; 50];
    let mut inv_grid = [[0, 0]; 2027];
    let corner = neighs.iter().position(|&l| l == 2).unwrap();
    let mut current = corner;

    let mut seen = [false; 2027];
    seen[current] = true;
    grid[0][0] = corner;

    let mut x = 1;
    loop {
        for &neigh in &adj_lst[current][..neighs[current]] {
            if !seen[neigh] && neighs[neigh] < 4 {
                seen[neigh] = true;
                grid[0][x] = neigh;
                inv_grid[neigh] = [0, x as i8];
                current = neigh;
                break;
            }
        }
        x += 1;
        if neighs[current] == 2 {
            break;
        }
    }

    let width = x;
    let center_pos = width / 2;
    'outer: for y in 0..width - 1 {
        for x in 0..width {
            let tower = grid[y][x];
            for &neigh in &adj_lst[tower][..neighs[tower]] {
                if !seen[neigh] {
                    seen[neigh] = true;
                    grid[y + 1][x] = neigh;
                    inv_grid[neigh] = [y as i8 + 1, x as i8];
                    break;
                }
            }

            // don't actually need to build whole grid
            if y > center_pos - 1 && seen[1] && seen[2] && seen[3] {
                break 'outer;
            }
        }
    }

    let out = grid[width / 2][width / 2];

    // Need to find the 2x2 matrix M and offset vector c for this transformation: q = Mp + c
    // using our knowns we can solve for M's entries with some simultaneous equations.
    // c is cancelled out:
    // q2-q1 = M(p2-p1)
    // q3-q1 = M(p3-p1)
    let [p1y, p1x] = inv_grid[1].map(isize::from);
    let [p2y, p2x] = inv_grid[2].map(isize::from);
    let [p3y, p3x] = inv_grid[3].map(isize::from);

    let w = [p2y - p1y, p2x - p1x];
    let w_2 = [P2[0] - P1[0], P2[1] - P1[1]];

    let v = [p3y - p1y, p3x - p1x];
    let v_2 = [P3[0] - P1[0], P3[1] - P1[1]];

    // contructing matrix to solve for M's entries
    let [k, l] = w;
    let [m, n] = v;

    // inverse
    let [k, l, m, n] = [n, -l, -m, k];
    let det = k * n - l * m;
    let det_s = det.signum();

    // this is M
    // we know all coefficients should be 0, 1 or -1 so we can normalise the determinant and entries
    let [a, b, c, d] = [
        (w_2[0] * k + v_2[0] * l).signum(),
        (w_2[0] * m + v_2[0] * n).signum(),
        (w_2[1] * k + v_2[1] * l).signum(),
        (w_2[1] * m + v_2[1] * n).signum(),
    ]
    .map(|e| e * det_s);

    // We don't even need c since we can use the same trick to cancel c out again.
    // o-q1 = T(a-p1)
    // o = T(a-p1)+q1

    let [ay, ax] = inv_grid[2026].map(isize::from);
    let [ay_p1, ax_p1] = [ay - p1y, ax - p1x];

    let ny = ay_p1 * a + ax_p1 * b + P1[0];
    let nx = ay_p1 * c + ax_p1 * d + P1[1];

    let out2 = format!("{ny},{nx}");

    (out, out2)
}

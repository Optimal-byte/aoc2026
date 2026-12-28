use super::*;

macro_rules! mapw {
    ( $a:ident, $( ($b:literal, $val:expr) ),* $(,)? ) => {
        $(
            $a[MAP[$b as usize] as usize] = $val;
        )*
    };
}

// bitmap: each of pair of bits refers to a direction going up from lsb to msb: up, right, down and left.
// 1 represents not connected, 0 represents could or is connected
// therefore # can just be all ones and unknowns can be all 0s
const NOT_TRACE: u8 = u8::MAX;

// up, right, down, left
const D: [u8; 4] = [0b00_00_00_01, 0b00_00_01_00, 0b00_01_00_00, 0b01_00_00_00];
const RD: [u8; 4] = [0b00_01_00_00, 0b01_00_00_00, 0b00_00_00_01, 0b00_00_01_00];

const AD: u8 = D[0] | D[1] | D[2] | D[3];
const MAP: [u8; 256] = {
    let mut arr = [NOT_TRACE; 256];
    arr[b'.' as usize] = 0b0000_0000;

    arr[b'|' as usize] = D[1] | D[3];
    arr[b'-' as usize] = D[0] | D[2];
    arr[b'F' as usize] = D[0] | D[3];
    arr[b'7' as usize] = D[0] | D[1];
    arr[b'L' as usize] = D[2] | D[3];
    arr[b'J' as usize] = D[1] | D[2];

    arr
};

// direction indices that a trace connects
const DIRS: [[usize; 2]; 256] = {
    let mut arr = [[0; 2]; 256];
    mapw!(
        arr,
        (b'|', [0, 2]),
        (b'-', [1, 3]),
        (b'F', [1, 2]),
        (b'7', [2, 3]),
        (b'L', [0, 1]),
        (b'J', [0, 3]),
    );

    arr
};

const TWO: u8x64 = Simd::splat(2);
const ALL: u8x64 = Simd::splat(u8::MAX);
const DU: u8x64 = Simd::splat(RD[0]);
const DR: u8x64 = Simd::splat(RD[1]);
const DD: u8x64 = Simd::splat(RD[2]);
const DL: u8x64 = Simd::splat(RD[3]);

pub fn solve(inp: &str) -> (u64, u64) {
    let inp = inp.as_bytes();
    let grid_width = ascii_square_side_l(inp.len());
    let width = grid_width + 1;
    assert_eq!(width * grid_width, inp.len(), "Input not square shaped");

    // grid is padded with # on the top and bottom edges
    // to avoid extra code dealing with the edges
    let mut grid = vec![NOT_TRACE; inp.len() + 2 * width];

    let mut stack = Vec::with_capacity(1024);
    let mut end_mp: Vec<usize> = (0..grid.len()).collect();
    let mut done = vec![0; grid.len()];

    grid[width..]
        .iter_mut()
        .zip(inp)
        .for_each(|(g, &f)| *g = MAP[usize::from(f)]);

    let sw = width.cast_signed();
    let dirs = isizex4::from_array([-sw, 1, sw, -1]);

    neigh_resol(&mut grid, width);

    let out1 = time_to_print(&grid, width);

    loop_resol(&mut grid, dirs, &mut stack, &mut end_mp, &mut done);

    let out2 = time_to_print(&grid, width);

    (out1, out2)
}

// could be # or \n
#[inline]
fn determined(bmp: u8) -> bool {
    bmp.count_ones() >= 2
}

// is known and is not # or \n
#[inline]
fn is_trace(bmp: u8) -> bool {
    bmp.count_ones() == 2
}

#[inline]
fn neigh_chk2(grid: &[u8], neighs: [usize; 4]) -> u8 {
    let [mut not_c, mut c] = [0, AD];

    for (p, d) in neighs.into_iter().zip(RD) {
        let neigh = grid[p];
        not_c |= neigh & d;
        c &= u8::from(determined(neigh)).wrapping_sub(1) | neigh | !d;
    }
    if is_trace(c) { c } else { not_c }.rotate_left(4)
}

// vectorised neigh_chk
macro_rules! neigh_chk {
    ( $grid:ident, $width:ident, $pos:ident, $cont:ident, $read:ident, $write:ident $(, $default:ident, $msk:expr )? ) => {
        let before = u8x64::$read(&$grid[$pos..] $(, $default)?);
        let u = Simd::$read(&$grid[$pos - $width..] $(, $default)?);
        let r = Simd::$read(&$grid[$pos + 1..] $(, $default)?);
        let d = Simd::$read(&$grid[$pos + $width..] $(, $default)?);
        let l = Simd::$read(&$grid[$pos - 1..] $(, $default)?);
        let nc = u & DU | r & DR | d & DD | l & DL;
        let c = Simd::splat(AD)
            & u.count_ones().simd_ge(TWO).select(u | !DU, ALL)
            & r.count_ones().simd_ge(TWO).select(r | !DR, ALL)
            & d.count_ones().simd_ge(TWO).select(d | !DD, ALL)
            & l.count_ones().simd_ge(TWO).select(l | !DL, ALL);

        let t_ad = c.count_ones().simd_eq(TWO).select(c, nc);
        let res = before | t_ad << 4 | t_ad >> 4;
        res.$write(&mut $grid[$pos..] $(, $msk)?);

        $cont |= res.simd_ne(before).any();
    };
}

// turns out vectorised code is over x16 (not quite x64 sadly) faster than dfs/bfs approaches
fn neigh_resol(grid: &mut [u8], width: usize) {
    let mut cont = true;
    while cont {
        cont = false;

        let rem_o = (grid.len() - 2 * width) / 64 * 64 + width;
        for pos in (width..rem_o).step_by(64) {
            neigh_chk!(grid, width, pos, cont, from_slice, copy_to_slice);
        }

        // remainder
        neigh_chk!(grid, width, rem_o, cont, load_or, store_select, ALL, Mask::from_array([true; _]));
    }
}

// switch to dfs for p2
fn loop_resol(
    grid: &mut [u8],
    dirs: isizex4,
    stack: &mut Vec<usize>,
    end_mp: &mut [usize],
    done: &mut [u8],
) {
    for pos in 0..grid.len() {
        if is_trace(grid[pos]) && done[pos] == 0 {
            // walk down to ends of trace group
            let [e1, e2] = DIRS[usize::from(grid[pos])].map(|mut dir| {
                let mut p = pos;
                while is_trace(grid[p]) {
                    done[p] = 1;
                    p = p.wrapping_add_signed(dirs[dir]);
                    dir = match grid[p] {
                        // | or - : nd = d
                        b if b == b.rotate_left(4) => dir,
                        // 7 or L: nd = 3 - d
                        0b00000101 | 0b01010000 => 3 - dir,
                        // F or J: nd = (1 - d) % 4
                        _ => (1usize.wrapping_sub(dir)) & 3,
                    };
                }
                p
            });

            // link the ends to each other to skip walking through a trace group every time
            end_mp[e1] = e2;
            end_mp[e2] = e1;

            // forbid loop forming connection
            forbid_link(grid, stack, dirs, e1, e2);

            // the ends are "half" done
            done[e1] = 2;
            done[e2] = 2;
        }
    }

    while let Some(pos) = stack.pop() {
        let before = grid[pos];
        if done[pos] == 1 {
            continue;
        }

        let neighs = (usizex4::splat(pos) + dirs.cast()).to_array();

        // skipped if trace is from forbid link
        if !is_trace(before) {
            grid[pos] |= neigh_chk2(grid, neighs);
            if !is_trace(grid[pos]) {
                continue;
            }
        }
        done[pos] = 1;

        stack.extend(
            neighs
                .into_iter()
                .filter(|&p| p < grid.len() && !determined(grid[p])),
        );

        // find what traces it is connected to
        let [n1, n2] = DIRS[usize::from(grid[pos])].map(|d| pos.wrapping_add_signed(dirs[d]));

        // if both traces it is connected to are already confirmed then the traces groups have
        // already been joined before so skip this
        let [t1, t2] = [n1, n2].map(|n| done[n]);
        if (t1 & t2) != 1 {
            // the current trace can either itself be a trace end of a group or connected to a trace end.
            let e1 = end_mp[if t1 == 1 { pos } else { n1 }];
            let e2 = end_mp[if t2 == 1 { pos } else { n2 }];
            // link the new trace ends of the group it is a part of
            end_mp[e1] = e2;
            end_mp[e2] = e1;

            // if either end is a confirmed trace, there is no need
            if !is_trace(grid[e1]) && !is_trace(grid[e2]) {
                forbid_link(grid, stack, dirs, e1, e2);
            }
        }
    }
}

#[inline]
fn forbid_link(grid: &mut [u8], stack: &mut Vec<usize>, dv: isizex4, e1: usize, e2: usize) {
    let vector_c = Simd::splat(e2.cast_signed() - e1.cast_signed());
    let Some(dir) = dv.simd_eq(vector_c).first_set() else {
        return;
    };
    let dir = D[dir];

    // ban this connection
    grid[e1] |= dir;
    grid[e2] |= dir.rotate_left(4);

    if is_trace(grid[e1]) {
        stack.push(e1);
    }
    if is_trace(grid[e2]) {
        stack.push(e2);
    }
}

const COSTS: [u64; 256] = {
    let mut arr = [0; _];
    mapw!(
        arr,
        (b'|', 2),
        (b'-', 3),
        (b'F', 5),
        (b'7', 7),
        (b'L', 11),
        (b'J', 13),
    );
    arr
};

fn time_to_print(grid: &[u8], width: usize) -> u64 {
    let mut total = 0;
    let mut y = 1;
    let mut x;
    // ignore padding rows
    for row in grid.chunks_exact(width).skip(1).take(width - 1) {
        x = 0;
        for &b in row {
            total += (y + x) * COSTS[usize::from(b)];
            x += 1000;
        }
        y += 1;
    }

    total
}

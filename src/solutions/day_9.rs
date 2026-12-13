use super::*;

// bitmap: each of the bits refers to a direction going up from lsb to msb: up, right, down and left.
// least significant nibble tells you if that direction is known
// (if it is unknown the corresponding bit in the other nibble should be 0)
// the most significant nibble tells you if that direction is connected
const NOT_TRACE: u8 = 0b0000_1111;
const MAP: [u8; 256] = {
    let mut arr = [NOT_TRACE; _];
    arr[b'.' as usize] = 0b0000_0000;

    arr[b'|' as usize] = 0b0101_1111;
    arr[b'-' as usize] = 0b1010_1111;
    arr[b'F' as usize] = 0b0110_1111;
    arr[b'7' as usize] = 0b1100_1111;
    arr[b'L' as usize] = 0b0011_1111;
    arr[b'J' as usize] = 0b1001_1111;

    arr
};

pub fn solve(inp: &str) -> (u64, u64) {
    let inp = inp.as_bytes();
    let grid_width = ascii_square_side_l(inp.len());
    let width = grid_width + 1;

    let mut grid = vec![0u8; width * grid_width];
    let mut count = 0;
    let mut current = Vec::with_capacity(1024);
    let mut temp = Vec::with_capacity(1024);
    let mut has = vec![false; width * grid_width];

    for (y, (row, grid_row)) in inp
        .chunks_exact(width)
        .zip(grid.chunks_exact_mut(width))
        .enumerate()
    {
        for (x, (e, &f)) in grid_row.iter_mut().zip(row).enumerate() {
            let bmp = MAP[usize::from(f)];
            *e = bmp;
            if bmp != NOT_TRACE {
                count += 1;
                if f == b'.' {
                    current.push(y * width + x);
                }
            }
        }

        // marking the edges as not connected
        grid_row[0] |= 0b0000_1000;
        grid_row[grid_width - 1] |= 0b0000_0010;
    }

    // marking the edges as not connected
    grid[..width].iter_mut().for_each(|e| *e |= 0b0000_0001);
    grid[(grid_width - 1) * width..]
        .iter_mut()
        .for_each(|e| *e |= 0b0000_0100);

    bfs_resolve::<false>(&mut grid, width, &mut current, &mut temp, &mut has, count);

    let out1 = time_to_print(&grid, width);

    for (i, &trace) in grid.iter().enumerate() {
        if !determined(trace) {
            current.push(i);
        }
    }

    bfs_resolve::<true>(&mut grid, width, &mut current, &mut temp, &mut has, count);

    let out2 = time_to_print(&grid, width);

    (out1, out2)
}

const COSTS: [u64; 256] = {
    let mut arr = [0; _];
    arr[0b0101_1111] = 2;
    arr[0b1010_1111] = 3;
    arr[0b0110_1111] = 5;
    arr[0b1100_1111] = 7;
    arr[0b0011_1111] = 11;
    arr[0b1001_1111] = 13;

    arr
};

#[inline]
fn determined(bmp: u8) -> bool {
    bmp & NOT_TRACE == NOT_TRACE
}

fn bfs_resolve<'a, const P2: bool>(
    grid: &mut [u8],
    width: usize,
    mut current: &'a mut Vec<usize>,
    mut temp: &'a mut Vec<usize>,
    has: &mut [bool],
    count: u32,
) {
    let sw = width.cast_signed();
    let neighs = [-sw, 1, sw, -1];

    while !current.is_empty() {
        for pos in current.drain(..) {
            let before = grid[pos];
            if determined(before) {
                continue;
            }
            let neighs = neighs.map(|e| pos.wrapping_add_signed(e));

            // OPTIMISE
            // only do those you need maybe? or perhaps extra branches might cause pipline stalls?
            // or add source direction to bfs queue so only have to do one
            // and then one more pass to then resolve before the list swap?
            for (di, p) in neighs.into_iter().enumerate() {
                let rdi = di + 2 & 0b11;
                if let Some(&neigh) = grid.get(p) {
                    // copy neighbours connection to it if known
                    if neigh >> rdi & 1 != 0 {
                        let bit = neigh >> rdi + 4 & 1;
                        grid[pos] |= 1 << di;
                        grid[pos] |= bit << di + 4;
                    }
                }
            }

            let knowns = grid[pos] & 0b0000_1111;
            match knowns.count_ones() {
                3 => {
                    grid[pos] |= 0b0000_1111;

                    // if only one connection, the unknown must be connected
                    // otherwise there are already two connections so
                    // the unknown isn't connected.
                    if (grid[pos] & 0b1111_0000).count_ones() == 1 {
                        grid[pos] |= !knowns << 4;
                    }
                }
                2 => {
                    let connected = grid[pos] & 0b1111_0000;
                    // if both are either 0 or 1 the others are known
                    if connected.count_ones() & 1 == 0 {
                        grid[pos] |= 0b0000_1111;
                    }
                    // if they are both 0 then the others are 1
                    if connected == 0 {
                        grid[pos] |= !knowns << 4;
                    }
                }
                _ => {}
            }

            let connected = grid[pos] & 0b1111_0000;
            if P2 && connected.count_ones() == 1 {
                let mut known = grid[pos] & 0b0000_1111;
                let (r, l) = root(grid, width, pos);
                let mut idx = known.trailing_ones();
                let mut pot = 0;
                let mut non_loops = 0;
                while idx < 4 {
                    if neighs[idx as usize] == r {
                        if l == count {
                            grid[pos] |= 0b0000_1111;
                            grid[pos] |= 1 << idx + 4;
                            return;
                        } else {
                            // this connection creates a loop so it is forbidden
                            grid[pos] |= 1 << idx;
                        }
                    } else {
                        pot = idx;
                        non_loops += 1;
                    }
                    known |= known + 1;
                    idx = known.trailing_ones();
                }

                if non_loops == 1 {
                    grid[pos] |= 0b0000_1111;
                    grid[pos] |= 1 << pot + 4;
                }

                // OPTIMISE: currently multiple pos can get into bfs list since has is reset so maybe fix this
                if !determined(grid[pos]) && !has[pos] {
                    has[pos] = true;
                    temp.push(pos);
                }
            }

            if grid[pos] != before {
                for p in neighs {
                    if let Some(&neigh) = grid.get(p) {
                        if !determined(neigh) && !has[p] {
                            has[p] = true;
                            temp.push(p);
                        }
                    }
                }
            }

            // currently not the best way to do this
            has[pos] = false;
        }

        [current, temp] = [temp, current];
    }
}

// pos must have known edge
#[inline]
fn root(grid: &[u8], width: usize, mut pos: usize) -> (usize, u32) {
    let sw = width.cast_signed();
    let neighs = [-sw, 1, sw, -1];

    let mut counter = 1;
    let mut b = grid[pos] & 0b1111_0000;
    while b != 0 {
        let di = b.trailing_zeros() - 4;
        let rdi = di + 2 & 0b11;
        pos = pos.wrapping_add_signed(neighs[di as usize]);
        b = grid[pos] & 0b1111_0000 & !(1 << rdi + 4);
        counter += 1;
    }

    (pos, counter)
}

#[inline]
fn time_to_print(grid: &[u8], width: usize) -> u64 {
    let mut total = 0;
    for (y, row) in grid.chunks_exact(width).enumerate() {
        for (x, &b) in row.iter().enumerate() {
            total += (1 + y as u64 + x as u64 * 1000) * COSTS[usize::from(b)];
        }
    }

    total
}

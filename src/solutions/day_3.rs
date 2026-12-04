use super::*;

pub fn solve(inp: &str) -> (u32, u32) {
    let grid = inp.as_bytes();
    let grid_width = ascii_square_side_l(grid.len());
    let width = grid_width + 1;

    let mut pos = Vec::with_capacity(2048);
    let mut row_offsets = vec![0; width];
    for (y, row) in grid.chunks_exact(width).enumerate() {
        row_offsets[y + 1] = row_offsets[y];
        let before = pos.len();
        simd_findall::<64, b'#'>(&mut pos, row);
        row_offsets[y + 1] += pos.len() - before;
    }

    let squares = atomic::AtomicU32::new(0);
    let squares2 = atomic::AtomicU32::new(0);

    // I am using this to make the work be initially distributed more evenly over the threads.
    // Since for every row we must check only rows below, this is similar to a typical loop
    // through all possible pairs so I can use a function I designed for this task.
    // Also since we check below and to the right, we can skip the last row as a square cannot fit below there.
    par::spawn_parallel_indexed_pair_iterator(grid_width - 1, |stream| {
        let mut l_sq = 0;
        let mut l_sq2 = 0;
        for (y, _) in stream {
            let st = row_offsets[y];
            let ed = row_offsets[y + 1];
            for &x in &pos[st..ed] {
                // until x - (y2 - y) < 0
                // y2 > x + y
                // therefore on last iteration: y2 = x + y
                for (y2, nrg) in row_offsets.windows(2).enumerate().take(x + y + 1).skip(y) {
                    let nrow = &pos[nrg[0]..nrg[1]];
                    let offset = nrow.partition_point(|&x2| x2 <= x);
                    for &x2 in nrow.iter().skip(offset) {                    
                        let s_v = ((y2 - y).cast_signed(), (x2 - x).cast_signed());
                        let r_v = (s_v.1, -s_v.0); // s_v is like a complex number. just multiplying by i to rotate by pi/2
                        let nx = x.wrapping_add_signed(r_v.1);
                        let ny = y.wrapping_add_signed(r_v.0);
                        let nnx = x2.wrapping_add_signed(r_v.1);
                        let nny = y2.wrapping_add_signed(r_v.0);

                        // loop already takes care of this
                        // y coordinate is too far down so just stop
                        // if nx >= grid_width {
                        //     break 'row;
                        // }
                    
                        // x coordinate is too far across so skip to next row
                        if nny >= grid_width {
                            break;
                        }
                        
                        if grid[ny * width + nx] == b'#' && grid[nny * width + nnx] == b'#' {
                            if s_v.0 == 0 {
                                l_sq += 1;
                            }
                            l_sq2 += 1;
                        }
                    }
                }
            }
        }

        squares.fetch_add(l_sq, atomic::Ordering::Relaxed);
        squares2.fetch_add(l_sq2, atomic::Ordering::Relaxed);
    });
    
    (squares.into_inner(), squares2.into_inner())
}


fn simd_findall<const SIMD_NW: usize, const VAL: u8>(output: &mut Vec<usize>, row: &[u8]) {
    let (v_bytes, bytes) = row.as_chunks::<SIMD_NW>();

    let mut pos = 0;
    for vbyte in v_bytes {
        let mut b_m = Simd::<u8, SIMD_NW>::from_slice(vbyte)
            .simd_eq(Simd::splat(VAL))
            .to_bitmask();
        while b_m != 0 {
            let offset = b_m.trailing_zeros() as usize;
            output.push(pos + offset);
            b_m &= b_m - 1;
        }
        pos += SIMD_NW;
    }

    for &byte in bytes {
        if byte == VAL {
            output.push(pos);
        }
        pos += 1;
    }    
}
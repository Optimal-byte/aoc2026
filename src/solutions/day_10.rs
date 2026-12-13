use super::*;

macro_rules! s_pos {
    ( $width:ident, $height:ident, $subgroup_w:ident, $grid_i:ident) => {
        ($height - 2) * $width + ($grid_i + 1) * $subgroup_w - 1
    };
}

// why? idk, the highest I've seen is 13
const ASTAR_BUCKETS: usize = 16;

pub fn solve(inp: &str) -> (u64, u64) {
    let grids: Vec<&[u8]> = inp.split_inclusive("\n\n").map(str::as_bytes).collect();

    par::spawn_parallel_iterator(&grids, |stream| {
        let mut current = Vec::new();
        let mut temp = Vec::new();

        let mut dist_tr = HashMap::new();
        let mut heuristic_map = Vec::new();
        let mut seen = Vec::new();
        let mut subgrid_map = Vec::new();
        let mut out = 1;
        let mut out2 = 1;

        for grid in stream {
            let mut grid = *grid;
            if grid[grid.len() - 2] == b'\n' {
                grid = &grid[..grid.len() - 1];
            }

            let width = grid.iter().position(|&b| b == b'\n').unwrap_or_default() + 1;
            let height = grid.len() / width;
            assert_eq!(
                width * height,
                grid.len(),
                "Grid doesn't divide evenly somehow"
            );

            let mut subtotal = 0;

            seen.resize(grid.len(), false);
            heuristic_map.resize(grid.len(), u16::MAX);

            let subgrid_w = grid[width + 2..2 * width]
                .iter()
                .position(|&b| b == b'@')
                .unwrap()
                + 1;
            let robot_n = (width - 2) / subgrid_w;
            let mut robots = [0; 12];

            for grid_i in 0..robot_n {
                robots[grid_i] = (width + grid_i * subgrid_w + 1) as u16;
                let s_pos = s_pos!(width, height, subgrid_w, grid_i);
                seen[s_pos] = true;
                current.push(s_pos);
                heuristic_map[s_pos] = 0;
                subtotal += dist_bfs(
                    grid,
                    &mut heuristic_map,
                    width,
                    &mut current,
                    &mut temp,
                    &mut seen,
                );
            }

            let sheight = height as u16;
            let ssubgrid_w = subgrid_w as u16;
            subgrid_map.extend(
                (0..sheight)
                    .flat_map(|y| (y * ssubgrid_w..(y + 1) * ssubgrid_w).cycle().take(width)),
            );
            let sub_sz = subgrid_w * height;

            let o2 = if robot_n == 2 {
                let mut buckets2 = std::array::from_fn(|_| Vec::new());
                let mut dists = vec![u16::MAX; sub_sz * sub_sz];
                
                a_star(
                    grid,
                    &subgrid_map,
                    sub_sz,
                    width as u16,
                    &heuristic_map,
                    &mut buckets2,
                    &mut dists,
                    [robots[0], robots[1]],
                )
            } else {
                let mut buckets12 = std::array::from_fn(|_| Vec::new());

                let h_map = make_good_heuristic(
                    grid,
                    &subgrid_map,
                    robot_n as u16,
                    width as u16,
                    sheight,
                    ssubgrid_w,
                    sub_sz,
                );

                a_star2(
                    grid,
                    &subgrid_map,
                    width as u16,
                    sub_sz,
                    &h_map,
                    &mut buckets12,
                    &mut dist_tr,
                    robot_n,
                    robots,
                )
            };

            seen.clear();
            heuristic_map.clear();
            subgrid_map.clear();

            out *= subtotal;
            out2 *= o2;
        }

        (out, out2)
    })
    .into_iter()
    .fold((1, 1), |(a1, a2), (p1, p2)| (a1 * p1, a2 * p2))
}

// goes from S to @ so I can easily create a distance map
fn dist_bfs<'a>(
    grid: &[u8],
    distances: &mut [u16],
    width: usize,
    mut current: &'a mut Vec<usize>,
    mut temp: &'a mut Vec<usize>,
    seen: &mut [bool],
) -> u64 {
    let mut d = 0;
    let sw = width.cast_signed();
    let dirs = [-sw, 1, sw, -1];
    let mut dist = 0;
    while !current.is_empty() {
        dist += 1;
        for pos in current.drain(..) {
            let neighs = dirs.map(|d| pos.wrapping_add_signed(d));
            for neigh in neighs {
                // no need to bounds check because # blocks robot from falling into the void
                if grid[neigh] != b'#' && !seen[neigh] {
                    distances[neigh] = dist;
                    if grid[neigh] == b'@' {
                        d = u64::from(dist);
                    }
                    seen[neigh] = true;
                    temp.push(neigh);
                }
            }
        }

        [current, temp] = [temp, current];
    }

    d
}

#[inline]
fn get_heuristic1([r1, r2]: [u16; 2], dist_map: &[u16]) -> u16 {
    dist_map[usize::from(r1)].max(dist_map[usize::from(r2)])
}

#[inline]
fn get_c_i([r1, r2]: [u16; 2], subgrid_sz: usize, sub_map: &[u16]) -> usize {
    usize::from(sub_map[usize::from(r1)]) + usize::from(sub_map[usize::from(r2)]) * subgrid_sz
}

// Only two robots so replacing Hashmap is viable and I don't need the better heuristic
fn a_star(
    grid: &[u8],
    sub_map: &[u16],
    subgrid_sz: usize,
    width: u16,
    heuristic_map: &[u16],
    buckets: &mut [Vec<(u16, [u16; 2])>; ASTAR_BUCKETS],
    dists: &mut Vec<u16>,
    start: [u16; 2],
) -> u64 {
    let sw = width.cast_signed();
    let dirs = [-sw, 1, sw, -1];

    let h0 = get_heuristic1(start, heuristic_map);
    dists[get_c_i(start, subgrid_sz, sub_map)] = 0;

    buckets[usize::from(h0) % ASTAR_BUCKETS].push((0, start));

    let mut f = usize::from(h0);
    loop {
        while let Some((d, robots)) = buckets[f % ASTAR_BUCKETS].pop() {
            if d > dists[get_c_i(robots, subgrid_sz, sub_map)] {
                continue;
            }
            if usize::from(d) == f {
                buckets.iter_mut().for_each(Vec::clear);
                dists.clear();
                return u64::from(d);
            }
            for dir in dirs {
                let mut next = [0; 2];
                for (&rob, n) in robots.iter().zip(next.iter_mut()) {
                    let neigh = rob.wrapping_add_signed(dir);
                    *n = if grid[usize::from(neigh)] != b'#' {
                        neigh
                    } else {
                        rob
                    };
                }
                if next == robots {
                    continue;
                }
                let nd = d + 1;
                let n_i = get_c_i(next, subgrid_sz, sub_map);
                if nd < dists[n_i] {
                    dists[n_i] = nd;
                    let h = get_heuristic1(next, heuristic_map);
                    if h != u16::MAX {
                        let nf = usize::from(h + nd);
                        buckets[nf % ASTAR_BUCKETS].push((nd, next));
                    }
                }
            }
        }

        f += 1;
    }
}

fn a_star2(
    grid: &[u8],
    sub_map: &[u16],
    width: u16,
    l: usize,
    heuristic_map: &[u16],
    buckets: &mut [Vec<(u16, [u16; 12])>; ASTAR_BUCKETS],
    dists: &mut HashMap<[u16; 12], u16>,
    robot_n: usize,
    start: [u16; 12],
) -> u64 {
    let sw = width.cast_signed();
    let dirs = [-sw, 1, sw, -1];

    let h0 = get_good_heuristic(&start, robot_n, heuristic_map, sub_map, l);
    dists.insert(start, 0);

    buckets[usize::from(h0) % ASTAR_BUCKETS].push((0, start));

    let mut f = usize::from(h0);
    loop {
        while let Some((d, robots)) = buckets[f % ASTAR_BUCKETS].pop() {
            if d > dists[&robots] {
                continue;
            }
            if usize::from(d) == f {
                buckets.iter_mut().for_each(Vec::clear);
                dists.clear();
                return u64::from(d);
            }
            for dir in dirs {
                let mut next = [0; 12];
                for (&rob, n) in robots[..robot_n].iter().zip(next.iter_mut()) {
                    let neigh = rob.wrapping_add_signed(dir);
                    *n = if grid[usize::from(neigh)] != b'#' {
                        neigh
                    } else {
                        rob
                    };
                }
                if next == robots {
                    continue;
                }
                let nd = d + 1;
                // let n_pckd = pack_robots(next, robot_n, sub_map);
                if dists.get(&next).is_none_or(|&s| s > nd) {
                    dists.insert(next, nd);
                    let h = get_good_heuristic(&next, robot_n, heuristic_map, sub_map, l);
                    if h != u16::MAX {
                        let nf = usize::from(h + nd);
                        buckets[nf % ASTAR_BUCKETS].push((nd, next));
                    }
                }
            }
        }
        f += 1;
    }
}

#[inline]
fn get_map_idx(a: u16, b: u16, l: usize, sub_map: &[u16]) -> usize {
    usize::from(sub_map[usize::from(a)]) * l + usize::from(sub_map[usize::from(b)])
}

// predecessors of p under move dir. I need this because simply going backwards with many robots
// is not the same as going forwards since some robots could have collided with the wall
// in the preceding move
#[inline]
fn preds(grid: &[u8], p: u16, dir: i16, out: &mut [u16; 2]) -> usize {
    let mut n = 0;
    let q = p.wrapping_add_signed(-dir);
    if grid[usize::from(q)] != b'#' {
        out[n] = q;
        n += 1;
    }
    if grid[usize::from(p.wrapping_add_signed(dir))] == b'#' {
        out[n] = p;
        n += 1;
    }
    n
}

// generate a distance map for a pair of robots
fn pair_table(
    grid: &[u8],
    sub_map: &[u16],
    grid_width: u16,
    sa: u16,
    sb: u16,
    l: usize,
    dist: &mut [u16],
) {
    let sw = grid_width.cast_signed();
    let dirs = [-sw, 1, sw, -1];
    let mut q = Vec::new();
    let mut temp = Vec::new();
    dist[get_map_idx(sa, sb, l, sub_map)] = 0;
    q.push((sa, sb));
    let mut d = 1;
    while !q.is_empty() {
        for (a, b) in q.drain(..) {
            for dir in dirs {
                let (mut pa, mut pb) = ([0u16; 2], [0u16; 2]);
                let ka = preds(grid, a, dir, &mut pa);
                let kb = preds(grid, b, dir, &mut pb);
                for &x in &pa[..ka] {
                    for &y in &pb[..kb] {
                        let i = get_map_idx(x, y, l, sub_map);
                        if dist[i] == u16::MAX {
                            dist[i] = d;
                            temp.push((x, y));
                        }
                    }
                }
            }
        }

        d += 1;
        [q, temp] = [temp, q];
    }
}

fn make_good_heuristic(
    grid: &[u8],
    sub_map: &[u16],
    robot_n: u16,
    width: u16,
    height: u16,
    subgrid_width: u16,
    l: usize,
) -> Vec<u16> {
    let pairs = robot_n * (robot_n - 1) / 2;
    let pair_map_sz = l * l;
    let mut pairh_map = vec![u16::MAX; pair_map_sz * usize::from(pairs)];
    let mut i = 0;
    for i_a in 0..robot_n - 1 {
        for i_b in i_a + 1..robot_n {
            let section = &mut pairh_map[i * pair_map_sz..(i + 1) * pair_map_sz];
            let sa = s_pos!(width, height, subgrid_width, i_a);
            let sb = s_pos!(width, height, subgrid_width, i_b);

            pair_table(grid, sub_map, width, sa, sb, l, section);
            i += 1;
        }
    }

    pairh_map
}

#[inline]
fn get_good_heuristic(robots: &[u16; 12], robot_n: usize, map: &[u16], sub_map: &[u16], l: usize) -> u16 {
    let l_2 = l * l;
    (0..robot_n - 1)
        .flat_map(|i_a| std::iter::repeat(i_a).zip(i_a + 1..robot_n))
        .zip(map.chunks_exact(l_2))
        .map(|((i_a, i_b), heur_sec)| {
            heur_sec[get_map_idx(
                robots[usize::from(i_a)],
                robots[usize::from(i_b)],
                l,
                sub_map,
            )]
        })
        .max()
        .unwrap()
}

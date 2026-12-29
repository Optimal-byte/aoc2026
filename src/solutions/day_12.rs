use super::*;

const GRID_S: usize = 19;
const HALF: usize = GRID_S / 2;
const GRID_W: usize = GRID_S + 1;
const GRID_A: usize = GRID_S * GRID_W;
const DIST_A: usize = GRID_A + 2 * GRID_W;

const SW: isize = GRID_W.cast_signed();
const DIRS: [isize; 4] = [-SW, 1, SW, -1];
const STARTS: [usize; 4] = [
    HALF,
    HALF * GRID_W + GRID_S - 1,
    (GRID_S - 1) * GRID_W + HALF,
    HALF * GRID_W,
];
const STARTS_G: [[usize; 2]; 4] = {
    let mut arr = [[0; _]; _];
    const_iter! {arr, i;
        arr[i] = [STARTS[i], i];
    }
    arr
};
const ENDS: [usize; 4] = {
    let mut arr = [0; _];
    const_iter! {arr, i;
        arr[i] = (STARTS[i] + GRID_W).wrapping_add_signed(DIRS[i]);
    }
    arr
};

const EXP_COUNT: usize = 9;
const CHUNK_SZ: usize = GRID_A * 2 + 14;

pub fn solve(inp: &str) -> u64 {
    let rooms = inp.as_bytes().chunks(CHUNK_SZ);

    let mut stack1 = Vec::new();

    let mut wmaps = [[[u64::MAX; 4]; 4]; 128];
    let mut rec_maps: [&[u8]; 128] = [&[]; 128];
    let mut ids = [0; 64];
    let mut id_l = 0;

    for room in rooms {
        let id = usize::from(room[6]);
        let mut dists = [u64::MAX; GRID_A];

        let r_m = &room[11..11 + GRID_A];
        let mundane = &room[12 + GRID_A..12 + 2 * GRID_A];

        let costs = pair_dfs(mundane, &mut stack1, &mut dists, STARTS);

        wmaps[id] = costs;
        rec_maps[id] = r_m;
        ids[id_l] = id;
        id_l += 1;
    }

    let ids = &ids[..id_l];

    let mut routes: [_; 128] = array::from_fn(|_| array::from_fn(|_| Vec::new()));
    let mut memo_mp = [[[u64::MAX; 6]; 128]; EXP_COUNT];

    par::spawn_parallel_iterator(ids, |stream| {
        let mut stack = Vec::new();
        let mut dists = [u64::MAX; DIST_A];
        let mut preds = [[usize::MAX; 2]; GRID_A];
        let mut outputs = Vec::new();

        for &id in stream {
            let mut routes = array::from_fn(|_| Vec::new());
            let costs = route_gen(
                rec_maps[id],
                &wmaps,
                &mut stack,
                &mut dists,
                &mut preds,
                &mut routes,
            );

            outputs.push((id, routes, costs));
        }

        outputs
    })
    .into_iter()
    .flatten()
    .for_each(|(id, route, costs)| {
        routes[id] = route;
        memo_mp[0][id] = costs;
    });

    const P_ID: usize = to_id(1, 3);
    const T_ID: usize = b'T' as usize;

    rec_solv(T_ID, P_ID, 8, &mut memo_mp, &routes) - 1
}

// convert pair to index
#[inline]
const fn to_id(d1: usize, d2: usize) -> usize {
    d1 * (7 - d1) / 2 + d2 - d1 - 1
}

fn rec_solv(
    id: usize,
    p_i: usize,
    depth: usize,
    memo: &mut [[[u64; 6]; 128]; EXP_COUNT],
    routes: &[[Vec<[u8; 2]>; 6]; 128],
) -> u64 {
    if memo[depth][id][p_i] != u64::MAX {
        return memo[depth][id][p_i];
    }
    let route = routes[id][p_i].as_slice();
    let mut total = 0;
    for sub_map in route {
        let [sub_id, sub_pi] = sub_map.map(usize::from);
        total += rec_solv(sub_id, sub_pi, depth - 1, memo, routes);
    }
    
    memo[depth][id][p_i] = total;
    total
}

fn dfs(mundane: &[u8], stack: &mut Vec<usize>, dists: &mut [u64; GRID_A], source: usize) {
    stack.push(source);
    // start at one to be consistent
    // (distance to get to adjacent entrance rather than entrance in same room)
    dists[source] = 1;
    while let Some(pos) = stack.pop() {
        for dir in DIRS {
            let n_pos = pos.wrapping_add_signed(dir);
            if n_pos < GRID_A && mundane[n_pos] == b'.' && dists[n_pos] == u64::MAX {
                dists[n_pos] = dists[pos] + 1;
                stack.push(n_pos);
            }
        }
    }
}

fn pair_dfs(
    mundane: &[u8],
    stack: &mut Vec<usize>,
    dists: &mut [u64; GRID_A],
    sources: [usize; 4],
) -> [[u64; 4]; 4] {
    let mut costs = [[u64::MAX; 4]; 4];
    for (i, &source) in sources[..3].iter().enumerate() {
        costs[i][i] = 1;
        dfs(mundane, stack, dists, source);
        for j in i + 1..4 {
            let pj = sources[j];
            let d = dists[pj];
            costs[i][j] = d;
            costs[j][i] = d;
        }
        dists.fill(u64::MAX);
    }
    costs[3][3] = 1;

    costs
}

fn dfs_w(
    room: &[u8],
    w_map: &[[[u64; 4]; 4]; 128],
    stack: &mut Vec<[usize; 2]>,
    dists: &mut [u64; DIST_A],
    preds: &mut [[usize; 2]; GRID_A],
    source: [usize; 2],
) {
    stack.push(source);
    dists[source[0] + GRID_W] = 0;
    while let Some([p, d]) = stack.pop() {
        let cost = dists[p + GRID_W];
        let neighs = w_map[usize::from(room[p])][d];
        for (di, neigh_c) in neighs.into_iter().enumerate() {
            if (d == di) | (neigh_c == u64::MAX) {
                continue;
            }
            
            // fun trick to flip direction index
            let rdi = di ^ 2;
            let next = [p.wrapping_add_signed(DIRS[di]), rdi];

            // Only one way to each node so I don't have to check previous distance
            let n_cost = cost + neigh_c;
            dists[next[0].wrapping_add(GRID_W)] = n_cost;
            if next[0] < GRID_A {
                preds[next[0]] = [p, di];
                stack.push(next);
            }
        }
    }
}

fn route_gen(
    room: &[u8],
    w_map: &[[[u64; 4]; 4]; 128],
    stack: &mut Vec<[usize; 2]>,
    dists: &mut [u64; DIST_A],
    preds: &mut [[usize; 2]; GRID_A],
    routes: &mut [Vec<[u8; 2]>; 6],
) -> [u64; 6] {
    let mut costs = [u64::MAX; 6];
    let mut k = 0;
    for (i, &source) in STARTS_G[..3].iter().enumerate() {
        dfs_w(room, w_map, stack, dists, preds, source);
        for j in i + 1..4 {
            let d = dists[ENDS[j]];
            costs[k] = d;

            // build route by running back
            if d != u64::MAX {
                let [pj, dj] = STARTS_G[j];
                let route = &mut routes[k];
                // estimate of route length
                route.reserve(32);

                let mut pos = pj;
                let mut prev_c = room[pj];
                let mut prev_d = dj;
                while pos != source[0] {
                    let [n_c, n_d] = preds[pos];
                    let d = n_d ^ 2;

                    let [d1, d2] = [d.min(prev_d), d.max(prev_d)];
                    let p_i = to_id(d1, d2) as u8;
                    route.push([prev_c, p_i]);

                    pos = n_c;
                    prev_d = n_d;
                    prev_c = room[n_c];
                }
                let d = source[1];

                let [d1, d2] = [d.min(prev_d), d.max(prev_d)];
                let p_i = to_id(d1, d2) as u8;
                route.push([prev_c, p_i]);
            }

            k += 1;
        }
        // reset for next ones
        for end in ENDS {
            dists[end] = u64::MAX;
        }
    }

    costs
}

use super::*;

const GRID_S: usize = 19;
const HALF: usize = GRID_S / 2;
const GRID_W: usize = GRID_S + 1;
const GRID_A: usize = GRID_S * GRID_W;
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

pub fn solve(inp: &str) -> u64 {
    let mut sections = inp.split("Room").map(str::as_bytes);
    sections.next();
    let mut stack1 = Vec::new();
    let mut stack2 = Vec::new();
    
    let mut wmaps = [[[u64::MAX; 4]; 4]; 128];
    let mut wmaps2 = [[[u64::MAX; 4]; 4]; 128];
    let mut rec_maps: [&[u8]; 128] = [&[]; 128];
    
    for section in sections {
        let id = usize::from(section[2]);
        let mut dists = [u64::MAX; GRID_A];

        let r_m = &section[7..7 + GRID_A];
        let mundane = &section[8 + GRID_A..8 + 2 * GRID_A];

        let costs = pair_dfs(mundane, &mut stack1, &mut dists, STARTS);

        wmaps[id] = costs;
        rec_maps[id] = r_m;
    }

    let mut graph = [[[0; 4]; 4]; GRID_A];
    for _ in 0..8 {
        for (id, &rec_grid) in rec_maps.iter().enumerate() {
            if rec_grid.is_empty() {
                continue;
            }
            for (e, &f) in graph.iter_mut().zip(rec_grid) {
                *e = wmaps[usize::from(f)];
            }

            let mut dists = [[u64::MAX; 4]; GRID_A];
            let weights = pair_dfs_w(&graph, &mut stack2, &mut dists, STARTS_G);

            wmaps2[id] = weights;
        }
        [wmaps, wmaps2] = [wmaps2, wmaps];
    }

    let t_id = usize::from(b'T');
    for (e, &f) in graph.iter_mut().zip(rec_maps[t_id]) {
        *e = wmaps[usize::from(f)];
    }
    let mut dists = [[u64::MAX; 4]; GRID_A];
    dfs_w(&graph, &mut stack2, &mut dists, [STARTS[3], 3]);

    let out = dists[STARTS[1]][1];

    out
}

fn dfs(
    mundane: &[u8],
    stack: &mut Vec<usize>,
    dists: &mut [u64; GRID_A],
    source: usize,
) {
    stack.push(source);
    dists[source] = 0;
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

fn dfs_w(
    graph: &[[[u64; 4]; 4]; GRID_A],
    stack: &mut Vec<(u64, [usize; 2])>,
    dists: &mut [[u64; 4]; GRID_A],
    source: [usize; 2],
) {
    stack.push((0, source));
    while let Some((cost, pos)) = stack.pop() {
        let neighs = graph[pos[0]][pos[1]];
        for (di, neigh_c) in neighs.into_iter().enumerate() {
            if neigh_c == u64::MAX {
                continue;
            }

            let next = if di == pos[1] {
                let rdi = (di + 2) & 3;
                [pos[0].wrapping_add_signed(DIRS[di]), rdi]
            } else {
                [pos[0], di]
            };

            if next[0] < GRID_A {
                let nd = cost + neigh_c;
                if nd < dists[next[0]][next[1]] {
                    dists[next[0]][next[1]] = nd;
                    stack.push((nd, next));
                }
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
        for j in i+1..4 {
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

fn pair_dfs_w(
    graph: &[[[u64; 4]; 4]; GRID_A],
    stack: &mut Vec<(u64, [usize; 2])>,
    dists: &mut [[u64; 4]; GRID_A],
    sources: [[usize; 2]; 4],
) -> [[u64; 4]; 4] {
    let mut costs = [[u64::MAX; 4]; 4];
    for (i, &source) in sources[..3].iter().enumerate() {
        costs[i][i] = 1;
        dfs_w(graph, stack, dists, source);
        for j in i+1..4 {
            let [pj, dj] = sources[j];
            let d = dists[pj][dj];
            costs[i][j] = d;
            costs[j][i] = d;
        }
        dists.fill([u64::MAX; 4]);
    }
    costs[3][3] = 1;

    costs
}
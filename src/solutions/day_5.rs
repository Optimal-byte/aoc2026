use super::*;

// I had to make the replace LUT seperately since it is quite big
// const fn replace(n: usize, from: usize, to: usize) -> u16 {
//     let d1 = n % 10;
//     let d2 = (n / 10) % 10;
//     let d3 = (n / 100) % 10;
//     let d4 = (n / 1000) % 10;

//     let b10_map = (d1 == from) as isize
//         + (n >= 10 && d2 == from) as isize * 10
//         + (n >= 100 && d3 == from) as isize * 100
//         + (n >= 1000 && d4 == from) as isize * 1000;

//     let res = n.wrapping_add_signed((to.cast_signed() - from.cast_signed()) * b10_map);
//     if res > 10_000 {
//         10_000
//     } else {
//         res as u16
//     }
// }
//
const REPLACE_LUT: &[[[[u8; 2]; 10_000]; 10]; 10] = {
    let lut = include_bytes!("REPLACE_LUT_D5");
    lut.as_chunks::<2>()
        .0
        .as_chunks::<10_000>()
        .0
        .as_chunks::<10>()
        .0
        .as_array()
        .unwrap()
};

const OCTAL_LUT: [u16; 10_000] = {
    let mut arr = [0; 10_000];
    const_iter! {arr, i;
        arr[i] = octal(i);
    }

    arr
};

const fn octal(n: usize) -> u16 {
    let d1 = n & 0b111;
    let d2 = n >> 3 & 0b111;
    let d3 = n >> 6 & 0b111;
    let d4 = n >> 9 & 0b111;
    let d5 = n >> 12;

    let res = d1 + d2 * 10 + d3 * 100 + d4 * 1000 + d5 * 10_000;
    if res > 10_000 { 10_000 } else { res as u16 }
}

const S_W: usize = 32;

pub fn solve(inp: &str) -> (u32, u32) {
    let mut buttons = [FunButton::Del; 9];
    inp.split('[')
        .skip(1)
        .map(str::as_bytes)
        .zip(buttons.iter_mut())
        .for_each(|(button, e)| *e = FunButton::new(&button[..button.len() - 2]));

    let mut bfs_a = [0; 10_001usize.next_multiple_of(S_W)];
    let mut r = 0..1;

    let mut seen = [false; 10_001];
    seen[0] = true;
    seen[10_000] = true;

    let mut p1_o = 0;
    let mut counter = 0;
    while !r.is_empty() {
        let (bef, empty) = bfs_a.split_at_mut(r.end);
        let lvl = &bef[r.start..];

        let mut n_l = 0;
        for button in buttons.iter() {
            button.execute(lvl, empty, &mut seen, &mut n_l);
        }

        r.start = r.end;
        r.end += n_l;
        counter += 1;
        if counter == 3 {
            p1_o = r.end;
        }
    }

    // get rid of potential junk
    bfs_a[r.end] = 0;

    let (cs, rem) = bfs_a[..p1_o].as_chunks::<S_W>();

    // just adding up all reachable numbers
    let out = cs
        .iter()
        .fold(Simd::splat(0u32), |acc, n_v| {
            acc + Simd::from_array(*n_v).cast()
        })
        .reduce_sum() + rem.iter().map(|&n| u32::from(n)).sum::<u32>();

    let out2 = bfs_a
        .as_chunks::<S_W>()
        .0
        .iter()
        .fold(Simd::splat(0u32), |acc, n_v| {
            acc + Simd::from_array(*n_v).cast()
        })
        .reduce_sum();

    (out, out2)
}

#[derive(Clone, Copy)]
enum FunButton {
    Number(u32),
    Mul(u32),
    Div(u64),
    Replace(&'static [[u8; 2]; 10_000]),
    Octal,
    Del,
}

#[inline]
fn magic(div: u16) -> u64 {
    assert!(div != 0, "Cannot divide by 0");

    u64::from(u32::MAX.div_ceil(u32::from(div)))
}

#[inline]
fn div_magic(c: u16, m: u64) -> u16 {
    //      a       b
    // x            c
    // ---------------
    // a*c << 1 + b*c
    //
    // then >> 2
    
    // fits into 64 bit mul so yay
    ((m * u64::from(c)) >> 32) as u16
}

impl FunButton {
    #[inline]
    fn new(button: &[u8]) -> Self {
        match button[0] {
            b'o' => Self::Octal,
            b'b' => Self::Del,
            b'*' => Self::Mul(u32::from(button[1] - b'0')),
            b'/' => Self::Div(magic(u16::from(button[1] - b'0'))),
            _ if button.len() == 1 => Self::Number(u32::from(button[0] - b'0')),
            _ => Self::Replace(
                &REPLACE_LUT[usize::from(button[0] - b'0')][usize::from(button[3] - b'0')],
            ),
        }
    }

    #[inline]
    fn execute(&self, ns: &[u16], empty: &mut [u16], seen: &mut [bool; 10_001], n_l: &mut usize) {
        macro_rules! simd_and_rem_loop {
            ( $width:literal, $v_name:ident = $v_cap:expr, $name:ident = $cap:expr, |$v:ident| $v_expr:expr, |$r:ident| $s_expr:expr ) => {
                let $v_name = $v_cap;
                let $name = $cap;
                let (vs, rs) = ns.as_chunks::<$width>();
                for v in vs {
                    let $v = Simd::<u16, $width>::from_slice(v);
                    let res = $v_expr;
                    for n in res.to_array() {
                        add_t(n, empty, seen, n_l);
                    }
                }
                for &$r in rs {
                    let n = $s_expr;
                    add_t(n, empty, seen, n_l);
                }
            };
        }
        match self {
            &FunButton::Number(b) => {
                simd_and_rem_loop!{
                    16,
                    v_b = u32x16::splat(b),
                    b = b,
                    |v| (v.cast() * Simd::splat(10u32) + v_b).simd_min(Simd::splat(10_000)).cast(),
                    |r| (u32::from(r) * 10 + b).min(10_000) as u16
                };
            },
            &FunButton::Mul(b) => {
                simd_and_rem_loop!{
                    16,
                    v_b = u32x16::splat(b),
                    b = b,
                    |v| (v.cast() * v_b).simd_min(Simd::splat(10_000)).cast(),
                    |r| (u32::from(r) * b).min(10_000) as u16
                }
            },
            &FunButton::Div(m) => {
                simd_and_rem_loop!{
                    8,
                    m_v = u64x8::splat(m),
                    m = m,
                    |v| (v.cast() * m_v >> 32).cast(),
                    |r| div_magic(r, m)
                }
            },
            &FunButton::Replace(map) => {
                for &n in ns {
                    let n = u16::from_le_bytes(map[usize::from(n)]);
                    add_t(n, empty, seen, n_l);
                }
            },
            FunButton::Octal => {
                simd_and_rem_loop!{
                    32,
                    _a = (),
                    _b = (),
                    |v| u16x32::gather_or_default(&OCTAL_LUT, v.cast()),
                    |r| OCTAL_LUT[usize::from(r)]
                }
            },
            // division by 10 will be optimised by compiler
            FunButton::Del => {
                simd_and_rem_loop!{
                    32,
                    v_10 = Simd::splat(10),
                    _a = (),
                    |v| v / v_10,
                    |r| r / 10
                }
            },
        }
    }
}

#[inline]
fn add_t(n: u16, empty: &mut [u16], seen: &mut [bool; 10_001], n_l: &mut usize) {
    empty[*n_l] = n;
    *n_l += usize::from(!seen[usize::from(n)]);
    seen[usize::from(n)] = true;
}

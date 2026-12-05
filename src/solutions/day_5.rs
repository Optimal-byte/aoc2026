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

const OCTAL_LUT: [u32; 10_000] = {
    let mut arr = [0; 10_000];
    const_iter! {arr, i;
        arr[i] = octal(i);
    }
    
    arr
};

const fn octal(n: usize) -> u32 {
    let d1 = n & 0b111;
    let d2 = n >> 3 & 0b111;
    let d3 = n >> 6 & 0b111;
    let d4 = n >> 9 & 0b111;
    let d5 = n >> 12;

    let res = d1 + d2 * 10 + d3 * 100 + d4 * 1000 + d5 * 10_000;
    if res > 10_000 {
        10_000
    } else {
        res as u32
    }
}


pub fn solve(inp: &str) -> (usize, usize) {
    let mut buttons = Vec::with_capacity(16);
    for button in inp.split('[').skip(1).map(str::as_bytes) {
        buttons.push(FunButton::new(&button[..button.len() - 2]));
    }

    let mut level = Vec::with_capacity(256);
    let mut temp = Vec::with_capacity(256);
    let mut seen = [false; 10_000];
    level.push(0);
    seen[0] = true;

    let mut out = 0;

    let mut counter = 0;
    while !level.is_empty() {
        for n in level.drain(..) {
            for button in buttons.iter() {
                let n_n = button.execute(n);
                if n_n < 10_000 && !seen[n_n as usize] {
                    temp.push(n_n);
                    seen[n_n as usize] = true;
                }
            }
        }

        [level, temp] = [temp, level];
        counter += 1;
        if counter == 3 {
            out = seen
                .iter()
                .enumerate()
                .filter_map(|(i, b)| b.then_some(i))
                .sum();
        }
    }

    let out2 = seen
        .iter()
        .enumerate()
        .filter_map(|(i, b)| b.then_some(i))
        .sum();

    (out, out2)
}

enum FunButton {
    Number(u8),
    Mul(u8),
    Div(u64),
    Replace(&'static [[u8; 2]; 10_000]),
    Octal,
    Del,
}

#[inline]
fn magic(div: u32) -> u64 {
    assert!(div != 0, "Cannot divide by 0");

    u64::MAX.div_ceil(u64::from(div))
}

#[inline]
fn div_magic(c: u32, m: u64) -> u32 {
    //      a       b
    // x            c
    // ---------------
    // a*c << 1 + b*c
    //
    // then >> 2

    let lower = (m & u64::from(u32::MAX)) * u64::from(c) >> 32; // b * c >> 1
    let upper = (m >> 32) * u64::from(c); // a * c
    // upper + lower = [ab]*[c] >> 1
    (upper + lower >> 32) as u32
}

impl FunButton {
    #[inline]
    fn new(button: &[u8]) -> Self {
        match button[0] {
            b'o' => Self::Octal,
            b'b' => Self::Del,
            b'*' => Self::Mul(button[1] - b'0'),
            b'/' => Self::Div(magic(u32::from(button[1] - b'0'))),
            _ if button.len() == 1 => Self::Number(button[0] - b'0'),
            _ => Self::Replace(
                &REPLACE_LUT[usize::from(button[0] - b'0')][usize::from(button[3] - b'0')],
            ),
        }
    }

    #[inline]
    fn execute(&self, n: u32) -> u32 {
        match self {
            FunButton::Number(b) => n * 10 + u32::from(*b),
            FunButton::Mul(b) => n * u32::from(*b),
            FunButton::Div(m) => div_magic(n, *m),
            FunButton::Replace(map) => u32::from(u16::from_le_bytes(map[n as usize])),
            FunButton::Octal => OCTAL_LUT[n as usize],
            FunButton::Del => n / 10,
        }
    }
}

use super::*;

const SZ: usize = 1000;
const ASCII_OFF: u16 = 111 * b'0' as u16;
const B10_CONV: u16x4 = u16x4::from_array([100, 10, 1, 0]);
const B10_VV: u16x32 = u16x32::from_array([
    100, 10, 1, 0, 100, 10, 1, 0, 100, 10, 1, 0, 100, 10, 1, 0, 100, 10, 1, 0, 100, 10, 1, 0, 100,
    10, 1, 0, 100, 10, 1, 0,
]);

pub fn solve(inp: &str) -> (u32, u32) {
    let inp = inp.as_bytes();

    let mut count = [0u16; SZ];

    let chunks = inp.as_chunks::<4>().0;
    let (cc, rem) = chunks.as_chunks::<8>();

    for v_chunk in cc {
        let v = u8x32::from_slice(v_chunk.as_flattened());
        let m = v.cast() * B10_VV;

        let a1 = usize::from(m.extract::<0, 4>().reduce_sum() - ASCII_OFF);
        let a2 = usize::from(m.extract::<4, 4>().reduce_sum() - ASCII_OFF);
        let a3 = usize::from(m.extract::<8, 4>().reduce_sum() - ASCII_OFF);
        let a4 = usize::from(m.extract::<12, 4>().reduce_sum() - ASCII_OFF);
        let a5 = usize::from(m.extract::<16, 4>().reduce_sum() - ASCII_OFF);
        let a6 = usize::from(m.extract::<20, 4>().reduce_sum() - ASCII_OFF);
        let a7 = usize::from(m.extract::<24, 4>().reduce_sum() - ASCII_OFF);
        let a8 = usize::from(m.extract::<28, 4>().reduce_sum() - ASCII_OFF);

        count[a1] += 1;
        count[a2] += 1;
        count[a3] += 1;
        count[a4] += 1;
        count[a5] += 1;
        count[a6] += 1;
        count[a7] += 1;
        count[a8] += 1;
    }

    for chunk in rem {
        let n = usize::from((u8x4::from_slice(chunk).cast() * B10_CONV).reduce_sum() - ASCII_OFF);
        count[n] += 1;
    }

    get_mx_mn(&count)
}

// nothing fancy here. This simple implementation is faster than using select_nth_unstable 
#[inline]
fn get_mx_mn(count: &[u16; SZ]) -> (u32, u32) {
    let mut mx = [0u32; 3];
    let mut mn = [u32::MAX; 3];
    
    for (n, &c) in count.iter().enumerate() {
        if c == 0 {
            continue;
        }
        
        let k = u32::from(c) << 16 | n as u32;
        if k > mx[2] {
            mx[2] = k;
            if mx[2] > mx[1] {
                mx.swap(1, 2);
            }
            if mx[1] > mx[0] {
                mx.swap(0, 1);
            }
        }
        if k < mn[2] {
            mn[2] = k;
            if mn[2] < mn[1] {
                mn.swap(1, 2);
            }
            if mn[1] < mn[0] {
                mn.swap(0, 1);
            }
        }
    }

    let f = |[a, b, c]: [u32; 3]| (a & 0xffff) * (b & 0xffff) * (c & 0xffff);
    
    (f(mx), f(mn))
}

use super::*;

const SZ: usize = 1000;
const ASCII_OFF: u16 = 111 * b'0' as u16;
const B10_CONV: u16x4 = u16x4::from_array([100, 10, 1, 0]);
const B10_VV: u16x64 = u16x64::from_array([
    100, 10, 1, 0, 100, 10, 1, 0, 100, 10, 1, 0, 100, 10, 1, 0, 100, 10, 1, 0, 100, 10, 1, 0, 100,
    10, 1, 0, 100, 10, 1, 0, 100, 10, 1, 0, 100, 10, 1, 0, 100, 10, 1, 0, 100, 10, 1, 0, 100, 10,
    1, 0, 100, 10, 1, 0, 100, 10, 1, 0, 100, 10, 1, 0,
]);

pub fn solve(inp: &str) -> (u32, u32) {
    let inp = inp.as_bytes();

    let mut count = [0u16; SZ];

    let chunks = inp.as_chunks::<4>().0;
    let (cc, rem) = chunks.as_chunks::<16>();

    for v_chunk in cc {
        let v = u8x64::from_slice(v_chunk.as_flattened());
        let m = v.cast() * B10_VV;

        let (m1, m2) = (m.extract::<0, 32>(), m.extract::<32, 32>());
        let (m3, m4) = m1.deinterleave(m2);
        let (m5, m6) = m3.deinterleave(m4);
        let r = m5 + m6;
        let (r1, r2) = (r.extract::<0, 16>(), r.extract::<16, 16>());
        let r = r1 + r2 - Simd::splat(ASCII_OFF);

        for a in r.to_array() {
            count[usize::from(a)] += 1;
        }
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

//! ScsCityHash.cs: CityHash64 as Google's CityHash 1.0.3 computes it, the hash a HashFS archive addresses each path by.

const K0: u64 = 0xc3a5c85c97cb3127;
const K1: u64 = 0xb492b66fbe98f273;
const K2: u64 = 0x9ae16a3b2f90404f;
const K3: u64 = 0xc949d7c7509e6557;
const K_MUL: u64 = 0x9ddfea08eb382d69;

pub fn of(s: &[u8]) -> u64 {
    let n = s.len();
    if n <= 16 {
        return len0_to16(s);
    }
    if n <= 32 {
        return len17_to32(s);
    }
    if n <= 64 {
        return len33_to64(s);
    }

    let mut x = f64(s, n - 40);
    let mut y = f64(s, n - 16).wrapping_add(f64(s, n - 56));
    let mut z = len16(f64(s, n - 48).wrapping_add(n as u64), f64(s, n - 24));
    let (mut v1, mut v2) = weak(s, n - 64, n as u64, z);
    let (mut w1, mut w2) = weak(s, n - 32, y.wrapping_add(K1), x);
    x = x.wrapping_mul(K1).wrapping_add(f64(s, 0));

    let mut left = (n - 1) & !63;
    let mut at = 0;
    loop {
        x = rot(x.wrapping_add(y).wrapping_add(v1).wrapping_add(f64(s, at + 8)), 37).wrapping_mul(K1);
        y = rot(y.wrapping_add(v2).wrapping_add(f64(s, at + 48)), 42).wrapping_mul(K1);
        x ^= w2;
        y = y.wrapping_add(v1.wrapping_add(f64(s, at + 40)));
        z = rot(z.wrapping_add(w1), 33).wrapping_mul(K1);
        (v1, v2) = weak(s, at, v2.wrapping_mul(K1), x.wrapping_add(w1));
        (w1, w2) = weak(s, at + 32, z.wrapping_add(w2), y.wrapping_add(f64(s, at + 16)));
        std::mem::swap(&mut z, &mut x);
        at += 64;
        left -= 64;
        if left == 0 {
            break;
        }
    }

    len16(
        len16(v1, w1).wrapping_add(shift_mix(y).wrapping_mul(K1)).wrapping_add(z),
        len16(v2, w2).wrapping_add(x),
    )
}

fn len0_to16(s: &[u8]) -> u64 {
    let n = s.len();
    if n > 8 {
        let a = f64(s, 0);
        let b = f64(s, n - 8);
        return len16(a, rot(b.wrapping_add(n as u64), n as u32)) ^ b;
    }
    if n >= 4 {
        return len16((n as u64).wrapping_add((f32(s, 0) as u64) << 3), f32(s, n - 4) as u64);
    }
    if n == 0 {
        return K2;
    }
    let y = s[0] as u32 + ((s[n >> 1] as u32) << 8);
    let z = n as u32 + ((s[n - 1] as u32) << 2);
    shift_mix((y as u64).wrapping_mul(K2) ^ (z as u64).wrapping_mul(K3)).wrapping_mul(K2)
}

fn len17_to32(s: &[u8]) -> u64 {
    let n = s.len();
    let a = f64(s, 0).wrapping_mul(K1);
    let b = f64(s, 8);
    let c = f64(s, n - 8).wrapping_mul(K2);
    let d = f64(s, n - 16).wrapping_mul(K0);
    len16(
        rot(a.wrapping_sub(b), 43).wrapping_add(rot(c, 30)).wrapping_add(d),
        a.wrapping_add(rot(b ^ K3, 20)).wrapping_sub(c).wrapping_add(n as u64),
    )
}

fn len33_to64(s: &[u8]) -> u64 {
    let n = s.len();
    let mut z = f64(s, 24);
    let mut a = f64(s, 0).wrapping_add((n as u64).wrapping_add(f64(s, n - 16)).wrapping_mul(K0));
    let mut b = rot(a.wrapping_add(z), 52);
    let mut c = rot(a, 37);
    a = a.wrapping_add(f64(s, 8));
    c = c.wrapping_add(rot(a, 7));
    a = a.wrapping_add(f64(s, 16));
    let vf = a.wrapping_add(z);
    let vs = b.wrapping_add(rot(a, 31)).wrapping_add(c);

    a = f64(s, 16).wrapping_add(f64(s, n - 32));
    z = f64(s, n - 8);
    b = rot(a.wrapping_add(z), 52);
    c = rot(a, 37);
    a = a.wrapping_add(f64(s, n - 24));
    c = c.wrapping_add(rot(a, 7));
    a = a.wrapping_add(f64(s, n - 16));
    let wf = a.wrapping_add(z);
    let ws = b.wrapping_add(rot(a, 31)).wrapping_add(c);

    let r = shift_mix(vf.wrapping_add(ws).wrapping_mul(K2).wrapping_add(wf.wrapping_add(vs).wrapping_mul(K0)));
    shift_mix(r.wrapping_mul(K0).wrapping_add(vs)).wrapping_mul(K2)
}

fn weak(s: &[u8], at: usize, a: u64, b: u64) -> (u64, u64) {
    let (w, x, y, z) = (f64(s, at), f64(s, at + 8), f64(s, at + 16), f64(s, at + 24));
    let mut a = a.wrapping_add(w);
    let mut b = rot(b.wrapping_add(a).wrapping_add(z), 21);
    let c = a;
    a = a.wrapping_add(x);
    a = a.wrapping_add(y);
    b = b.wrapping_add(rot(a, 44));
    (a.wrapping_add(z), b.wrapping_add(c))
}

fn len16(u: u64, v: u64) -> u64 {
    let mut a = (u ^ v).wrapping_mul(K_MUL);
    a ^= a >> 47;
    let mut b = (v ^ a).wrapping_mul(K_MUL);
    b ^= b >> 47;
    b.wrapping_mul(K_MUL)
}

fn shift_mix(v: u64) -> u64 {
    v ^ (v >> 47)
}

fn rot(v: u64, by: u32) -> u64 {
    v.rotate_right(by)
}

fn f64(s: &[u8], at: usize) -> u64 {
    f32(s, at) as u64 | (f32(s, at + 4) as u64) << 32
}

fn f32(s: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([s[at], s[at + 1], s[at + 2], s[at + 3]])
}

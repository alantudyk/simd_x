fn main() {
    use std::cmp::Ordering;

    fn cmp_u32(a: u32, b: u32) -> Ordering {
        let x = a ^ b;
        let mut r = [(0, 0); 32];
        for i in 0..32 {
            r[i] = ((x >> i) & 1, (a >> i) & 1)
        }
        let mut k = 1;
        for _ in 0..5 {
            for i in (0..32).step_by(k * 2) {
                let (l, h) = (r[i], r[i + k]);
                r[i] = (l.0 | h.0, (!h.0 & l.1) | (h.0 & h.1))
            }
            k *= 2
        }
        match r[0] {
            (1, 0) => Ordering::Less,
            (1, 1) => Ordering::Greater,
              _    => Ordering::Equal,
        }
    }

    fn cmp_i32(a: i32, b: i32) -> Ordering {
        let f = |x: i32| x as u32 ^ (1_u32 << 31);
        cmp_u32(f(a), f(b))
    }

    assert_eq!(cmp_u32(3, 4), 3.cmp(&4));
    assert_eq!(cmp_u32(3, 3), 3.cmp(&3));
    assert_eq!(cmp_u32(4, 3), 4.cmp(&3));
    assert_eq!(cmp_i32( 3, -4),  3.cmp(&-4));
    assert_eq!(cmp_i32(-4, -4), (-4).cmp(&-4));
    assert_eq!(cmp_i32(-4,  3), (-4).cmp( &3));
}

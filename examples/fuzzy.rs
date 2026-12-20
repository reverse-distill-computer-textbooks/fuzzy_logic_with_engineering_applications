fn compose(a: [u32; 4], b: [u32; 4]) -> [u32; 4] {
    std::array::from_fn(|ix| {
        let (i, j) = (ix / 2, ix % 2);
        (0..2).map(|k| a[2 * i + k].min(b[2 * k + j])).max().unwrap()
    })
}

fn centroid(h: u32, c: u32) -> Option<(u32, u32)> {
    let (mut num, mut den) = (0, 0);
    for x in 0..=4 {
        let w = h.min(4 - x).max(c.min(x));
        num += x * w;
        den += w;
    }
    (den != 0).then_some((num, den))
}

fn digits(n: u32) -> [u32; 4] {
    std::array::from_fn(|i| (n / 3_u32.pow(i as u32)) % 3)
}

fn main() {
    let mut cuts = 0;
    for a in (0..81).map(digits) {
        for b in (0..81).map(digits) {
            let out = compose(a, b);
            for i in 0..2 {
                for j in 0..2 {
                    for t in 1..=2 {
                        let expected = (a[2 * i] >= t && b[j] >= t)
                            || (a[2 * i + 1] >= t && b[2 + j] >= t);
                        assert_eq!(out[2 * i + j] >= t, expected);
                        cuts += 1;
                    }
                }
            }
        }
    }
    for h in 0..=4 {
        for c in 0..=4 {
            let (mut num, mut den) = (0, 0);
            for x in 0..=4 {
                for y in 1..=4 {
                    if (y <= h && x + y <= 4) || (y <= c && y <= x) {
                        num += x;
                        den += 1;
                    }
                }
            }
            assert_eq!(centroid(h, c), (den != 0).then_some((num, den)));
        }
    }
    let (num, den) = centroid(1, 3).unwrap();
    println!("cuts={cuts} centroid_fixtures=25 example={num}/{den}");
}

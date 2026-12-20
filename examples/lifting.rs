use std::collections::HashSet;

fn lift(a: i64, b: i64) -> (i64, i64) {
    let d = b - a;
    (a + d.div_euclid(2), d)
}

fn undo(s: i64, d: i64) -> (i64, i64) {
    let a = s - d.div_euclid(2);
    (a, a + d)
}

fn main() {
    let mut seen = HashSet::new();
    for a in -64i64..64 {
        for b in -64i64..64 {
            let (s, d) = lift(a, b);
            assert_eq!(s, (a + b).div_euclid(2));
            assert_eq!(a + d, b);
            assert_eq!(undo(s, d), (a, b));
            assert!(seen.insert((s, d)));
        }
    }
    assert_eq!(seen.len(), 128 * 128);
    let (s, d) = lift(8, 3);
    println!("lifting pairs={} example={s},{d}", seen.len());
}

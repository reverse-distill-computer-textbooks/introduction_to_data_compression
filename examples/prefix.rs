const WORDS: [&str; 4] = ["0", "10", "110", "111"];

fn encode(symbols: &[usize]) -> String {
    symbols.iter().map(|&s| WORDS[s]).collect()
}

fn decode(bits: &str) -> Option<Vec<usize>> {
    let mut out = Vec::new();
    let mut pending = String::new();
    for bit in bits.chars() {
        pending.push(bit);
        if let Some(i) = WORDS.iter().position(|w| *w == pending) {
            out.push(i);
            pending.clear();
        } else if !WORDS.iter().any(|w| w.starts_with(&pending)) {
            return None;
        }
    }
    pending.is_empty().then_some(out)
}

fn oracle(mut bits: &[u8]) -> Option<Vec<usize>> {
    let mut out = Vec::new();
    while !bits.is_empty() {
        let (value, width) = match bits {
            [b'0', ..] => (0, 1),
            [b'1', b'0', ..] => (1, 2),
            [b'1', b'1', b'0', ..] => (2, 3),
            [b'1', b'1', b'1', ..] => (3, 3),
            _ => return None,
        };
        out.push(value);
        bits = &bits[width..];
    }
    Some(out)
}

fn main() {
    let (mut count, mut valid) = (0, 0);
    for width in 0..=12 {
        for k in 0..(1 << width) {
            let bits = if width == 0 { String::new() } else { format!("{k:0width$b}") };
            let observed = decode(&bits);
            assert_eq!(observed, oracle(bits.as_bytes()));
            if let Some(symbols) = observed {
                assert_eq!(encode(&symbols), bits);
                valid += 1;
            }
            count += 1;
        }
    }
    println!("prefix streams={count} valid={valid} example={}", encode(&[0, 3, 1, 0]));
}

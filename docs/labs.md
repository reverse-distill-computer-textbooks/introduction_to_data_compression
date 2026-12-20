# Compression labs: codes and integer lifting

## Recognize a complete prefix stream

- [Python source](../examples/prefix.py)
- [Rust source](../examples/prefix.rs)

Assign symbols 0 through 3 the words `0`, `10`, `110`, and `111`. No word begins with another complete word, so a streaming decoder can emit a symbol as soon as it completes one codeword. The sequence `[0, 3, 1, 0]` becomes `0111100`. Ending after an isolated `1` or `11` leaves a partial word. A separate decision-tree implementation checks every binary string of length at most twelve, including the empty stream; accepted streams must also re-encode identically.

```sh
python3 examples/prefix.py
rustc --edition=2021 -D warnings examples/prefix.rs -o /tmp/say-prefix
/tmp/say-prefix
```

Both print `prefix streams=8191 valid=4681 example=0111100`. This fixed alphabet is a conceptual prefix-code model, not a Huffman tree builder, packed format, or integrity check. Cutting off an entire codeword would not be caught by this decoder.

## Preserve exact values across integer lifting

- [Python source](../examples/lifting.py)
- [Rust source](../examples/lifting.rs)

For adjacent integer samples $a,b$, retain the detail $d=b-a$ and the rounded average $s=a+\lfloor d/2\rfloor$. The inverse recomputes the same rounded term, subtracts it to recover $a$, then recovers $b$ by adding $d$. Rust's ordinary signed division rounds toward zero; `div_euclid(2)` is required here to match Python's floor rule. For $(8,3)$, $d=-5$ and $s=5$, so the inverse adds three to recover the first sample and subtracts five to recover the second. Exhaustively check all pairs in $[-64,63]^2$ against the direct floor-average expression, exact inverse, and no collisions in the finite domain.

```sh
python3 examples/lifting.py
rustc --edition=2021 -D warnings examples/lifting.rs -o /tmp/say-lifting
/tmp/say-lifting
```

Both print `lifting pairs=16384 example=5,-5`. Keeping both coefficients preserves information but does not by itself reduce storage. Neighboring correlated samples may yield more concentrated details that are cheaper to code. This toy example does not handle multilevel tiling or arbitrary-precision input in Rust; verify intermediate widths before widening its domain.

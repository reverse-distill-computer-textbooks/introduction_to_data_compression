"""One-level reversible integer lifting of a pair."""
def lift(a, b):
    d = b - a
    return a + d // 2, d

def undo(s, d):
    a = s - d // 2
    return a, a + d

def main():
    seen = set()
    for a in range(-64, 64):
        for b in range(-64, 64):
            s, d = lift(a, b)
            assert s == (a + b) // 2 and a + d == b
            assert undo(s, d) == (a, b)
            seen.add((s, d))
    assert len(seen) == 128**2
    s, d = lift(8, 3)
    print(f"lifting pairs={len(seen)} example={s},{d}")

if __name__ == "__main__":
    main()

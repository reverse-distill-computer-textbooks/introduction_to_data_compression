"""Fixed toy prefix alphabet, not a file format."""
WORDS = ("0", "10", "110", "111")

def encode(symbols):
    return "".join(WORDS[x] for x in symbols)

def decode(bits):
    result, pending = [], ""
    for bit in bits:
        pending += bit
        if pending in WORDS:
            result.append(WORDS.index(pending))
            pending = ""
        elif not any(word.startswith(pending) for word in WORDS):
            raise ValueError("invalid bit")
    if pending:
        raise ValueError("truncated codeword")
    return result

def oracle(bits):
    """Independent trie decisions without the encoder's table."""
    i, result = 0, []
    while i < len(bits):
        tail = bits[i:]
        if tail[0] == "0":
            value, width = 0, 1
        elif len(tail) >= 2 and tail[1] == "0":
            value, width = 1, 2
        elif len(tail) >= 3:
            value, width = 2 + int(tail[2]), 3
        else:
            return None
        result.append(value)
        i += width
    return result

def main():
    limit, valid = 0, 0
    for width in range(13):
        for k in range(1 << width):
            bits = f"{k:0{width}b}" if width else ""
            expected = oracle(bits)
            try:
                observed = decode(bits)
            except ValueError:
                assert expected is None
            else:
                assert observed == expected and encode(observed) == bits
                valid += 1
            limit += 1
    print(f"prefix streams={limit} valid={valid} example={encode([0, 3, 1, 0])}")

if __name__ == "__main__":
    main()

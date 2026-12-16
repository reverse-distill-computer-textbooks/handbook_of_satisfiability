"""A deterministic DPLL teaching solver for small Boolean CNFs."""
import sys

def search(clauses, values):
    values = values.copy()
    while True:
        unit = None
        branch = None
        for clause in clauses:
            if any(values[abs(l)] == (1 if l > 0 else -1) for l in clause):
                continue
            missing = [l for l in clause if values[abs(l)] == 0]
            if not missing:
                return None
            if len(missing) == 1:
                unit = missing[0]
                break
            if branch is None:
                branch = abs(missing[0])
        if unit is None:
            break
        values[abs(unit)] = 1 if unit > 0 else -1
    if branch is None:
        return [v == 1 for v in values[1:]]
    for v in (-1, 1):
        values[branch] = v
        answer = search(clauses, values)
        if answer is not None:
            return answer
    return None

def witness(clauses, values):
    return all(any(values[abs(l)-1] == (l > 0) for l in c) for c in clauses)

def test():
    from itertools import product
    # All nine non-tautological clauses on two variables, including empty.
    pool = [[v for v in row if v] for row in product((0, 1, -1), (0, 2, -2))]
    for mask in range(512):
        clauses = [c for i, c in enumerate(pool) if mask & (1 << i)]
        answer = search(clauses, [0]*3)
        possible = any(witness(clauses, v) for v in product((False, True), repeat=2))
        assert possible == (answer is not None)
        assert answer is None or witness(clauses, answer)
    print("512 CNFs checked against truth tables")

if __name__ == "__main__":
    if sys.argv[1:] == ["--test"]:
        test()
    else:
        # z = a AND b, require a and not z; b must be false.
        clauses = [[-1,-2,3], [1,-3], [2,-3], [1], [-3]]
        answer = search(clauses, [0]*4)
        assert answer is not None and witness(clauses, answer)
        print("a b z:", *map(int, answer))

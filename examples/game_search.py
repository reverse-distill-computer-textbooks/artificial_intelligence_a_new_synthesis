"""Full-window root alpha-beta in a toy depth-three binary game tree."""
from itertools import product

PAYOFFS = (-1, 0, 1)


def minimax_bottom_up(leaves):
    """Independent reference: reduce every layer, without any windows."""
    level = list(leaves)
    for combine in (max, min, max):
        level = [combine(level[i], level[i+1]) for i in range(0, len(level), 2)]
    return level[0]


def alpha_beta(leaves):
    if len(leaves) != 8 or any(x not in PAYOFFS for x in leaves):
        raise ValueError("expected eight leaves scored -1, 0, or 1")
    visits = 0

    def search(lo, hi, maximizing, alpha, beta):
        nonlocal visits
        if hi - lo == 1:
            visits += 1
            return leaves[lo]
        mid = (lo + hi) // 2
        value = -2 if maximizing else 2
        for a, b in ((lo, mid), (mid, hi)):
            child = search(a, b, not maximizing, alpha, beta)
            if maximizing:
                value = max(value, child)
                alpha = max(alpha, value)
            else:
                value = min(value, child)
                beta = min(beta, value)
            if alpha >= beta:
                break
        return value

    value = search(0, 8, True, -2, 2)
    return value, visits


def check():
    count = 0
    for leaves in product(PAYOFFS, repeat=8):
        score = minimax_bottom_up(leaves)
        rev = leaves[::-1]
        assert minimax_bottom_up(rev) == score
        for order in (leaves, rev):
            got, visits = alpha_beta(order)
            assert got == score and 1 <= visits <= 8
        count += 1
    return count


if __name__ == "__main__":
    print(f"leaf assignments: {check()}; two orders per assignment")
    sample = (-1,-1,0,-1,-1,-1,0,-1)
    first, second = alpha_beta(sample), alpha_beta(sample[::-1])
    assert first == (-1,5) and second == (-1,8)
    print(f"root value: {first[0]}; leaf visits: {first[1]} vs {second[1]} (full minimax: 8)")

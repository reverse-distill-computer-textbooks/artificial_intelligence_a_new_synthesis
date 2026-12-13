# Game search lab: what move ordering buys

On a complete depth-three binary game tree, the root maximizes, its children minimize, and their children maximize. Each of the eight leaf payoffs is −1, 0, or 1. Compare alpha–beta search with a reference that evaluates all eight leaves and reduces the tree one layer at a time.

[Python source](game_search.py) · [Rust source](game_search.rs)

```sh
python3 examples/game_search.py
rustc --edition=2021 examples/game_search.rs -o /tmp/game-search
/tmp/game-search
rustc --edition=2021 --test examples/game_search.rs -o /tmp/game-search-test
/tmp/game-search-test
```

```text
leaf assignments: 6561; two orders per assignment
root value: -1; leaf visits: 5 vs 8 (full minimax: 8)
```

**What stays fixed?** Reversing the eight-leaf list mirrors the entire tree, so it swaps sibling order at every internal node without regrouping the leaves. This preserves each node's minimax value at its corresponding position. The programs compare 13,122 searches against an independent exhaustive reference, including ties. The displayed 5-vs-8 difference is just a witness, not a population mean.

**Why can a branch stop early?** Alpha records a bound for MAX; beta records a bound for MIN. Once the window closes, later siblings cannot affect the ancestor's decision. For example, under a MIN parent already holding −1, seeing a MAX child with one leaf 0 is enough to discard it. A second unseen leaf could give the MAX child true value 1; the cutoff result 0 was only a lower bound. The lab returns an exact *root* score because it starts with a window strictly enclosing all leaf values. Do not cache an intermediate cutoff return as an exact subtree score. This example measures leaf evaluations, not runtime or strategic quality beyond the given tree.

# Start here

A thermostat can react, a puzzle solver can look ahead, and a planner can reason about steps that interact. The differences aren’t just a matter of speed: each needs different internal representations and different ways to check its decisions. This guide follows Nilsson from reactive control through search, logic, planning, and coordinated agents.

![A progression from reacting to coordinating](images/agent-stages.svg)

## Learning lab

Check hand-derived backpropagation against centered finite differences for a tiny network. Try the [worked lab](examples/learning.md), then change the output weights and predict which hidden-unit gradients change sign.

[Python learning source](examples/learning.py) · [Rust learning source](examples/learning.rs)

## Game search lab

Alpha–beta has the same root value as full minimax but may inspect different numbers of leaves when the move order changes. The [worked lab](examples/game_search.md) checks both mirrored orders against a separate bottom-up oracle.

[Python game search source](examples/game_search.py) · [Rust game search source](examples/game_search.rs)

## Start with a question

- **Which computations are reusable?** Compare [reactive functions](chapters/02.md) with [implicit state-space search](chapters/08.md).
- **What can the system justify?** Distinguish [logical entailment](chapters/13.md) from [probabilistic inference](chapters/19.md).
- **Where should decisions live?** Read [plan search](chapters/22.md) and [architectures that coordinate different decision loops](chapters/25.md).

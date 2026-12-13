# Check a small network's backpropagation

Two hidden activations are u = tanh(w₀x + b₀) and v = tanh(w₁x + b₁). A linear readout gives ŷ = a₀u + a₁v + c. For squared loss L = (ŷ − y)²/2, the output residual e = ŷ − y is the derivative with respect to ŷ. The derivative with respect to w₀ is e a₀ (1 − u²)x. This separates the effects of the downstream weight, the hidden nonlinearity, and the input value.

[Python](learning.py) · [Rust](learning.rs)

```sh
python3 examples/learning.py
rustc --edition=2021 examples/learning.rs -o /tmp/learning
/tmp/learning
rustc --edition=2021 --test examples/learning.rs -o /tmp/learning-test
/tmp/learning-test
```

```text
finite-difference comparisons: 1680
one training example: loss 0.423174 -> 0.322341
```

The independent numerical check perturbs one parameter by ±0.00001 without calling the analytic gradient and divides the loss difference by twice the perturbation. It checks seven parameters, five input/target pairs, and 48 deterministic settings. It checks differentiation of this implemented loss, not a real model’s generalization, floating-point behavior in saturated regimes, or convergence for arbitrary learning rates. The single update illustrates a decrease on one training input.

**Try it:** Set a₀ to zero. The derivative through the corresponding hidden unit is zero even if u is nonzero and e is large. Is the derivative with respect to a₀ itself also necessarily zero? No: it is eu.

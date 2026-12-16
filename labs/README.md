# Lab: DPLL with unit propagation

This demonstration teaches a complete propositional search. The algorithm propagates forced literals, backtracks at contradictions, and splits on an undecided variable when neither outcome is known. No clauses are learned and there are no restarts or clause databases.

```sh
python3 examples/dpll.py
python3 examples/dpll.py --test
rustc --edition=2021 -D warnings examples/dpll.rs -o /tmp/dpll
/tmp/dpll
/tmp/dpll --test
```

Compare with exhaustive assignment enumeration on tiny cases. The oracle evaluates the original input rather than repeating the search's propagation rules. A SAT response comes with an assignment that can be evaluated directly. This lab does not emit an independently checked proof for UNSAT; enumeration provides an independent reference only on the small test instances.

**Try it:** Duplicate an input clause. Which behavior should remain the same? Then negate a required output. First check that the new formula really expresses the contrasting property before interpreting the answer.

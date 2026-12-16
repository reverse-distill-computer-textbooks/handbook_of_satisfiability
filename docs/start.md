# Start here

A SAT solver answers one question: is there an assignment under which every clause is true? Getting a useful answer starts before the solver sees a clause. Decide what an assignment represents, which requirements are mandatory, and which claims you can check by replaying a witness.

![From specification to encoded clauses, then to a solved and decoded result](../assets/sat.svg)

## Choose a reading path

- **Build a small solver:** Start with [encodings](02.md) and [complete algorithms](03.md). Then compare [learning](04.md), [look-ahead](05.md), and [branching](07.md), separating correctness from the search order.
- **Verify an abstract design:** Pair [bounded model checking](14.md) with [automatic test patterns](21.md). A witness needs decoding; no witness at depth $k$ is not an unbounded proof without an additional argument.
- **Go beyond yes or no:** Use [MaxSAT](19.md) for a best assignment, [model counting](20.md) for how many, [QBF](23.md) for dependent choices, and [SMT](26.md) when atoms must agree with a theory.

## DPLL lab

Run the [Python implementation](../examples/dpll.py) or [Rust implementation](../examples/dpll.rs). Unit propagation handles a clause with just one remaining possibility before a search branch is chosen. When propagation runs out, try both values of an unresolved variable. The search finds a satisfying assignment or exhausts both outcomes. Replay any returned assignment against the original CNF, not only the residual clauses. See [commands and limits](../labs/README.md).

## Edition map

The 27 chapters and 209 numbered section locators follow the [printed first-edition contents](https://api.pageplace.de/preview/DT0400.9781607503767_A63135877/preview-9781607503767_A63135877.pdf#page=7). The chapters cover foundational algorithms and representative extensions. No benchmarking or industrial capability is inferred from the little paired lab.

# Two fuzzy inference labs

Run `python3 fuzzy.py` and `rustc --edition=2021 -D warnings fuzzy.rs -o /tmp/fuzzy-lab && /tmp/fuzzy-lab` from this directory.

**Chapter 3: max–min composition.** Two 2 × 2 relations use a three-level integer grade lattice. For each source and target, take the minimum edge grade along a two-step path, then the maximum over the two possible intermediate states. At positive threshold t this becomes a Boolean reachability question: are both edges above or at t along at least one path? The oracle covers all 6,561 pairs of matrices and 52,488 threshold checks, reconstructing every possible output grade. Taking a sum over paths would define a different model.

**Chapters 4–5 and 11: discrete Mamdani centroid.** Two greenhouse ventilation recommendations prefer low and high speeds. Clip each five-point consequent by its rule grade, take their pointwise maximum, then compute the exact first moment divided by total grade. At grades (1, 3), the weights are (1, 1, 2, 3, 3), so the answer is 26/10 speed-grid units. The test counts individual cells in the union of the two clipped shapes and compares every firing pair. If both rules are inactive, no centroid exists; this is explicit rather than silently commanding zero. These are integer teaching fixtures, not continuous integration, an actuator driver, or a closed-loop validation.

# Math Module: Coverage and Gap Analysis (Draft)

**Scope reviewed:** Rust math engine, Flutter math tabs and service, and Rust-to-Dart API in this repository.
**Purpose:** Record current coverage, correctness risks, and a broad implementation backlog for a capable undergraduate-level automatic math module.

“Implemented” below means present in the inspected source. Some operations are implemented only in Rust, or only in a Flutter tab, and may not be consistently available through the public service. A complete feature needs a defined mathematical contract, reliable implementation, tests, and an accessible UI/API.

## 1. Current coverage

| Area | Present in the module |
|---|---|
| Calculator and formulae | Arithmetic expression evaluation, powers/roots, trig and inverse trig (including degree variants), hyperbolic functions, logarithms, exponentials, rounding, min/max/clamp, factorial, constants, number-base conversion, variable extraction and formula substitution. |
| Algebra | Matrix arithmetic, transpose, inverse, determinant, trace, rank, norms, sum/mean/min/max, integer powers, Hadamard product, RREF, LU/QR/SVD/Cholesky/eigen decomposition; complex arithmetic and selected complex functions; Flutter quick equation solvers and linear-system solving. |
| Calculus | Numerical derivatives, partial/mixed derivatives and gradient; definite Simpson-rule integrals in one, two and three variables; a parameterized line integral; Newton root solving, sampled interval root finding, numerical limits and Taylor coefficients. |
| Statistics and probability | Descriptive statistics, correlation/covariance, linear and polynomial regression in Rust; additional regression and descriptive calculations in Flutter; distribution PDF/PMF and CDF calculations; several confidence intervals, t/z/chi-square tests, and one-way ANOVA. |
| Discrete mathematics | Primality test, GCD/LCM, factorial, modular arithmetic, prime factorization and sieve, Fibonacci, totient, divisors, perfect-number test, Stirling numbers of the second kind and Bell numbers. |
| Graphing | Sampled function evaluation, range generation, graph roots, approximate local extrema, numerical derivative graph and cumulative trapezoidal integral graph. |
| Units | Conversion support in length, mass, time, temperature, area, volume, speed, pressure, energy, power, data and angle categories. |
| UI surfaces | General, Algebra, Calculus, Statistics, Discrete, Graphing, Formulae and Tools tabs. |

Primary implementation references: [native_math/src/basic.rs](../native_math/src/basic.rs), [native_math/src/matrix.rs](../native_math/src/matrix.rs), [native_math/src/complex.rs](../native_math/src/complex.rs), [native_math/src/calculus.rs](../native_math/src/calculus.rs), [native_math/src/statistics.rs](../native_math/src/statistics.rs), [native_math/src/discrete.rs](../native_math/src/discrete.rs), [native_math/src/graphing.rs](../native_math/src/graphing.rs), [native_math/src/units.rs](../native_math/src/units.rs), [native_math/src/api.rs](../native_math/src/api.rs), and [lib/pages/home/math/](../lib/pages/home/math/).

### Implemented but not consistently surfaced

- Rust discrete functions `num_divisors`, `sum_divisors`, `are_coprime`, `stirling2`, and `bell` are not exposed by the Rust Flutter API. `extended_gcd` is also internal.
- The Rust distribution engine has one continuous uniform distribution, while the Flutter distribution UI distinguishes continuous and discrete uniform distributions.
- The UI implements paired t-test and chi-square independence workflows, while the Rust API exposes one-sample and two-sample t-tests, chi-square observed/expected goodness-of-fit, and one-way ANOVA. These should be reconciled rather than treated as equivalent implementations.
- Complex UI choices and backend operations are not fully aligned; e.g. several complex transcendental operations exist in Rust but are not part of the visible calculator workflow.
- Treat the UI and Rust implementation as one product surface: avoid separate evaluators for the same expression unless their syntax and behavior are intentionally documented.

## 2. Recommended implementation backlog

Priorities indicate sequencing, not academic importance. “P0” items close foundational gaps or unblock other features; “P1” items are common undergraduate coursework; “P2” items broaden advanced-course coverage. Every item should include input validation, clear result/error semantics, numerical-domain notes, and focused tests.

### P0 — Make the existing core trustworthy and complete

- [ ] **One expression language and parser:** unify calculator, graphing, calculus, formulae and equation-solving syntax; support named variables, scientific notation, implicit multiplication consistently, function arity checking, and useful parse locations.
- [ ] **Core arithmetic semantics:** add percent and percentage change, integer quotient, absolute/relative error, and configurable angle mode; document whether `%` means remainder or percent. Define precedence for unary minus, exponentiation and factorial.
- [ ] **Factorial and combinatorics:** exact/domain-checked factorial; gamma extension where appropriate; permutations `nPr`, combinations `nCr`, binomial coefficient and multinomial coefficient.
- [ ] **Equation solving:** polynomial roots by degree (including complex roots), robust real-root isolation, simultaneous linear equations, and nonlinear systems. Return all roots when requested and distinguish no solution, infinitely many solutions, and numerical non-convergence.
- [ ] **Linear algebra usability:** add explicit `Ax=b` solvers, vector/matrix shape-safe APIs, least-squares solve, and consistent row-major input/output. Expose null space, column/row space, and matrix/vector result labels.
- [ ] **Standard descriptive statistics:** define sample vs population estimators; expose geometric/harmonic means, standard error, coefficient of variation, quantiles/percentiles and outlier fences consistently in the backend and UI.
- [ ] **Distribution functions:** provide PDF/PMF, CDF, survival function, inverse CDF/quantile and random sampling APIs for each supported distribution; validate discrete inputs instead of silently casting them.
- [ ] **Regression and inference contracts:** validate finite data, degenerate samples and significance levels; label one-/two-sided alternatives, test assumptions, degrees of freedom and confidence-interval meanings.
- [ ] **Expose existing Rust operations:** add bridge/service/UI access for useful implemented functions (e.g. divisor count/sum, coprimality, Bell/Stirling numbers) or mark them intentionally internal.
- [ ] **Result reliability:** eliminate success-shaped empty vectors/NaNs for invalid input where an error result is possible; never silently replace invalid parameters with defaults unless the UI clearly requests a default.

### P1 — Broad undergraduate curriculum coverage

#### Arithmetic, number formats and scientific functions

- [ ] Fractions/rational arithmetic with exact simplification, mixed numbers and rational-to-decimal conversion.
- [ ] Complex values in the shared expression parser, including real/imaginary extraction, argument, conjugate, reciprocal, roots, logarithms, powers and inverse trig/hyperbolic functions.
- [ ] More elementary/special functions: `atan2` support in the expression tokenizer, `erf`/`erfc`, gamma/log-gamma, digamma, beta, factorial extension, sinc, `hypot`, sign-aware rounding, and stable `log1p`/`expm1`.
- [ ] Numeric bases beyond binary/octal/decimal/hex (configurable radix), signed/unsigned and arbitrary-precision integer conversion, bitwise operations, and exact validation of unsupported bases.
- [ ] Measurement rounding, significant figures, scientific notation formatting and unit-aware literals.

#### Algebra and precalculus

- [ ] Symbolic simplify/normalize, expand, factor, collect terms, polynomial division, partial fractions, substitution and expression equivalence checks.
- [ ] Polynomial operations and representations: add/multiply/divide, derivative/integral, factorization, roots, multiplicity, remainder/factor theorem and rational-root candidates.
- [ ] Inequalities and systems of inequalities, interval/set solution notation, absolute-value and piecewise equations.
- [ ] Sequences and series: arithmetic/geometric sequences, nth term, finite sums, convergence tests and partial sums (with assumptions/conditions shown).
- [ ] Proportion, variation, exponent/log equation solvers, and numeric/symbolic inverse-function work.

#### Geometry, trigonometry and vectors

- [ ] Triangle solving (right/oblique; sine/cosine rules), bearings, radians/degrees conversion and identities/equation solving.
- [ ] Plane geometry: perimeter/area, circles/arcs/sectors, polygons, similarity, coordinate geometry, distance/midpoint/slope and conic sections.
- [ ] Solid geometry: surface area and volume for standard solids; cross-sections and composite figures.
- [ ] Vector operations: add/subtract, scalar multiply, dot/cross products, norms, angle, projection, component decomposition, unit vectors and distances.
- [ ] Parametric and polar-coordinate conversion; conic/implicit curve plotting.

#### Linear algebra

- [ ] Vector spaces, linear independence, basis/dimension, span, subspaces, rank-nullity, nullspace and orthogonal complements.
- [ ] Dot/cross products, projections, Gram-Schmidt, orthonormal bases, QR-based least squares and conditioning.
- [ ] Matrix solve, augmented-system classifications, LU with permutation, pseudoinverse, characteristic polynomial, diagonalization and matrix exponential.
- [ ] Eigenvalues/eigenvectors for general real matrices (including complex eigenvalues); symmetric/Hermitian-specialized methods should be named as such.
- [ ] Matrix norms (1, 2/spectral, infinity, Frobenius), condition number, row-echelon form, adjugate, cofactors and trace identities.
- [ ] Complex matrices and inner products if intended for engineering/physics coverage.

#### Calculus and differential equations

- [ ] Symbolic differentiation/integration with simplification, antiderivatives, substitution, integration by parts, partial fractions and improper integrals.
- [ ] Numerical integration with adaptive error estimates and domain/singularity handling; reversed limits should follow the signed-integral convention.
- [ ] Multivariable calculus: Jacobian/Hessian, directional derivatives, tangent planes, constrained/unconstrained optimization, divergence, curl, Laplacian and coordinate transforms/Jacobians.
- [ ] Surface/flux integrals, vector line integrals and conservative-field/potential checks; current scalar parameterized line integral is not a substitute for these.
- [ ] Limits at infinity, asymptotic behavior, continuity, derivative/integral rules and convergence diagnostics.
- [ ] ODE solvers for initial-value problems (Euler, improved Euler, RK4/adaptive RK), separable/linear first-order ODEs, second-order constant-coefficient ODEs, and common systems.
- [ ] Introductory PDE support where in scope: common equation classification and standard boundary/initial-value numerical solvers.
- [ ] Series: Taylor/Maclaurin expression output, convergence radius/tests and error bounds; current numeric coefficients alone are insufficient.

#### Probability, statistics and data analysis

- [ ] Random variables, joint/marginal/conditional distributions, expectation, variance, covariance, moment-generating functions and transformations.
- [ ] Broader common distributions (e.g. log-normal, Weibull, negative binomial, multinomial, discrete/continuous uniform, triangular) and their quantiles/sampling.
- [ ] Sampling distributions, power/sample-size calculations, effect sizes, multiple-comparison corrections and bootstrap/permutation inference.
- [ ] Confidence intervals and hypothesis tests for means, paired differences, proportions, variance, correlation and regression; support alternative hypotheses explicitly.
- [ ] Chi-square goodness-of-fit and independence/contingency-table tests as distinct operations; post-hoc procedures for ANOVA and two-way/repeated-measures ANOVA.
- [ ] Rank-based and robust methods (Spearman/Kendall, Mann–Whitney, Wilcoxon, Kruskal–Wallis, median/MAD, trimmed mean).
- [ ] Regression diagnostics, weighted/multiple/nonlinear/logistic regression, residuals, prediction intervals, standard errors and coefficient tests.
- [ ] Time series basics (moving averages, decomposition, autocorrelation) and interpolation/smoothing.

#### Discrete mathematics and number theory

- [ ] Permutations/combinations, integer partitions, Catalan numbers, derangements, inclusion-exclusion and recurrence solvers.
- [ ] Signed-integer gcd/extended gcd, Bézout coefficients, modular arithmetic for signed values, congruence solving, Chinese remainder theorem and modular roots.
- [ ] Primality/factorization with algorithms whose guarantees and practical limits are stated; divisor functions, Möbius function, Carmichael function, perfect/abundant/deficient and amicable numbers.
- [ ] Logic/propositional truth tables, predicates/quantifiers, set operations, relations/equivalence classes, functions and proof-oriented combinatorics helpers.
- [ ] Graph theory: graph creation, degree/path/connectivity, shortest paths, spanning trees, traversals, coloring and basic network measures.
- [ ] Boolean algebra, bit operations, recurrence relations and finite-state/counting utilities.

#### Graphing and numerical methods

- [ ] Parametric, polar, implicit, piecewise and 3D surfaces/contours; multiple variables and vector fields.
- [ ] Intercepts, asymptotes, discontinuities, inflection points, concavity, monotonicity intervals and domain/range analysis.
- [ ] Robust root bracketing and refinement (bisection, Brent, safeguarded Newton), endpoint/even-multiplicity root detection and explicit convergence status.
- [ ] Local/global optimization in one and many dimensions; constraints and sensitivity.
- [ ] Interpolation (linear, polynomial, spline), numerical differentiation with error estimates, quadrature alternatives and precision controls.
- [ ] Floating-point diagnostics: significant digits, tolerance selection, cancellation/overflow detection and optional arbitrary precision.

#### Units, dimensional analysis and applied tools

- [ ] Frequency, force, torque, acceleration, density, electrical units, magnetic units, viscosity, flow, radiation, concentration and additional SI-derived units.
- [ ] Dimensional analysis for compound units (e.g. `m/s²`, `kg·m/s`, `N·m`), conversions with scale and offset, and physical-dimension mismatch detection.
- [ ] Constants database with names, values, units, uncertainty and source/version metadata; distinguish physical constants from pure mathematical constants.
- [ ] Engineering/science formula solver: solve a selected formula for any variable, propagate uncertainty, and show unit-consistent steps.
- [ ] Finance where desired for a broad student toolkit: simple/compound interest, annuities, present/future value, amortization and effective rates. Treat this as applied math scope, not core pure mathematics.

### P2 — Advanced / specialist extensions (explicitly opt-in)

- [ ] Symbolic summation, transforms (Fourier/Laplace/Z), convolution and inverse transforms.
- [ ] Complex analysis: residues, contour integrals, analytic-function checks and complex root finding.
- [ ] Abstract algebra helpers (polynomial over finite fields, modular arithmetic structures, groups/rings/fields computations).
- [ ] Optimization algorithms (linear/integer programming, simplex, gradient methods, constrained optimization).
- [ ] Numerical linear algebra diagnostics and iterative solvers for sparse systems; arbitrary-precision and interval arithmetic.
- [ ] Information theory (entropy, KL divergence, mutual information), Bayesian inference and Markov chains.
- [ ] Tensor operations, coordinate frames and symbolic tensor calculus for physics/engineering curricula.

## 3. Existing implementation issues and recommended fixes

These are source-level findings, not claims that every issue has already caused a user-visible failure. Fix correctness and contract problems before expanding feature count.
Completed findings are marked `[x]`; unchecked findings remain open or only partially addressed.

### High priority

1. [x] **Matrix result layout is inconsistent.** Input is built from row-major slices, but `DMatrix::iter()` emits column-major values in `MatrixResult::from_matrix`. Define one public layout (prefer row-major) and convert on output; test exact dimensions and every element, not only sums. See [matrix.rs](../native_math/src/matrix.rs).
2. [x] **Eigen decomposition silently changes the input matrix.** `decompose("eigen")` replaces any matrix with `(A + Aᵀ)/2`, then reports eigenvalues/eigenvectors as if they were for A. Either reject non-symmetric input or use a general eigensolver and represent complex eigenvalues. See [matrix.rs](../native_math/src/matrix.rs).
3. [x] **LU output omits the permutation.** Returning only L and U does not generally reconstruct A after pivoting. Return P (or clearly state and validate a no-pivot convention); also consider rectangular LU. See [matrix.rs](../native_math/src/matrix.rs).
4. [x] **Graph root/extrema sampling can panic on too few samples.** Both loops use `len() - 1`; `generate_x_range` returns one point for `num_points < 2`, so validate sample counts and interval bounds before looping. Filter non-finite values. See [graphing.rs](../native_math/src/graphing.rs).
5. **Partial:** sampled endpoints and even-multiplicity roots are now checked, and invalid interval bounds are rejected. The graphing API still returns an empty list for both invalid input and no roots, and sampled local-minimum refinement is not a substitute for a robust root-isolation method. See [graphing.rs](../native_math/src/graphing.rs) and [calculus.rs](../native_math/src/calculus.rs).
6. [x] **Expression formula substitution is textual.** `evaluate_formula` uses unrestricted string replacement, which can replace a variable inside another identifier (e.g. `x` inside `max`) and can corrupt overlapping variable names. Substitute parsed identifier tokens/AST nodes instead. See [basic.rs](../native_math/src/basic.rs).
7. [x] **Factorial accepts invalid values by coercion.** The expression function rounds non-integers and casts negative inputs to an unsigned integer; this returns plausible values for invalid factorial inputs. Require non-negative integers (or explicitly implement Gamma for the extension). See [basic.rs](../native_math/src/basic.rs).
8. [x] **Miller–Rabin guarantee is overstated.** The seven small witnesses in `is_prime` are not a deterministic witness set for the full `u64` range, despite the code comment. Use a proven full-64-bit witness set and regression tests for pseudoprimes. See [discrete.rs](../native_math/src/discrete.rs).

### Important correctness and robustness work

9. [x] **Integer overflow and zero-modulus risks in number theory.** `i * i <= n` in factor/divisor loops can overflow near `u64::MAX`; use division-based bounds. `lcm` can overflow in `(a / gcd) * b`, and modular inverse narrows unsigned operands to `i64`. `mod_inverse` does not reject modulus zero and can panic on a remainder-by-zero path. Use checked/wider arithmetic, validate the modulus and report overflow. See [discrete.rs](../native_math/src/discrete.rs).
10. [x] **Unbounded or impractical discrete workloads.** Fibonacci iterates linearly over `n`; Stirling computation allocates based on `k` and loops to `n`. Set/document limits or use algorithms with bounded work and explicit errors. See [discrete.rs](../native_math/src/discrete.rs).
11. [x] **Matrix dimensions and edge cases.** `rows * cols` can overflow, zero-sized matrices are accepted, and `mean`/`min`/`max` may be undefined or panic on empty matrices. Validate dimensions with checked multiplication and specify empty-matrix behavior. Integer matrix power also truncates a floating scalar to `i32`. See [matrix.rs](../native_math/src/matrix.rs).
12. [x] **Matrix properties API documentation is inaccurate.** The API comment says it returns eigenvalues, but `compute_properties` currently returns rank, determinant/trace (or NaN for non-square matrices), and Frobenius norm. Either add the promised properties with a typed/labelled result or correct the contract. See [matrix.rs](../native_math/src/matrix.rs) and [api.rs](../native_math/src/api.rs).
13. [x] **Calculus documentation/accuracy mismatch.** `integrate` is described as adaptive Simpson but uses a fixed-grid composite Simpson rule. Make the implementation adaptive with an error estimate or correct the description/API name. The current finite-difference derivatives and high-order recursion are error-sensitive and can be numerically unstable. See [calculus.rs](../native_math/src/calculus.rs).
14. [x] **Partial derivatives hide missing variables.** First/second partial derivatives and mixed derivatives now reject missing point coordinates; gradient failures return a structured error instead of `NaN` components. See [calculus.rs](../native_math/src/calculus.rs).
15. **Partial:** limits now ignore non-finite samples and use scale-aware convergence checks. Taylor requests outside the derivative order supported by the numerical method and non-finite coefficients now return structured errors instead of `NaN`; adaptive limit estimates and Taylor remainder/convergence bounds remain open. See [calculus.rs](../native_math/src/calculus.rs).
16. [x] **Statistical mode and quantiles need defined conventions.** The Rust mode helper always returns a value, including all-unique data, and returns only one mode for ties. Quartiles use floored indices rather than an explicitly named percentile convention. Match UI behavior and document estimator definitions. **Resolved:** quartiles now use linearly interpolated Type-7 quantiles; tied modes are returned as `mode`, `mode_2`, etc., and all-unique data has no mode. See [statistics.rs](../native_math/src/statistics.rs) and [lib/pages/home/math/statistics_tab.dart](../lib/pages/home/math/statistics_tab.dart).
17. [x] **Stats accept invalid data/parameters in several paths.** Reject or explicitly handle NaN/infinity, constant samples, zero regression denominators, invalid `alpha`, and invalid discrete x/parameters. Current regression may return `success: true` with NaN coefficients/R². Discrete distributions cast fractional/negative `x` and parameters to `u64`. See [statistics.rs](../native_math/src/statistics.rs).
18. [x] **Chi-square APIs conflate test shapes.** The Rust `chi_squared_test` consumes observed/expected vectors (goodness-of-fit), while the UI also offers independence testing. Validate expected counts and implement a distinct contingency-table independence calculation rather than sharing a misleading label. See [statistics.rs](../native_math/src/statistics.rs) and [lib/pages/home/math/statistics_tab.dart](../lib/pages/home/math/statistics_tab.dart).
19. **Partial:** unsupported bases and malformed values now return a typed conversion result; the supported integer range remains limited to signed `i64`. Wider integer support remains open. See [basic.rs](../native_math/src/basic.rs) and [api.rs](../native_math/src/api.rs).
20. **Partial:** `atan2` tokenization and shared expression preprocessing for graphing/calculus are fixed. A single parser/function registry across calculator, formulae and all expression entry points remains open. See [basic.rs](../native_math/src/basic.rs), [graphing.rs](../native_math/src/graphing.rs), [calculus.rs](../native_math/src/calculus.rs) and [lib/pages/home/math/formulae_tab.dart](../lib/pages/home/math/formulae_tab.dart).
21. **Partial:** reference conversions now cover the current categories; scale factors were tightened and US/Imperial gallons plus SI/IEC data prefixes are explicit. Case-sensitive symbol handling remains unsupported. See [units.rs](../native_math/src/units.rs).

## 4. Cross-cutting acceptance criteria

- Every operation has a mathematical definition, domain, units/angle convention, precision/rounding behavior and examples.
- Invalid shape/domain/parameter inputs produce typed, user-actionable errors; no panics, silent coercion or unlabelled NaNs.
- Numerical methods report tolerance, convergence status and an error estimate where practical.
- Parser behavior is shared and covered by tests for precedence, unary signs, implicit multiplication, functions/constants, malformed input and variable names.
- Tests cover identities plus edge cases (empty/singleton data, repeated roots, singular matrices, overflow boundaries, invalid distributions, infinities/NaNs and exact output layout).
- Dart and Rust results agree for every duplicated operation; bridge methods and UI controls expose the same documented capabilities.
- Expensive operations have explicit limits, cancellation/progress behavior and benchmarks before being enabled by default.

## 5. Suggested delivery order

1. Fix correctness and panic risks in Section 3; add exact regression tests.
2. Define shared expression/result contracts and surface existing Rust-only operations.
3. Complete calculator, equation-solving, vectors and linear algebra (P0).
4. Fill common calculus, probability/statistics and discrete gaps (P1).
5. Add specialist/P2 features only behind clearly scoped modules.

This draft intentionally prioritizes dependable operations over raw feature count. “Ultimate” coverage should be treated as a maintained curriculum roadmap with explicit course-level scope, not a one-time claim of mathematical completeness.

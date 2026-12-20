# Probability for compression models

## A.1 Quantify uncertainty over possible inputs

A model assigns mass to events; verify it describes the population of blocks the encoder is expected to see.

### A.1.1 Measure outcomes over repetitions

Estimate symbol probabilities by counts divided by trials; sparse outcomes produce noisy estimates.

### A.1.2 State a subjective prior

When observations are few, prior beliefs guide probabilities; update them with observations rather than treating them as observed frequencies.

### A.1.3 Apply the consistency axioms

Nonnegative event masses sum to one on the sample space and add over disjoint events.

## A.2 Map outcomes to numbers

A random variable maps outcomes to measurements such as a residual value; multiple outcomes can share one value.

## A.3 Track cumulative mass

The CDF F(x) gives P(X ≤ x); differences give interval probabilities and jumps capture discrete mass.

## A.4 Average under the distribution

Weight each discrete outcome by its mass, or integrate against a density where one exists.

### A.4.1 Locate the center

The mean minimizes expected squared error for a single constant reconstruction.

### A.4.2 Measure average square

The second moment describes mean square amplitude and includes the contribution from the mean.

### A.4.3 Center before measuring spread

Variance is E[X²] − E[X]²; equal variance does not imply equal tails.

## A.5 Choose a family with suitable shape

Validate a distribution on held-out data; near the tails small modeling errors can alter overload rates.

### A.5.1 Use a bounded flat density

Equal-width intervals have equal probability within a uniformly distributed sample range.

### A.5.2 Model symmetric smooth variation

A Gaussian is specified by mean and positive variance; inspect extreme residuals before trusting its tail.

### A.5.3 Model sharp peaks and heavier tails

A Laplace model has a cusp at its location and exponential tails, useful as a candidate for sparse residual-like observations.

### A.5.4 Model a nonnegative skewed quantity

Gamma shape and scale can represent varied positive skew; distinguish scale from the reciprocal rate.

## A.6 Model dependence over time

A stochastic process indexes variables by time or location. Identical marginals do not imply independence; correlated neighbors can make prediction worthwhile.

## A.7 Compare two synthetic sources

Generate an independent stream and a repeated-symbol stream with the same marginal counts; compare one-step prediction accuracy.

## Worked example

For residuals −2, 0, and 2 with mass 1/4, 1/2, and 1/4, mean is zero and second moment and variance are both 2.

## Self-check

Is a zero mean evidence of small residuals? No; inspect spread and tails.

# Matrix operations for transform coding

## B.1 Represent linear mixing in rows and columns

An m-by-n matrix maps n inputs to m outputs. Rows encode one output each; columns show how one input affects all outputs.

## B.2 Compose transforms with dimensions in mind

Matrix multiplication applies maps right-to-left. Transposing swaps axes; a real orthonormal square transform has transpose equal to inverse.

## Worked example

The unnormalized matrix with rows (1,1) and (1,−1) maps (6,2) to (8,4). Applying it again gives (12,4), so dividing by two recovers the input.

## Self-check

Why is the transpose not the inverse here? The rows are orthogonal but have length √2.

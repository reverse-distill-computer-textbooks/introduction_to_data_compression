# Compression self-checks

## Count headers, not only code words

**Question.** A short block gains 27 bits from a custom code table but needs 40 extra header bits. Is the file smaller?

**Answer.** Not on that block, even before framing or alignment. The new design uses 13 extra bits. Reusing the table can amortize the cost across blocks but can become a poor fit if symbol frequencies change.

## Separate transforms from quantization

**Question.** Does a transform that makes most coefficients small always lose precision?

**Answer.** No. If the inverse is exact, energy compaction only changes the representation. Rounding or discarding coefficients creates distortion. Measure it on reconstructions at the same bit budget, not on the inverse transform before quantization.

## Quantizer decisions are application decisions

**Question.** Two images have equal mean squared error. Will their visible quality be equal?

**Answer.** Not necessarily. A faint error spread broadly may be less obvious than the same error energy concentrated at a sharp edge. Compare artifacts at expected display sizes and inspect the error spatially.

## Test the model beyond its training input

**Question.** An adaptive compressor gets better after its first few blocks. Does that guarantee better compression on a discontinuous stream?

**Answer.** No. The model can lag a distribution change. Compare cold-start, reset, and continuous runs on the same bytes and count reset metadata. Measure throughput and memory alongside ratio.

# How to choose a compression method

These original notes follow Sayood's fifth edition. Use the [chapter index](../CHAPTERS.md) and the [edition record](references.md) to read alongside a copy. Separate model, coding, and distortion before you compare compressors.

![A block diagram separating reversible operations and quantization](../figures/codec.svg)

## Choose what you may discard

A backup must reconstruct the input byte for byte. Model repeated structure, then assign a compact representation without throwing information away. For audio or images, decide what error is tolerable at the point of use. A transform can concentrate energy into a few coefficients, but by itself it preserves information; quantization or selective retention is the irreversible step.

## Compare complete outputs

Take two small sensor traces with the same symbol counts: one groups repeated values and the other alternates. A static entropy code based only on counts gives the same expected payload length to both; a predictor or run-length code sees ordering. Compare encoded payload **plus** metadata, runtime and memory. If you change data and tune settings at the same time, a single compression ratio cannot tell you which change mattered.

## Read, run, and vary

Start with [basic models](02.md), [prefix codes](03.md), and [dictionary methods](05.md). Use [distortion criteria](08.md), [scalar quantization](09.md), and [wavelets](15.md) to connect loss to a measurable choice. Run the [paired Python/Rust labs](labs.md) before testing different input distributions. The [review](review.md) helps separate what was measured from what was assumed.

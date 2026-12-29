# Benchmarks

Every number here was measured on the machine named below. Nothing is estimated,
scaled or copied from anyone else's results. The commands that produce each
table are given next to it, so you can disagree with the numbers by re-running
them.

## Machine

| | |
|---|---|
| CPU | Apple M6, 12 cores |
| Memory | 24 GiB |
| OS | macOS 27.2.1 |
| Blood | 0.0.26 (`#26b18274`, store vintage `#33f2e756`) |
| rustc | 1.100.1 (`20ddd0171`, 2026-11-25) |
| Date | 2026-12-29 |

**Machine state.** The first set of measurements taken during this work was
thrown away: another job on the same machine was using 7 cores and made the
numbers meaningless. The numbers below were taken with the machine otherwise
idle (load average falling through ~6 to ~1, no other user process above 1 core)
and each benchmark was run three times; runs two and three agreed to three
significant figures. Single-threaded figures move by tens of percent under load.
If yours disagree, check what else is running first.

## What is being compared

Both halves use the same square sizes, the same repetition counts (20 reps at
128 and 256, 5 at 512), the same deterministic input values, one untimed warm-up
call, and the same `2·n³ / seconds` formula.

- **blast strided** — matmul reading both operands through a shape/stride/offset
  layout, so a transposed operand needs no copy. Costs an index computation per
  element.
- **blast flat** — the same triple loop with plain row-major indexing. Included
  so the cost of strided indexing can be separated from the cost of the
  language.
- **burst naive** — `burst::kernels::matmul_naive`, the equivalent Rust triple
  loop over flat slices.
- **burst tuned** — `burst::kernels::matmul`, which is cache-blocked,
  register-blocked **and threaded**. It is in the table because leaving it out
  would flatter blast, but it is not a language comparison: most of its advantage
  is algorithm and multiple cores.

Both are CPU only. Neither column here touches the GPU.

## Results

GFLOP/s, higher is better. Median of three runs.

| size | blast strided | blast flat | burst naive | burst tuned |
|---:|---:|---:|---:|---:|
| 128² | 2.83 | 3.31 | 5.14 | 55.0 |
| 256² | 2.61 | 2.86 | 3.76 | 181 |
| 512² | 2.58 | 2.73 | 3.52 | 233 |

### Reading this

- **On the identical naive algorithm, Blood is about 1.3× slower than Rust.**
  At 512², blast flat does 2.73 GFLOP/s against burst naive's 3.52. For a
  language whose first public release was seven days before this was measured,
  that is close.
- **Strided indexing costs about 5–15%.** blast strided against blast flat.
  That is the price of views, and it buys transpose for free.
- **The tuned kernel is ~85× faster than blast, and that is not about Blood.**
  It is cache blocking, register blocking and 12 cores. blast is a single-
  threaded triple loop. The honest comparison is the naive column; the tuned
  column shows how far blast is from being useful, which is a long way.

### Overflow checks

Blood keeps integer overflow checks on in release builds, and its own
documentation says to compare against a rival that does the same. Rebuilding the
Rust side with `-C overflow-checks=yes`:

| size | burst naive, checks off | burst naive, checks on |
|---:|---:|---:|
| 128² | 5.14 | 4.06 |
| 256² | 3.76 | 3.52 |
| 512² | 3.52 | 3.40 |

At 512² the checks cost Rust about 3.5%, so they do not explain the remaining
gap.

## Reproducing

Blood half:

```sh
cd blood && blood run --release
```

Rust half (needs a burst checkout; adjust the path in `bench/Cargo.toml`):

```sh
cd bench && cargo run --release
```

Rust half with overflow checks, as Blood's documentation suggests:

```sh
cd bench && RUSTFLAGS="-C overflow-checks=yes" cargo run --release
```

## Floating point agreement

Not a speed measurement, but the thing that makes the comparison meaningful at
all. Adding `0.1f32` to itself 16,777,216 times:

| | result |
|---|---|
| true value | 1,677,721.6 |
| Blood 0.0.26, debug **and** release | 1,935,089 |
| Rust, `rustc -O` | 1,935,089 |
| C, `clang -O0 -ffp-contract=off` | 1,935,089 |
| pairwise summation (Blood) | 1,677,721.8 |

Blood, Rust and C agree exactly. Blood does not reassociate float reductions and
does not contract into fused multiply-add behind your back. The Blood figures are
asserted as a test in `blood/verify.blood`:

```sh
cd blood && blood test -k reassociated
```

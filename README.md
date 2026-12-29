# blast

A small tensor library with reverse-mode autograd, written in
[Blood](https://blood-lang.org).

It is a sibling of **burst**, the same thing written in Rust. The two exist side
by side on purpose: same operations, same inputs, same machine, so one can be
measured against the other. This repository is the Blood half.

> **Scope.** This is a scoping proof, not a finished library. It has strided
> tensors, zero-copy views, elementwise ops, matmul and reverse-mode autograd
> over a small graph — roughly the first two lessons of burst, which has twenty.
> It is here to answer "can Blood do this at all", and it says yes with caveats.
> See [What this does not do](#what-this-does-not-do).

## Why

A tensor library is a good stress test for a systems language. It needs
contiguous typed buffers, precise control over layout and strides, cheap views
that alias one buffer, predictable floating-point, and a way off the CPU. If a
language can carry a tensor library it can carry most things.

Blood is from [Anomaly](https://github.com/anomalyco/blood), the team behind
OpenCode. It is **early pre-alpha** and promises no backward compatibility
before 1.0, so treating it as load-bearing would be a mistake today. The point
of blast is to find out what it can already do, with evidence.

## What works

- **Strided tensors.** A layout is shape + strides + offset, exactly as in
  PyTorch and burst. Element `[i, j]` lives at
  `offset + i*strides[0] + j*strides[1]`.
- **Zero-copy views.** Transpose swaps strides; no number moves. A test asserts
  that `a[1,2]` and `t[2,1]` read the same slot of the same buffer.
- **Broadcasting is a stride of zero.** A row viewed over many rows costs
  nothing; every row reads the same numbers.
- **Matmul that reads through layouts**, so a transposed operand needs no copy.
  Built on `std.f32.fma`.
- **Reverse-mode autograd** over add, multiply, matmul and sum. Verified
  against central differences computed in `f64`: relative error below `1e-4` on
  every element of both matmul operands.
- **Floating-point agrees with Rust bit for bit.** See
  [Floating point](#floating-point).

## What this does not do

- **No GPU.** `MTLCreateSystemDefaultDevice` is reachable from Blood (that is
  proven — see [Metal](#metal)), but no compute kernel is dispatched here. burst
  runs training end to end on Metal; blast does not.
- **No tuned CPU kernel.** The matmul is a naive triple loop. burst has a
  cache-blocked, register-blocked, threaded one. The benchmark below compares
  like with like *and* shows the gap to burst's tuned kernel, because hiding it
  would be dishonest.
- **No neural-network layers, optimizers, or training loop.**
- **One float type.** `f32` only.
- **Autograd allocates freely.** The backward pass clones node values rather
  than fight the borrow checker. Correct, not fast.

## Layout

```
blood/     the Blood package: layout, matmul, autograd, tests, benchmark entry
bench/     a Rust harness that times burst the same way, for comparison
```

## Running it

Install the toolchain. **The version is pinned**: Blood breaks between releases,
so a newer one may not compile this.

```sh
curl -fsSL https://blood-lang.org/install.sh | sh -s -- --version 0.0.26
export PATH="$HOME/.blood/bin:$PATH"
```

Then, from the repository root:

```sh
cd blood && blood test
```

To run the benchmark:

```sh
cd blood && blood run --release
```

## Comparing against burst

`bench/` is a small Rust program that times burst's matmul with the same sizes,
the same repetition counts, the same input values and the same GFLOP/s formula
as `blood/main.blood`. Anything less controlled is not a comparison.

It depends on a burst checkout by path. Adjust the path in `bench/Cargo.toml`
if yours lives elsewhere, then:

```sh
cd bench && cargo run --release
```

Both halves print seconds per call and GFLOP/s. Run them on an otherwise idle
machine; these numbers move a lot under load.

### Measured numbers

See [BENCHMARKS.md](BENCHMARKS.md), which records what was measured, on what,
and the exact commands that produce it. No number appears there that was not
measured on the machine named in it.

## Floating point

Blood's arithmetic is strict IEEE 754 by default. There is no fast-math flag,
and release builds do not reassociate float reductions.

Adding `0.1f32` to itself 16,777,216 times gives **1,935,089** in Blood. The
true value is 1,677,721.6; the shortfall is the running total growing until each
`0.1` rounds away. The same loop gives the same 1,935,089 in Rust (`rustc -O`)
and in C (`clang -O0 -ffp-contract=off`). Debug and release builds of Blood
agree, which rules out the optimizer splitting the reduction.

That agreement is the whole basis of comparing blast with burst: if the two
languages rounded differently there would be nothing to compare.

Pairwise summation of the same numbers gives 1,677,721.8 — the error grows like
`log(n)` instead of `n`. Both are in `blood/verify.blood` as tests.

## Metal

Blood reaches Apple's frameworks through its C and Objective-C FFI. Declaring
the framework in `package.blood`:

```blood
ffi: Ffi {
    symbols: ["MTLCreateSystemDefaultDevice"]
    macos: Link { frameworks: ["Metal", "Foundation"], libs: ["objc"] }
}
```

and the function as an `extern service` is enough to get a real device back.
This was verified on an Apple Silicon Mac with Blood 0.0.26; it is not wired
into blast itself, because a working compute pipeline is a much larger job than
getting a device handle.

Blood's own `objc` package is marked workspace-only, so it cannot be added as a
dependency. Objective-C handles have to be declared by hand as
`@repr(transparent) struct H { priv raw: u64 }`, which is what the snippet above
does.

## Licence

blast is AGPL-3.0-or-later. See [LICENSE](LICENSE).

The Blood compiler and its standard library are MIT, which is compatible: blast
can be AGPL while being built with and linked against MIT-licensed code. blast
vendors no Blood source.

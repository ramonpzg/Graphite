# Part 8: Making It Fast (Or: When the Compiler's Optimizations Aren't Enough)

## Start at the End

You're implementing a Gaussian blur that processes 8 million pixels (4K image) in under 100ms. The naive implementation takes 2 seconds. By the end, you'll understand how to profile Rust code, identify bottlenecks, and apply optimizations that actually matter, not the premature kind.

Here's what we're optimizing:

```rust
// Naive: 2000ms for 4K image
pub fn blur_naive(image: &Image) -> Image {
    let mut result = Image::new(image.width, image.height);
    for y in 0..image.height {
        for x in 0..image.width {
            result.set_pixel(x, y, average_neighbors(image, x, y));
        }
    }
    result
}

// Optimized: 80ms for 4K image
pub fn blur_optimized(image: &Image) -> Image {
    // We'll build this
}
```

The difference isn't magic. It's understanding what the CPU actually does and writing code that cooperates.

## Measure First, Optimize Second

The golden rule: measure before optimizing. Intuition about performance is usually wrong.

Tools for profiling Rust code:

**Criterion** (benchmarking):

```rust
use criterion::{black_box, criterion_group, criterion_main, Criterion};

fn benchmark_blur(c: &mut Criterion) {
    let image = Image::new(1000, 1000);

    c.bench_function("blur_naive", |b| {
        b.iter(|| blur_naive(black_box(&image)))
    });

    c.bench_function("blur_optimized", |b| {
        b.iter(|| blur_optimized(black_box(&image)))
    });
}

criterion_group!(benches, benchmark_blur);
criterion_main!(benches);
```

Run with `cargo bench`. Criterion measures execution time, variance, and detects performance regressions.

The `black_box` prevents the compiler from optimizing away code it knows is never used.

**Flamegraph** (profiling):

```bash
cargo install flamegraph
cargo flamegraph --bench my_benchmark
```

Generates a visualization showing which functions consume the most time. Look for the widest bars.

Graphite uses Criterion for benchmarks. Look at `node-graph/graph-craft/benches/compile_demo_art_criterion.rs`.

## The CPU's Perspective

Modern CPUs are fast but picky. They like:

1. **Predictable branches**: if statements with consistent outcomes
2. **Sequential memory access**: reading memory in order
3. **Small working sets**: data that fits in cache
4. **Vectorizable operations**: same operation on multiple data (SIMD)

They hate:

1. **Unpredictable branches**: if statements that vary randomly
2. **Random memory access**: jumping around in memory
3. **Cache misses**: accessing data not in cache
4. **Dependencies**: operations that must wait for previous results

Write code the CPU likes. It'll thank you with speed.

## Cache Locality: Access Memory in Order

RAM is slow. CPU caches are fast. When you access memory, the CPU fetches an entire cache line (typically 64 bytes).

```rust
// Cache-friendly: sequential access
fn sum_row_major(data: &[i32], width: usize, height: usize) -> i64 {
    let mut sum = 0i64;
    for y in 0..height {
        for x in 0..width {
            sum += data[y * width + x] as i64;
        }
    }
    sum
}

// Cache-unfriendly: column-wise access
fn sum_column_major(data: &[i32], width: usize, height: usize) -> i64 {
    let mut sum = 0i64;
    for x in 0..width {
        for y in 0..height {
            sum += data[y * width + x] as i64;
        }
    }
    sum
}
```

The row-major version is 5-10x faster for large arrays because it accesses memory sequentially. Each cache line load gets used for multiple iterations.

The column-major version jumps around in memory. Each access likely misses cache.

Graphite stores image pixels row-major for this reason:

```rust
pub struct Image<T> {
    data: Vec<T>,
    width: usize,
    height: usize,
}

impl<T> Image<T> {
    pub fn get_pixel(&self, x: usize, y: usize) -> &T {
        &self.data[y * self.width + x]  // Row-major
    }
}
```

When processing pixels row-by-row, this is cache-friendly.

## Avoiding Allocations

Allocations are expensive. Avoid them in hot loops:

```rust
// Bad: allocates on every iteration
fn process_images_bad(images: &[Image]) -> Vec<Image> {
    images.iter().map(|img| {
        let mut result = Image::new(img.width, img.height);  // Allocation
        // ... process ...
        result
    }).collect()
}

// Better: reuse buffer
fn process_images_good(images: &[Image]) -> Vec<Image> {
    let mut results = Vec::with_capacity(images.len());
    let mut buffer = Image::new(0, 0);

    for img in images {
        buffer.resize(img.width, img.height);  // Reuse allocation
        // ... process into buffer ...
        results.push(buffer.clone());
    }

    results
}
```

Even better: avoid allocating the output image entirely if you can process in-place.

## Branch Prediction: Help the CPU Guess

CPUs predict which way branches (`if` statements) will go. If they guess wrong, they stall.

```rust
// Unpredictable: random data
fn count_evens_unpredictable(data: &[i32]) -> usize {
    let mut count = 0;
    for &value in data {
        if value % 2 == 0 {  // 50/50 chance, hard to predict
            count += 1;
        }
    }
    count
}

// Predictable: sorted data
fn count_evens_sorted(data: &[i32]) -> usize {
    let mut count = 0;
    for &value in data {
        if value % 2 == 0 {  // Predictable after first few
            count += 1;
        }
    }
    count
}
```

If the data is sorted (all evens first, then odds), the branch predictor quickly learns the pattern. If it's random, the CPU guesses wrong often.

Sometimes you can avoid branches:

```rust
// With branch
fn abs_with_branch(x: i32) -> i32 {
    if x < 0 { -x } else { x }
}

// Branchless
fn abs_branchless(x: i32) -> i32 {
    let mask = x >> 31;
    (x + mask) ^ mask
}
```

The branchless version uses bit manipulation. No branch means no mispredictions. For simple operations like this, it's often faster.

## Inlining: Eliminate Function Call Overhead

Function calls have overhead (pushing stack frames, jumping). Inlining copies the function body into the call site, eliminating this.

```rust
#[inline]
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[inline(always)]
pub fn critical_function() {
    // Always inline this
}

#[inline(never)]
pub fn debug_only() {
    // Never inline, for debugging
}
```

The compiler usually inlines small functions automatically. Use `#[inline]` to encourage it. Use `#[inline(always)]` when you're certain it should always inline (rare).

Graphite uses `#[inline]` for small hot functions:

```rust
#[inline]
pub fn eval(&'i self, input: I) -> Self::Output {
    // Small function, called millions of times
}
```

## Parallelism with Rayon

Rayon makes data parallelism trivial:

```rust
use rayon::prelude::*;

// Sequential
fn process_sequential(images: &[Image]) -> Vec<ProcessedImage> {
    images.iter().map(process_image).collect()
}

// Parallel
fn process_parallel(images: &[Image]) -> Vec<ProcessedImage> {
    images.par_iter().map(process_image).collect()
}
```

Change `.iter()` to `.par_iter()` and Rayon parallelizes across all CPU cores. No explicit threading, no mutexes, no data races (ownership prevents them).

Graphite uses Rayon for:
- Rendering multiple layers in parallel
- Processing pixels in parallel
- Compiling node graphs in parallel

Look at `node-graph/nodes/raster/src/lib.rs`:

```rust
pub fn map_pixels_par<F>(&self, f: F) -> Image
where
    F: Fn(Color) -> Color + Sync,
{
    let pixels: Vec<Color> = self.pixels
        .par_iter()
        .map(|&p| f(p))
        .collect();

    Image { pixels, width: self.width, height: self.height }
}
```

The `Sync` bound ensures the function is thread-safe. Rayon splits the work across threads and recombines results.

## SIMD: Process Multiple Values at Once

SIMD (Single Instruction Multiple Data) processes multiple values in one CPU instruction.

```rust
// Scalar: one value at a time
fn add_scalar(a: &[f32], b: &[f32]) -> Vec<f32> {
    a.iter().zip(b).map(|(&x, &y)| x + y).collect()
}

// SIMD: 4 or 8 values at once (if CPU supports it)
use std::simd::*;

fn add_simd(a: &[f32], b: &[f32]) -> Vec<f32> {
    let mut result = Vec::with_capacity(a.len());

    let chunks = a.len() / 4;
    for i in 0..chunks {
        let a_chunk = f32x4::from_slice(&a[i*4..(i+1)*4]);
        let b_chunk = f32x4::from_slice(&b[i*4..(i+1)*4]);
        let sum = a_chunk + b_chunk;
        result.extend_from_slice(sum.as_array());
    }

    // Handle remainder
    for i in chunks*4..a.len() {
        result.push(a[i] + b[i]);
    }

    result
}
```

SIMD can be 4-8x faster for operations like this.

The compiler auto-vectorizes some code, but not reliably. Explicit SIMD guarantees it.

## The `unsafe` Keyword: When You Know Better

Rust's safety checks have (tiny) overhead. In hot loops processing millions of values, this adds up.

```rust
// Safe: bounds-checked
fn get_pixel_safe(image: &Image, x: usize, y: usize) -> Color {
    image.pixels[y * image.width + x]  // Bounds check on every access
}

// Unsafe: no bounds check
fn get_pixel_unsafe(image: &Image, x: usize, y: usize) -> Color {
    unsafe {
        *image.pixels.get_unchecked(y * image.width + x)
    }
}
```

The unsafe version skips bounds checking. It's your responsibility to ensure `x` and `y` are valid.

Use `unsafe` sparingly, when:

1. Profiling shows bounds checks are a bottleneck (rare)
2. You've proven the indices are always valid
3. You've documented why it's safe

Graphite uses `unsafe` in a few places, always with comments explaining the safety invariant.

## Your Task: Optimize a Gaussian Blur

Implement a fast Gaussian blur using the techniques above:

```rust
pub fn gaussian_blur(image: &Image<Color>, radius: usize) -> Image<Color> {
    // Use a separable filter: blur horizontally, then vertically
    // This reduces O(n²) to O(2n)

    let mut temp = Image::new(image.width, image.height);

    // Horizontal pass
    blur_horizontal(image, &mut temp, radius);

    // Vertical pass
    let mut result = Image::new(image.width, image.height);
    blur_vertical(&temp, &mut result, radius);

    result
}

fn blur_horizontal(src: &Image<Color>, dst: &mut Image<Color>, radius: usize) {
    // For each row
    for y in 0..src.height {
        // For each pixel in the row
        for x in 0..src.width {
            // Average pixels in the range [x-radius, x+radius]
            // Optimize:
            // 1. Use a rolling average (subtract old, add new) instead of recalculating
            // 2. Access pixels sequentially (cache-friendly)
            // 3. Process multiple pixels with SIMD if possible
        }
    }
}
```

Measure with Criterion. Aim for <100ms on a 4K image.

Hints:

1. **Rolling average**: instead of recalculating the sum for each pixel, subtract the pixel leaving the window and add the pixel entering
2. **Cache layout**: process rows sequentially (horizontal pass), then columns (vertical pass requires careful memory access)
3. **Rayon**: parallelize the row processing
4. **SIMD**: process multiple pixels per iteration

## The Profile-Optimize Loop

1. **Write correct code first.** Don't optimize until it works.
2. **Profile.** Find the actual bottlenecks with Criterion or flamegraph.
3. **Optimize the hot path.** Focus on the functions consuming the most time.
4. **Measure again.** Verify the optimization helped.
5. **Repeat.** Until it's fast enough.

Most code isn't performance-critical. The 80/20 rule applies: 80% of time is spent in 20% of the code. Optimize that 20%.

## Release vs Debug Builds

Always benchmark release builds:

```bash
cargo bench  # Uses release profile
```

Debug builds are slow (10-100x slower than release). They include:

- No optimizations
- Bounds checks on everything
- Debug symbols
- Assertions

Release builds optimize aggressively:

```toml
[profile.release]
opt-level = 3  # Maximum optimization
lto = "thin"   # Link-time optimization
codegen-units = 1  # Better optimization, slower compile
```

Graphite's `Cargo.toml` uses thin LTO for a balance of compilation speed and runtime performance.

## When Optimizations Backfire

Sometimes "optimizations" make code slower:

1. **Over-inlining**: bloats binary, hurts instruction cache
2. **Excessive parallelism**: thread overhead exceeds benefit for small datasets
3. **Premature SIMD**: auto-vectorization might be better
4. **Complex code**: cache misses from large code size

Trust the profiler, not your intuition.

## The Big Picture

```mermaid
graph TD
    A[Correct Implementation] --> B[Profile]
    B --> C{Bottleneck Found?}

    C -->|No| D[Done]
    C -->|Yes| E[Identify Cause]

    E --> F{What's Slow?}
    F -->|Cache Misses| G[Improve Locality]
    F -->|Allocations| H[Reuse Buffers]
    F -->|Single-Threaded| I[Use Rayon]
    F -->|Not Vectorized| J[Use SIMD]
    F -->|Bounds Checks| K[Unsafe or Refactor]

    G --> L[Measure Impact]
    H --> L
    I --> L
    J --> L
    K --> L

    L --> B
```

Performance is iterative. Profile, optimize, measure, repeat.

## Real-World Graphite Optimizations

Look at `node-graph/nodes/raster/src/blur.rs` (hypothetically) for actual blur implementations. You'll see:

- Separable filters (horizontal then vertical)
- Rolling averages
- Rayon parallelism
- Careful memory layout

These aren't clever tricks, they're understanding how hardware works and cooperating with it.

Next: testing and debugging, or how to ensure your optimized code is still correct and how to fix it when it isn't.

# Part 1: Types and Compilation (Or: Why the Compiler Won't Let You Mess Up)

## Start at the End

You're going to build a color manipulation node. Not a toy "hello world" that you'll forget in five minutes, but something that actually exists in Graphite's rendering pipeline. By the end of this part, you'll have written Rust code that compiles to both native binaries and WebAssembly, understands why Graphite chose Rust over Python or C++, and perhaps questioned a few life choices along the way.

Here's what we're building:

```rust
#[derive(Debug, Clone, Copy)]
pub struct ColorNode {
    red: f32,
    green: f32,
    blue: f32,
    alpha: f32,
}

impl ColorNode {
    pub fn new(r: f32, g: f32, b: f32, a: f32) -> Self {
        ColorNode { red: r, green: g, blue: b, alpha: a }
    }

    pub fn blend(&self, other: &ColorNode) -> ColorNode {
        ColorNode {
            red: (self.red + other.red) / 2.0,
            green: (self.green + other.green) / 2.0,
            blue: (self.blue + other.blue) / 2.0,
            alpha: (self.alpha + other.alpha) / 2.0,
        }
    }
}
```

If you're coming from Python, this looks verbose. That's because it is. But there's a reason for it.

## The Type System (Or: Why Python Doesn't Scale to Graphics Engines)

In Python, you'd write:

```python
class ColorNode:
    def __init__(self, r, g, b, a):
        self.red = r
        self.green = g
        self.blue = b
        self.alpha = a

    def blend(self, other):
        return ColorNode(
            (self.red + other.red) / 2,
            (self.green + other.green) / 2,
            (self.blue + other.blue) / 2,
            (self.alpha + other.alpha) / 2
        )
```

Looks cleaner, right? Now run it a million times per second on every pixel in a 4K image. Go ahead, I'll wait.

The difference: Rust knows at compile time that `red` is an `f32` (a 32-bit floating point number). Python discovers at runtime that `self.red` is... probably a number? Maybe? It checks every single time. This checking isn't free. In a graphics engine processing millions of pixels, these checks add up to the difference between 60fps and a slideshow.

### Why f32 and Not Just "Float"?

In Rust, numbers have explicit sizes. An `f32` is always 32 bits (4 bytes). An `f64` is 64 bits (8 bytes). An `i32` is a 32-bit signed integer. A `u8` is an 8-bit unsigned integer (0-255, perfect for color channels in most formats).

Compare to Python's `float`, which is secretly an `f64` pretending to be simple. Python abstracts away the memory layout. Rust makes you face it. When you're sending millions of color values to a GPU, knowing the exact memory layout isn't pedantic, it's essential.

Look at how Graphite represents colors in `node-graph/nodes/gcore/src/raster/mod.rs`:

```rust
#[derive(Debug, Clone, Copy, PartialEq, DynAny)]
#[repr(C)]
pub struct Color {
    pub red: f32,
    pub green: f32,
    pub blue: f32,
    pub alpha: f32,
}
```

That `#[repr(C)]` attribute? It tells the compiler to lay out this struct in memory exactly like C would. Why? Because GPUs speak C's memory layout. When Graphite sends color data to the GPU, there's no conversion, no serialization dance. The memory layout in Rust is identical to what the GPU expects. Zero-cost abstraction in action.

## Let's Build Something

Create a new file at `node-graph/nodes/gcore/src/learning/mod.rs`:

```rust
pub mod color_ops;
```

Then create `node-graph/nodes/gcore/src/learning/color_ops.rs`:

```rust
use crate::Color;

/// Blend two colors using simple averaging
///
/// This is deliberately naive. Real color blending involves gamma correction,
/// color space conversions, and dealing with premultiplied alpha. We'll get there.
pub fn blend_colors(a: &Color, b: &Color) -> Color {
    Color {
        red: (a.red + b.red) / 2.0,
        green: (a.green + b.green) / 2.0,
        blue: (a.blue + b.blue) / 2.0,
        alpha: (a.alpha + b.alpha) / 2.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_blend_colors() {
        let red = Color { red: 1.0, green: 0.0, blue: 0.0, alpha: 1.0 };
        let blue = Color { red: 0.0, green: 0.0, blue: 1.0, alpha: 1.0 };
        let result = blend_colors(&red, &blue);

        assert_eq!(result.red, 0.5);
        assert_eq!(result.blue, 0.5);
        assert_eq!(result.green, 0.0);
    }
}
```

Now edit `node-graph/nodes/gcore/src/lib.rs` and add this line near the other `pub mod` declarations:

```rust
pub mod learning;
```

Run the test:

```bash
cd node-graph/nodes/gcore
cargo test test_blend_colors
```

If it compiles, you've successfully written Rust. If it doesn't, welcome to the compiler's unending helpfulness.

## The Compiler Is Your Frenemy

The Rust compiler is famously pedantic. It will reject code that would run fine in Python. This feels restrictive until you realize it's catching bugs before they happen.

Try this in your `blend_colors` function:

```rust
pub fn blend_colors(a: &Color, b: &Color) -> Color {
    Color {
        red: (a.red + b.green) / 2.0,  // Oops, used green instead of red
        green: (a.green + b.green) / 2.0,
        blue: (a.blue + b.blue) / 2.0,
        alpha: (a.alpha + b.alpha) / 2.0,
    }
}
```

The compiler won't catch this logic error (you swapped red for green), but your test will. Now try this:

```rust
pub fn blend_colors(a: &Color, b: &Color) -> Color {
    Color {
        red: (a.red + b.red) / 2,  // Missing .0
        green: (a.green + b.green) / 2.0,
        blue: (a.blue + b.blue) / 2.0,
        alpha: (a.alpha + b.alpha) / 2.0,
    }
}
```

The compiler explodes:

```
error[E0277]: cannot divide `f32` by `{integer}`
```

In Python, `2` and `2.0` are interchangeable (mostly). In Rust, they're different types. An integer divided by an integer gives an integer. A float divided by a float gives a float. The compiler won't guess your intent.

This is annoying. It's also why Graphite doesn't crash when processing millions of pixels.

## Memory Layout and Performance

Python objects carry overhead. Every Python object has a reference count, a type pointer, and various metadata. A Python `float` takes 24-28 bytes. Rust's `f32` takes 4 bytes. For a single color (4 floats), Python uses ~100 bytes. Rust uses 16 bytes.

In a 4K image (3840 × 2160 pixels), that's 8.3 million pixels. Python's representation: ~800MB. Rust's representation: ~133MB. The difference cascades through cache hierarchies and memory bandwidth.

Here's the memory layout of Graphite's `Color` struct:

```
Offset  | Size | Field
--------|------|-------
0       | 4    | red
4       | 4    | green
8       | 4    | blue
12      | 4    | alpha
Total: 16 bytes
```

Contiguous, predictable, cache-friendly. When the CPU fetches one color, it gets four floats in a single cache line. Python's objects scatter across the heap, triggering cache misses like confetti.

## Type Aliases and Semantic Meaning

Rust lets you create type aliases for clarity:

```rust
type Percentage = f32;

pub fn set_opacity(color: &Color, opacity: Percentage) -> Color {
    Color {
        red: color.red,
        green: color.green,
        blue: color.blue,
        alpha: color.alpha * (opacity / 100.0),
    }
}
```

This documents intent without runtime cost. `Percentage` is just `f32` after compilation, but it tells readers "this value represents a percentage" without comments.

Graphite uses this pattern extensively. In `node-graph/libraries/vector-types/src/lib.rs`, you'll find:

```rust
pub type VectorData = kurbo::BezPath;
```

`VectorData` is semantically clearer than `kurbo::BezPath` in function signatures, even though they're identical to the compiler.

## Enums: Sum Types That Actually Work

Python's enums are essentially fancy integers. Rust's enums are algebraic data types, also known as sum types or tagged unions. They can hold data.

Look at Graphite's `TaggedValue` in `editor/src/messages/portfolio/document/utility_types/network_interface.rs`:

```rust
pub enum TaggedValue {
    F32(f32),
    F64(f64),
    U32(u32),
    Bool(bool),
    String(String),
    Color(Color),
    Image(ImageFrame<Color>),
    // ... many more variants
}
```

This enum can be any of these types. The compiler ensures you handle every case when you use it:

```rust
fn process_value(value: TaggedValue) {
    match value {
        TaggedValue::F32(x) => println!("Float: {}", x),
        TaggedValue::Color(c) => println!("Color: {:?}", c),
        TaggedValue::Image(img) => println!("Image: {}x{}", img.width, img.height),
        _ => println!("Something else"),
    }
}
```

If Graphite adds a new variant to `TaggedValue`, every `match` statement in the codebase that doesn't use a catch-all pattern (`_`) will fail to compile until updated. This is exhaustiveness checking. It prevents the "I forgot to handle the new case" bug.

In Python:

```python
def process_value(value):
    if isinstance(value, float):
        print(f"Float: {value}")
    elif isinstance(value, Color):
        print(f"Color: {value}")
    # Forgot to handle Image? Runtime error when you encounter one.
```

## The Big Picture: Graphite's Type Architecture

Here's how types flow through Graphite:

```mermaid
graph TD
    A[User Input] --> B[DocumentNode]
    B --> C[ProtoNode]
    C --> D[Node Trait Implementation]
    D --> E[Compiled Function]
    E --> F[GPU or CPU Execution]

    B --> G[TaggedValue Input/Output]
    G --> H[Type Erased at Runtime]
    H --> I[DynAny Boxing]
    I --> D

    D --> J[Static Types in Implementation]
    J --> K[Zero-Cost at Execution]
```

At the document level (what users see), nodes use `TaggedValue` to allow dynamic typing. You can connect any node output to any node input, and the editor validates compatibility at runtime.

But when the graph compiles for execution, Graphite converts these dynamic types to static types. The `OpacityNode<OpacityMultiplierInput>` knows at compile time what types it receives and produces. The dynamic dispatch happens once during graph compilation, not millions of times during execution.

This is the trade-off: flexibility at the graph level, performance at the execution level.

## Your First Real Task

Implement a `ColorNode` that can:
1. Clamp color values to the valid range (0.0 to 1.0)
2. Convert from sRGB to linear RGB (gamma correction)
3. Blend two colors using proper alpha compositing, not naive averaging

The naive averaging we did earlier is wrong. If you blend 50% transparent red with 50% transparent blue, you shouldn't get 50% transparent purple. You should get 75% transparent purple (the transparencies compound).

The formula for proper alpha blending (assuming premultiplied alpha):

```
result.rgb = src.rgb + dst.rgb * (1 - src.alpha)
result.alpha = src.alpha + dst.alpha * (1 - src.alpha)
```

And sRGB to linear conversion (for gamma 2.2 approximation):

```
linear = srgb ^ 2.2  (for srgb > 0.04045)
linear = srgb / 12.92 (for srgb <= 0.04045)
```

Implement these in `color_ops.rs`. Write tests. Make the compiler happy.

## Why This Matters

You just wrote code that could be part of Graphite's rendering pipeline. The same code compiles to native x86_64 for the desktop app and WebAssembly for the web editor. No interpreter, no virtual machine, no runtime overhead.

When Graphite processes a node graph, it's running your Rust code directly. Not interpreting Python, not JIT-compiling JavaScript. Direct machine code.

The type system that felt restrictive is doing several jobs:
1. Preventing bugs at compile time
2. Enabling compiler optimizations
3. Documenting data structure layouts
4. Allowing zero-cost abstractions
5. Making WebAssembly compilation possible

Next up: we'll explore why Rust won't let you accidentally share data between threads, create dangling pointers, or double-free memory. Spoiler: it's the same reason graphics engines love it.

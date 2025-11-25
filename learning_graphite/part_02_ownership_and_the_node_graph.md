# Part 2: Ownership and the Node Graph (Or: Why You Can't Accidentally Corrupt Memory)

## Start at the End

You're building a node graph execution engine. Not a simplified version, but something that mirrors how Graphite actually evaluates its node networks. By the end, you'll understand why Rust's ownership system isn't just safety theater, it's what makes Graphite's zero-copy node graph possible.

Here's a node graph:

```
[Image Input] → [Blur] → [Opacity] → [Output]
```

Each node needs to read the previous node's output without copying the entire image. In Python, you'd pass references everywhere and hope nobody mutates shared data. In C++, you'd pass pointers and hope nobody forgets to free memory. In Rust, the compiler proves these problems can't happen.

## The Ownership Model in 30 Seconds

Every value in Rust has exactly one owner. When the owner goes out of scope, the value is dropped (memory freed). You can:
1. Transfer ownership (move)
2. Borrow immutably (read-only, many readers)
3. Borrow mutably (read-write, exactly one)

That's it. Three rules. They eliminate:
- Use after free
- Double free
- Data races
- Iterator invalidation
- Dangling pointers

In exchange, the compiler sometimes rejects code that would be fine. But would it?

## Let's Break Some Code

Create `node-graph/nodes/gcore/src/learning/graph.rs`:

```rust
use crate::Color;

pub struct ImageData {
    pixels: Vec<Color>,
    width: usize,
    height: usize,
}

impl ImageData {
    pub fn new(width: usize, height: usize) -> Self {
        let size = width * height;
        ImageData {
            pixels: vec![Color { red: 0.0, green: 0.0, blue: 0.0, alpha: 1.0 }; size],
            width,
            height,
        }
    }
}

pub struct BlurNode {
    radius: f32,
}

impl BlurNode {
    pub fn new(radius: f32) -> Self {
        BlurNode { radius }
    }

    pub fn process(&self, image: ImageData) -> ImageData {
        // Naive box blur (deliberately simple)
        // In reality, Graphite uses more sophisticated algorithms
        image // Just return it for now
    }
}

pub struct OpacityNode {
    factor: f32,
}

impl OpacityNode {
    pub fn new(factor: f32) -> Self {
        OpacityNode { factor }
    }

    pub fn process(&self, image: ImageData) -> ImageData {
        // Apply opacity to all pixels
        image // Placeholder
    }
}
```

Now try to build a pipeline:

```rust
pub fn process_pipeline() {
    let image = ImageData::new(100, 100);
    let blur = BlurNode::new(5.0);
    let opacity = OpacityNode::new(0.5);

    let blurred = blur.process(image);
    let result = opacity.process(image); // Error!
}
```

The compiler rejects this:

```
error[E0382]: use of moved value: `image`
  --> src/learning/graph.rs:XX:XX
   |
   | let blurred = blur.process(image);
   |                            ----- value moved here
   | let result = opacity.process(image);
   |                              ^^^^^ value used here after move
```

When you called `blur.process(image)`, you transferred ownership of `image` to the function. It's gone. You can't use it again. This is called a **move**.

In Python:

```python
def process_pipeline():
    image = ImageData(100, 100)
    blur = BlurNode(5.0)
    opacity = OpacityNode(0.5)

    blurred = blur.process(image)
    result = opacity.process(image)  # This "works"
```

Python doesn't move values, it passes references. Both `blurred` and `result` might point to the same underlying data if `process()` mutates in place. Or they might not. You won't know until runtime, and only if you test that exact code path.

## Borrowing: Reading Without Owning

Fix the Rust code by borrowing:

```rust
impl BlurNode {
    pub fn process(&self, image: &ImageData) -> ImageData {
        // Now we borrow image, we don't own it
        // We must create a new ImageData to return
        let mut result = ImageData::new(image.width, image.height);
        // ... do the blur ...
        result
    }
}

impl OpacityNode {
    pub fn process(&self, image: &ImageData) -> ImageData {
        let mut result = ImageData::new(image.width, image.height);
        // ... apply opacity ...
        result
    }
}

pub fn process_pipeline() {
    let image = ImageData::new(100, 100);
    let blur = BlurNode::new(5.0);
    let opacity = OpacityNode::new(0.5);

    let blurred = blur.process(&image); // Borrow
    let result = opacity.process(&image); // Borrow again
    // `image` is still valid here
}
```

The `&` means "borrow this." The original owner (`process_pipeline`) still owns `image`. The functions just get temporary read access.

But we're allocating new images every time. In a graphics engine processing thousands of frames, this is death by a thousand allocations.

## How Graphite Actually Does It

Look at `node-graph/graph-craft/src/document.rs`:

```rust
pub struct DocumentNode {
    pub inputs: Vec<NodeInput>,
    pub implementation: DocumentNodeImplementation,
    // ...
}
```

And `node-graph/interpreted-executor/src/lib.rs`:

```rust
pub struct BorrowStack<'a> {
    // Stores references to node outputs with explicit lifetimes
}
```

That `'a` is a **lifetime**. It tells the compiler how long borrowed references are valid. Graphite's node graph creates a `BorrowStack` that holds references to node outputs. Each node borrows from the stack, processes data, and pushes its result back onto the stack.

The compiler ensures:
1. No node outlives the data it references
2. No two nodes mutably access the same data simultaneously
3. All references are valid when used

This is checked at compile time. Zero runtime cost.

## Lifetimes: The Part Everyone Hates

Lifetimes are Rust's solution to the question "how long is this reference valid?"

Simple version:

```rust
fn get_first<'a>(values: &'a [Color]) -> &'a Color {
    &values[0]
}
```

The `'a` says: "the returned reference is valid as long as the input reference is valid." The compiler tracks this.

```rust
fn broken() -> &Color {
    let values = vec![Color { red: 1.0, green: 0.0, blue: 0.0, alpha: 1.0 }];
    &values[0] // Error! values is dropped when function returns
}
```

The compiler prevents returning a reference to data that's about to be freed. In C, this compiles and creates a dangling pointer. In Python, the garbage collector handles it (with runtime overhead). In Rust, it's a compile error.

Graphite uses explicit lifetimes extensively in the node system. Look at `node-graph/nodes/gcore/src/ops.rs`:

```rust
pub trait Node<'i, I>: 'i {
    type Output;
    fn eval(&'i self, input: I) -> Self::Output;
}
```

The `'i` lifetime ties the node's lifetime to how long it can be evaluated. This prevents nodes from being dropped while the graph is still executing them.

## Mutable Borrowing: The One Writer Rule

Immutable borrows (`&T`) can have many simultaneous readers. Mutable borrows (`&mut T`) can have exactly one at a time.

```rust
pub fn apply_opacity_in_place(image: &mut ImageData, factor: f32) {
    for pixel in &mut image.pixels {
        pixel.alpha *= factor;
    }
}

pub fn process() {
    let mut image = ImageData::new(100, 100);
    apply_opacity_in_place(&mut image, 0.5);
    apply_opacity_in_place(&mut image, 0.8);
}
```

Each mutable borrow is exclusive. When `apply_opacity_in_place` borrows `&mut image`, nothing else can access `image` (not even read-only) until the function returns.

This prevents data races at compile time. In Python:

```python
def process():
    image = ImageData(100, 100)
    thread1 = Thread(target=apply_opacity, args=(image, 0.5))
    thread2 = Thread(target=apply_opacity, args=(image, 0.8))
    thread1.start()
    thread2.start()
    # Good luck figuring out what happened to your image
```

In Rust, this doesn't compile. You can't send a mutable reference to two threads. The compiler forces you to use synchronization primitives (`Mutex`, `RwLock`, etc.), making the potential for race conditions explicit.

## Clone vs Copy: When to Duplicate

Some types implement `Copy`:

```rust
let a = 5;
let b = a; // a is copied, both a and b are valid
```

Integers, floats, and other simple types are `Copy`. When you assign them, Rust copies the bits.

But `ImageData` doesn't implement `Copy`. Why? Because copying a million-pixel image on every assignment would be insane.

```rust
let image1 = ImageData::new(1000, 1000);
let image2 = image1; // Moved, not copied
// image1 is invalid here
```

If you want to duplicate it, be explicit:

```rust
let image1 = ImageData::new(1000, 1000);
let image2 = image1.clone(); // Explicit copy
// Both valid, but you paid the allocation cost
```

Graphite's `Color` is `Copy` (it's just 16 bytes, copying is cheaper than managing ownership). But `ImageFrame` is not (it contains heap-allocated pixel data).

Look at `node-graph/nodes/gcore/src/raster/mod.rs`:

```rust
#[derive(Debug, Clone, Copy, PartialEq, DynAny)]
#[repr(C)]
pub struct Color {
    // Copy is fine, it's tiny
}

#[derive(Clone, PartialEq, DynAny)]
pub struct ImageFrame<Pixel> {
    // No Copy, contains Vec which allocates
}
```

## Building a Real Node Graph

Let's implement a simplified version of Graphite's node evaluation:

```rust
pub trait Node {
    type Input;
    type Output;

    fn eval(&self, input: Self::Input) -> Self::Output;
}

impl Node for BlurNode {
    type Input = ImageData;
    type Output = ImageData;

    fn eval(&self, input: Self::Input) -> Self::Output {
        // Take ownership, return ownership
        // This is fine for a simple pipeline
        input // Placeholder
    }
}

pub struct Pipeline<N1, N2>
where
    N1: Node,
    N2: Node<Input = N1::Output>,
{
    first: N1,
    second: N2,
}

impl<N1, N2> Node for Pipeline<N1, N2>
where
    N1: Node,
    N2: Node<Input = N1::Output>,
{
    type Input = N1::Input;
    type Output = N2::Output;

    fn eval(&self, input: Self::Input) -> Self::Output {
        let intermediate = self.first.eval(input);
        self.second.eval(intermediate)
    }
}
```

Now you can chain nodes:

```rust
let pipeline = Pipeline {
    first: BlurNode::new(5.0),
    second: OpacityNode::new(0.5),
};

let image = ImageData::new(100, 100);
let result = pipeline.eval(image);
```

Each node owns its input temporarily, processes it, and returns the output. Ownership flows through the pipeline. No copies unless needed.

## The BorrowStack Pattern

Graphite's actual implementation is more sophisticated. Look at `node-graph/interpreted-executor/src/lib.rs`:

```rust
pub struct BorrowStack<'a> {
    stack: Vec<Box<dyn DynAny + 'a>>,
}
```

This holds type-erased values with a lifetime `'a`. When a node executes:

1. It pops inputs from the stack (borrows)
2. Processes them
3. Pushes the output back (transfers ownership to the stack)

The lifetime `'a` ensures no node can return a reference to data that will be invalidated when the stack is cleared.

This is the sophisticated version of what we built. The ownership rules are the same, but the implementation uses dynamic dispatch (`dyn DynAny`) to allow different types in the same graph.

## Why This Matters for Performance

In Python, every value is reference-counted. Every assignment increments a counter. Every deletion decrements it. When it hits zero, memory is freed. This happens at runtime, constantly.

In C++, you can use smart pointers (`shared_ptr`, `unique_ptr`) to get similar safety. But the reference counting still happens at runtime.

In Rust, ownership is tracked at compile time. The generated code has no reference counting overhead for owned values. When you move `image` into `blur.process()`, the compiler knows exactly when to free it. No runtime checks.

Borrow checking is free at runtime. The `&` and `&mut` are compile-time concepts. At runtime, they're just pointers. The safety comes from the compiler proving you're using them correctly.

## The Rough Edges

Ownership is great until it isn't. Circular references are hard. Multiple owners are awkward. Caching is tricky.

Graphite works around this with:
- `Rc<T>` and `Arc<T>` for shared ownership (with runtime reference counting)
- `RefCell<T>` for interior mutability (runtime borrow checking)
- Careful design to avoid needing these where performance matters

Look at `editor/src/messages/portfolio/document/node_graph/document_node_types.rs`:

```rust
pub inputs: Vec<NodeInput>,
```

This `Vec` is owned by the `DocumentNode`. When the node is dropped, the `Vec` is dropped, which drops all the `NodeInput`s. No manual memory management, no leaks, no use-after-free.

But in `node-graph/graph-craft/src/document.rs`, you'll find:

```rust
pub network: HashMap<NodeId, DocumentNode>,
```

Nodes reference each other by `NodeId`, not by pointer. This avoids ownership cycles. When evaluating the graph, Graphite looks up nodes by ID, borrows them, and executes them. The `HashMap` owns all the nodes, and the lifetime system ensures borrowed nodes don't outlive the map.

## Your Task

Implement a proper blur operation in `BlurNode::process()`. Use a box blur (average the pixels in a square around each pixel).

The naive approach:

```rust
for y in 0..image.height {
    for x in 0..image.width {
        let mut sum = Color { red: 0.0, green: 0.0, blue: 0.0, alpha: 0.0 };
        let mut count = 0;

        for dy in -(radius as isize)..=(radius as isize) {
            for dx in -(radius as isize)..=(radius as isize) {
                let nx = (x as isize + dx).max(0).min(image.width as isize - 1) as usize;
                let ny = (y as isize + dy).max(0).min(image.height as isize - 1) as usize;
                let pixel = &image.pixels[ny * image.width + nx];
                sum.red += pixel.red;
                sum.green += pixel.green;
                sum.blue += pixel.blue;
                sum.alpha += pixel.alpha;
                count += 1;
            }
        }

        result.pixels[y * image.width + x] = Color {
            red: sum.red / count as f32,
            green: sum.green / count as f32,
            blue: sum.blue / count as f32,
            alpha: sum.alpha / count as f32,
        };
    }
}
```

This borrows `image` immutably many times (reading pixels) while building a new `result`. The borrow checker allows this because reads don't invalidate each other.

Now make it work in parallel using Rayon (hint: look at how Graphite uses it in `node-graph/nodes/raster/src/lib.rs`).

## The Ownership Mindset

Coming from Python, ownership feels like the compiler is actively hostile. It's not. It's enforcing rules that prevent entire categories of bugs.

When you write Rust, you think about:
- Who owns this data?
- How long does it need to live?
- Who needs to read it?
- Who needs to modify it?

These questions exist in Python too. You just answer them implicitly, and sometimes incorrectly. Rust makes you answer them explicitly.

In a graphics engine processing millions of pixels across multiple threads, implicit answers lead to data races, corruption, and crashes. Explicit answers, enforced by the compiler, lead to Graphite rendering your artwork correctly every time.

Next: we'll explore traits and generics, which is how Graphite builds a node system that works with any type without sacrificing performance.

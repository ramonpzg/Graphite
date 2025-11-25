# Part 3: Traits and Generic Nodes (Or: How to Write One Function That Works With Everything)

## Start at the End

You're implementing a generic `MapNode` that applies a function to every element in a collection. Not a toy example, but the actual pattern Graphite uses to apply operations to every pixel in an image, every point in a vector path, every layer in a document.

By the end, you'll understand why Rust's trait system is more powerful than Python's duck typing and why it enables zero-cost abstractions that would require runtime overhead in most languages.

Here's what we're building:

```rust
pub struct MapNode<F, Input> {
    transform: F,
    _phantom: PhantomData<Input>,
}

impl<'i, F, I, O> Node<'i, Vec<I>> for MapNode<F, I>
where
    F: Fn(I) -> O + 'i,
    I: 'i,
{
    type Output = Vec<O>;

    fn eval(&'i self, input: Vec<I>) -> Self::Output {
        input.into_iter().map(&self.transform).collect()
    }
}
```

If this looks like gibberish, good. By the end of this section, it'll look like common sense.

## Traits: Interfaces That Don't Suck

In Python, you have duck typing: "if it quacks like a duck, it's a duck." In Java, you have interfaces: explicit contracts. Rust has traits: interfaces with superpowers.

Compare Python:

```python
class Renderable:
    def render(self):
        raise NotImplementedError

class Circle(Renderable):
    def render(self):
        return "Drawing a circle"

def draw(obj):
    # Hope obj has a render method
    return obj.render()
```

This works until you pass something without a `render()` method, at which point you get a runtime `AttributeError`.

Rust traits:

```rust
pub trait Renderable {
    fn render(&self) -> String;
}

pub struct Circle {
    radius: f32,
}

impl Renderable for Circle {
    fn render(&self) -> String {
        format!("Drawing a circle with radius {}", self.radius)
    }
}

pub fn draw<T: Renderable>(obj: &T) -> String {
    obj.render()
}
```

The `<T: Renderable>` says: "this function works with any type T that implements Renderable." If you try to call `draw()` with something that doesn't implement `Renderable`, it's a compile error.

But traits are more powerful than interfaces. They support:
- Default implementations
- Associated types
- Generic implementations
- Blanket implementations
- Trait bounds on lifetimes

Let's look at how Graphite uses these.

## The Node Trait

Look at `node-graph/nodes/gcore/src/ops.rs`:

```rust
pub trait Node<'i, I>: 'i {
    type Output;
    fn eval(&'i self, input: I) -> Self::Output;
}
```

This trait says: a `Node` is anything that can evaluate an input of type `I` and produce an `Output`. The `'i` lifetime ties the node's lifetime to its evaluation.

The associated type `Output` is crucial. In a Java-style interface, you'd write:

```java
interface Node<I, O> {
    O eval(I input);
}
```

Both the input and output are generic parameters. In Rust, only the input is a parameter. The output is an **associated type**.

Why? Because for any given `Node` type and input type, there's exactly one output type. A `BlurNode` that takes an `Image` always returns an `Image`. It doesn't make sense to have a `BlurNode<Image, Color>`.

Associated types make the API cleaner:

```rust
fn process<N: Node<'static, Image>>(node: &N, input: Image) -> N::Output {
    node.eval(input)
}
```

vs.

```rust
fn process<N: Node<'static, Image, O>, O>(node: &N, input: Image) -> O {
    node.eval(input)
}
```

The first is clearer. The output type is determined by the node implementation, not specified by the caller.

## Generic Implementations

Here's where it gets interesting. You can implement a trait generically:

```rust
impl<'i, F, I, O> Node<'i, I> for F
where
    F: Fn(I) -> O + 'i,
{
    type Output = O;

    fn eval(&'i self, input: I) -> O {
        self(input)
    }
}
```

This says: any function `F` that takes `I` and returns `O` is automatically a `Node<I>`. Now you can use closures as nodes:

```rust
let double = |x: i32| x * 2;
assert_eq!(double.eval(5), 10);
```

Graphite uses this pattern extensively. Look at `node-graph/nodes/gcore/src/value.rs`:

```rust
impl<'i, T: Copy + 'i> Node<'i, ()> for CopiedNode<T> {
    type Output = T;

    fn eval(&'i self, _: ()) -> T {
        self.0
    }
}
```

A `CopiedNode` wraps a `Copy` type and returns it when evaluated. This is used for constant values in the node graph.

## Trait Bounds: Constraints on Generics

When you write a generic function, you often need to constrain what types are allowed.

```rust
pub fn add<T>(a: T, b: T) -> T {
    a + b  // Error! Not all types can be added
}
```

This doesn't compile because not all types support the `+` operator. Fix it with trait bounds:

```rust
use std::ops::Add;

pub fn add<T: Add<Output = T>>(a: T, b: T) -> T {
    a + b
}
```

Now `T` must implement `Add` where adding two `T`s produces another `T`.

Graphite's node system is heavily generic. Look at `node-graph/nodes/gcore/src/ops.rs`:

```rust
pub struct ComposeNode<'i, First, Second, I> {
    first: First,
    second: Second,
    _phantom: PhantomData<&'i I>,
}

impl<'i, First, Second, I> Node<'i, I> for ComposeNode<'i, First, Second, I>
where
    First: Node<'i, I>,
    Second: Node<'i, First::Output>,
{
    type Output = Second::Output;

    fn eval(&'i self, input: I) -> Self::Output {
        let intermediate = self.first.eval(input);
        self.second.eval(intermediate)
    }
}
```

The bounds say:
- `First` must be a node that takes `I`
- `Second` must be a node that takes `First::Output` (whatever the first node returns)
- The composition's output is `Second::Output`

This is function composition, but type-safe at compile time. If you try to compose two incompatible nodes, it won't compile.

## Zero-Cost Abstractions

Here's the magic: all this generic code compiles down to concrete types. When you write:

```rust
let blur = BlurNode::new(5.0);
let opacity = OpacityNode::new(0.5);
let composed = ComposeNode { first: blur, second: opacity };
```

The compiler generates code as if you'd written:

```rust
struct BlurThenOpacity {
    blur: BlurNode,
    opacity: OpacityNode,
}

impl BlurThenOpacity {
    fn eval(&self, input: Image) -> Image {
        let intermediate = self.blur.eval(input);
        self.opacity.eval(intermediate)
    }
}
```

No virtual function calls, no dynamic dispatch, no runtime type checking. The generic code is a template. The compiler fills it in with concrete types and optimizes aggressively.

This is **monomorphization**: generic functions are compiled separately for each type combination used. The cost is longer compile times (Rust is famously slow to compile). The benefit is runtime performance identical to hand-written code.

## Blanket Implementations

You can implement a trait for all types that meet certain criteria:

```rust
impl<T: Display> ToString for T {
    fn to_string(&self) -> String {
        format!("{}", self)
    }
}
```

This says: any type that implements `Display` automatically gets a `to_string()` method. You don't implement `ToString` manually, you implement `Display` and get `ToString` for free.

Graphite uses blanket implementations for the `DynAny` trait. Look at `libraries/dyn-any/src/lib.rs`:

```rust
impl<T: 'static> DynAny for T {
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}
```

Every type that's `'static` (doesn't contain non-static references) automatically implements `DynAny`. This allows type erasure for the node graph.

## Building MapNode

Let's implement a generic map operation:

```rust
use std::marker::PhantomData;
use crate::ops::Node;

pub struct MapNode<F> {
    transform: F,
}

impl<F> MapNode<F> {
    pub fn new(transform: F) -> Self {
        MapNode { transform }
    }
}

impl<'i, F, I, O> Node<'i, Vec<I>> for MapNode<F>
where
    F: Fn(I) -> O + 'i,
    I: 'i,
{
    type Output = Vec<O>;

    fn eval(&'i self, input: Vec<I>) -> Self::Output {
        input.into_iter().map(&self.transform).collect()
    }
}
```

Now you can apply any function to every element in a vector:

```rust
let double = MapNode::new(|x: i32| x * 2);
assert_eq!(double.eval(vec![1, 2, 3]), vec![2, 4, 6]);

let to_string = MapNode::new(|x: i32| x.to_string());
assert_eq!(to_string.eval(vec![1, 2, 3]), vec!["1", "2", "3"]);
```

Same node type, different functions, different types. All type-checked at compile time.

## How Graphite Uses This

Look at `node-graph/nodes/raster/src/lib.rs`:

```rust
pub struct MapImageNode<N> {
    node: N,
}

impl<'i, N: Node<'i, Color, Output = Color>> Node<'i, ImageFrame<Color>> for MapImageNode<N> {
    type Output = ImageFrame<Color>;

    fn eval(&'i self, input: ImageFrame<Color>) -> Self::Output {
        let mut output = ImageFrame::new(input.width, input.height);
        for (i, pixel) in input.data.iter().enumerate() {
            output.data[i] = self.node.eval(*pixel);
        }
        output
    }
}
```

This takes any node that transforms a single `Color` and applies it to every pixel in an `ImageFrame`. The `OpacityNode` we wrote in Part 1 works on one color. Wrapping it in `MapImageNode` makes it work on entire images.

```rust
let opacity_node = OpacityNode::new(0.5);
let image_opacity = MapImageNode::new(opacity_node);
let result = image_opacity.eval(input_image);
```

One implementation, works with any pixel transformation. No code duplication.

## Trait Objects: When You Need Dynamic Dispatch

Sometimes you need a collection of heterogeneous types. Generics won't work because they require knowing all types at compile time.

```rust
let nodes: Vec<???> = vec![
    BlurNode::new(5.0),
    OpacityNode::new(0.5),
];
```

These are different types. You can't store them in a `Vec` without a common type. Enter trait objects:

```rust
let nodes: Vec<Box<dyn Node<'static, Image, Output = Image>>> = vec![
    Box::new(BlurNode::new(5.0)),
    Box::new(OpacityNode::new(0.5)),
];
```

The `dyn` keyword means "dynamic dispatch." The `Box` is heap-allocated (trait objects are unsized, so they must be behind a pointer).

When you call a method on a trait object, it uses a vtable (virtual table) like C++ or Python. There's a small runtime cost (one pointer indirection), but you get heterogeneous collections.

Graphite uses this for the borrow stack:

```rust
pub struct BorrowStack<'a> {
    stack: Vec<Box<dyn DynAny + 'a>>,
}
```

Each element could be any type. The trait object allows storing them together.

The trade-off:
- Generics: fast (monomorphized), but must know all types at compile time
- Trait objects: slower (dynamic dispatch), but work with unknown types at compile time

Graphite uses both. Node graph construction uses trait objects (flexible). Node execution uses generics (fast).

## Multiple Trait Bounds

You can require a type to implement multiple traits:

```rust
pub fn process<T>(value: T)
where
    T: Clone + Debug + Send,
{
    let copy = value.clone();
    println!("{:?}", copy);
    send_to_thread(copy);
}
```

Or with the shorter syntax:

```rust
pub fn process<T: Clone + Debug + Send>(value: T) {
    // ...
}
```

Graphite's nodes often have complex bounds. Look at `node-graph/graph-craft/src/document.rs`:

```rust
impl DocumentNode
where
    Self: Clone + Debug + PartialEq,
{
    // ...
}
```

## Deriving Traits

Many traits can be automatically implemented:

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    x: f32,
    y: f32,
}
```

The compiler generates implementations of `Debug`, `Clone`, `Copy`, and `PartialEq` based on the struct's fields.

Graphite uses this extensively:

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

The `DynAny` derive is a proc macro (we'll cover those in Part 5) that generates the trait implementation.

## Your Task

Implement a generic `FilterNode` that filters elements based on a predicate:

```rust
pub struct FilterNode<F> {
    predicate: F,
}

impl<'i, F, I> Node<'i, Vec<I>> for FilterNode<F>
where
    F: Fn(&I) -> bool + 'i,
    I: Clone + 'i,
{
    type Output = Vec<I>;

    fn eval(&'i self, input: Vec<I>) -> Self::Output {
        // Your implementation here
    }
}
```

Then implement `ReduceNode` that reduces a collection to a single value:

```rust
pub struct ReduceNode<F, Acc> {
    reducer: F,
    initial: Acc,
}

impl<'i, F, I, Acc> Node<'i, Vec<I>> for ReduceNode<F, Acc>
where
    F: Fn(Acc, I) -> Acc + 'i,
    Acc: Clone + 'i,
    I: 'i,
{
    type Output = Acc;

    fn eval(&'i self, input: Vec<I>) -> Self::Output {
        // Your implementation here
    }
}
```

Bonus: implement `FlatMapNode` that maps and flattens:

```rust
pub struct FlatMapNode<F> {
    transform: F,
}

impl<'i, F, I, O> Node<'i, Vec<I>> for FlatMapNode<F>
where
    F: Fn(I) -> Vec<O> + 'i,
    I: 'i,
{
    type Output = Vec<O>;

    fn eval(&'i self, input: Vec<I>) -> Self::Output {
        // Your implementation here
    }
}
```

These are the building blocks of functional programming, but statically typed and zero-cost at runtime.

## The Architecture Emerges

Notice the pattern:

```mermaid
graph TD
    A[Trait Definition] --> B[Generic Implementation]
    B --> C[Compile-Time Monomorphization]
    C --> D[Optimized Native Code]

    E[Trait Bound] --> F[Compiler Verification]
    F --> G[Zero Runtime Checks]

    H[Associated Types] --> I[Type Inference]
    I --> J[Clean API]
```

Traits define behavior. Generics provide flexibility. The compiler ensures correctness and generates specialized code. At runtime, it's as fast as if you'd written everything by hand for each specific type.

This is why Graphite can have a flexible node system that works with any type while still compiling to WebAssembly and running at native speed.

## When Traits Get Complicated

Graphite's actual `Node` trait has more complexity:

```rust
pub trait Node<'i, I>: 'i {
    type Output: 'i;

    fn eval(&'i self, input: I) -> Self::Output;

    fn serialize(&self) -> NodeSerialization {
        NodeSerialization::default()
    }

    fn reset(&mut self) {
        // Default: no state to reset
    }
}
```

Default implementations (`serialize`, `reset`) let you implement just what you need. Most nodes don't have state, so they don't override `reset()`.

And some trait bounds get wild:

```rust
impl<'i, F, I, O> Node<'i, I> for AsyncNode<F>
where
    F: Fn(I) -> Pin<Box<dyn Future<Output = O> + 'i>> + 'i,
    I: 'i,
{
    type Output = O;

    fn eval(&'i self, input: I) -> Self::Output {
        // Async evaluation
    }
}
```

This involves pinning, futures, and async (we'll cover that in Part 6). The point: traits compose. You can build complex behaviors from simple building blocks.

## Why Not Just Use Python?

In Python, you'd write:

```python
def map_node(transform):
    def eval(input_list):
        return [transform(x) for x in input_list]
    return eval
```

Simpler, right? But:

1. No type checking. Pass the wrong type, get a runtime error.
2. No optimization. Python's interpreter can't inline or specialize.
3. No compile-to-WASM. You need a Python interpreter in the browser.

Rust's complexity buys you safety, performance, and portability. For a graphics engine, these aren't optional.

Next: we'll tackle error handling, or why Rust forces you to acknowledge that things can go wrong before they actually do.

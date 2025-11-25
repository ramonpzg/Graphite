
# Part 3: Structs, Enums, and Matching - Modeling Graphite's World

In the last part, we learned about Rust's ownership system. Now, let's look at how we can define our own data types. In Rust, the two primary ways to create custom data types are `structs` and `enums`. These are the building blocks you'll use to model the concepts in your programs.

## Structs: The Building Blocks of Data

A `struct` (short for "structure") is a collection of related fields. It's similar to a Python class, but with a crucial difference: in Rust, you separate the data from the behavior.

Let's look at a real-world example from the Graphite codebase: the `Color` struct. You can find it in `node-graph/libraries/no-std-types/src/color/color_types.rs`. Here's a simplified version:

```rust
// A struct with four fields
pub struct Color {
    red: f32,
    green: f32,
    blue: f32,
    alpha: f32,
}
```

This `Color` struct is a simple container for four `f32` (32-bit floating-point) values. It's like a Python class with an `__init__` method:

```python
# Python equivalent
class Color:
    def __init__(self, red, green, blue, alpha):
        self.red = red
        self.green = green
        self.blue = blue
        self.alpha = alpha
```

### Adding Behavior with `impl`

So, where does the behavior go? In Rust, you define methods on a struct in a separate `impl` (implementation) block.

```rust
// Rust
impl Color {
    // This is an "associated function," like a static method in Python.
    // It creates a new Color instance.
    pub const fn from_rgbf32_unchecked(red: f32, green: f32, blue: f32) -> Color {
        Color { red, green, blue, alpha: 1. }
    }

    // This is a "method." The first parameter is `&self`, which is a
    // reference to the instance the method is being called on.
    pub fn luminance(&self) -> f32 {
        0.2126 * self.red + 0.7152 * self.green + 0.0722 * self.blue
    }
}
```

This separation of data and behavior is a key design principle in Rust. It encourages you to think about your data structures and the operations on them as distinct concepts.

## Enums: One of a Few Things

An `enum` (short for "enumeration") is a type that can be one of several possible values. Think of it as a way to say "a value is one of these things."

For example, let's imagine a `Tool` enum for a simple drawing program:

```rust
enum Tool {
    Pen,
    Eraser,
    Fill,
}
```

This `Tool` enum can be either a `Pen`, an `Eraser`, or a `Fill`.

But `enums` in Rust are much more powerful than in many other languages. Each variant of an enum can have its own data associated with it.

```rust
enum Tool {
    Pen { color: Color, stroke_width: u32 },
    Eraser { opacity: f32 },
    Fill { color: Color },
}
```

Now, our `Tool` enum can hold different data depending on which tool is selected. A `Pen` has a `color` and a `stroke_width`, an `Eraser` has an `opacity`, and a `Fill` has a `color`. This is a powerful way to model different states or kinds of things in your program.

## Matching: The Power of Patterns

So, how do we work with enums? The most common way is with a `match` expression. A `match` expression is like a switch statement on steroids. It allows you to compare a value against a series of patterns and execute code based on which pattern matches.

```rust
let current_tool = Tool::Pen {
    color: Color::from_rgbf32_unchecked(1.0, 0.0, 0.0),
    stroke_width: 5,
};

match current_tool {
    Tool::Pen { color, stroke_width } => {
        println!("Using a pen with color {:?} and width {}", color, stroke_width);
    }
    Tool::Eraser { opacity } => {
        println!("Using an eraser with opacity {}", opacity);
    }
    Tool::Fill { color } => {
        println!("Using a fill with color {:?}", color);
    }
}
```

The `match` expression is exhaustive. This means that you must handle every possible variant of the enum. If you forget one, the Rust compiler will give you an error. This is a fantastic safety feature, as it prevents you from forgetting to handle a new case when you add a variant to an enum.

## Your Turn: A Splash of Color

Now it's your turn to play with the `Color` struct. Find the `main` function in `editor/src/lib.rs` that we created in Part 1. Let's create a few colors and print out their properties.

```rust
// In editor/src/lib.rs

// ... at the top, you might need to add this `use` statement
use graphene_core::Color;


#[wasm_bindgen]
pub fn main() {
    let red = Color::from_rgbf32_unchecked(1.0, 0.0, 0.0);
    let green = Color::from_rgbf32_unchecked(0.0, 1.0, 0.0);
    let blue = Color::from_rgbf32_unchecked(0.0, 0.0, 1.0);

    println!("Red's luminance is: {}", red.luminance());
    println!("Green's luminance is: {}", green.luminance());
    println!("Blue's luminance is: {}", blue.luminance());
}
```

Run `npm start` and check your browser's console. You should see the luminance values for the three colors printed out.

In the next part, we'll dive into the heart of Graphite: the node graph. We'll see how these fundamental building blocks—structs, enums, ownership, and borrowing—come together to create a powerful and flexible system for procedural graphics.


# Part 2: Ownership, Borrowing, and Lifetimes - Rust's Superpowers

If you've heard anything about Rust, you've probably heard about the "borrow checker." It's the part of the compiler that enforces Rust's ownership rules. It's also the source of most of the frustration for newcomers. But once you understand it, you'll see it as a powerful ally that helps you write safe and efficient code.

## The Rules of Ownership

At its core, ownership is a simple set of rules:

1.  Each value in Rust has a variable that’s called its *owner*.
2.  There can only be one owner at a time.
3.  When the owner goes out of scope, the value will be dropped.

Let's break this down with an example. In Python, you can do this:

```python
# Python
a = [1, 2, 3]
b = a
b.append(4)
print(a) # Output: [1, 2, 3, 4]
```

In Python, `a` and `b` both point to the same list in memory. When you modify the list through `b`, the change is also visible through `a`.

Now, let's try the equivalent in Rust:

```rust
// Rust
let a = vec![1, 2, 3];
let b = a;
println!("{:?}", a); // This will cause a compile-time error!
```

This code won't compile. Rust will give you an error message: `borrow of moved value: a`. This is because of rule #2: there can only be one owner at a time. When we assign `a` to `b`, we're not just copying a pointer; we're *moving* the ownership of the vector from `a` to `b`. After the move, `a` is no longer a valid variable.

This might seem restrictive, but it prevents a whole class of bugs called "data races," where two parts of your program try to modify the same data at the same time.

## Borrowing: The Art of Sharing

So, if we can only have one owner, how do we share data between different parts of our program? The answer is "borrowing."

Instead of transferring ownership, we can create a "reference" to a value. A reference is like a pointer that's guaranteed to point to a valid value.

```rust
// Rust
let a = vec![1, 2, 3];
let b = &a; // b is a reference to a
println!("{:?}", a); // This is fine!
println!("{:?}", b); // This is also fine!
```

There are two kinds of references:

*   **Immutable references (`&T`)**: You can have as many of these as you want, but you can't use them to modify the data.
*   **Mutable references (`&mut T`)**: You can only have one of these at a time, and you can use it to modify the data.

This is Rust's golden rule of borrowing: **you can have either one mutable reference or any number of immutable references, but not both.**

## A Field of Stars: Generative Art with Ownership

Let's put these concepts into practice by creating a simple piece of generative art. We'll create a `Star` struct and a `Starfield` that owns a collection of stars.

First, create a new file named `editor/src/art.rs` and add the following code:

```rust
// In editor/src/art.rs
use rand::Rng;

#[derive(Debug, Clone, Copy)]
pub struct Star {
    pub x: f32,
    pub y: f32,
    pub brightness: f32,
}

pub struct Starfield {
    pub stars: Vec<Star>,
}

impl Starfield {
    pub fn new(num_stars: usize) -> Self {
        let mut rng = rand::thread_rng();
        let stars = (0..num_stars)
            .map(|_| Star {
                x: rng.gen(),
                y: rng.gen(),
                brightness: rng.gen(),
            })
            .collect();

        Self { stars }
    }

    pub fn render(&self) {
        for star in &self.stars {
            println!("Star at ({}, {}) with brightness {}", star.x, star.y, star.brightness);
        }
    }
}
```

Next, open `editor/Cargo.toml` and add the `rand` crate as a dependency:

```toml
# In editor/Cargo.toml, under [dependencies]
rand = { workspace = true }
```

Now, open `editor/src/lib.rs` and declare the new `art` module:

```rust
// In editor/src/lib.rs
pub mod art;
```

Finally, we can use our new `Starfield` in the `Editor::new()` function in `editor/src/application.rs`:

```rust
// In editor/src/application.rs
pub fn new() -> Self {
    // Create a new starfield and render it to the console
    let starfield = crate::art::Starfield::new(100);
    starfield.render();

    println!("Hello from the depths of Graphite!");
    Self { dispatcher: Dispatcher::new() }
}
```

Now, when you run `npm start`, you should see the coordinates and brightness of 100 randomly generated stars printed to your browser's console.

Notice that the `render` method takes `&self` as its first parameter. This is a shorthand for `self: &Self`, which means that the method borrows the `Starfield` instance immutably. Because it's an immutable borrow, we can call `render` as many times as we want without any issues.

## Lifetimes: The Final Frontier

Lifetimes are the most advanced of Rust's core concepts. They are a way for the compiler to ensure that references are always valid. In most cases, you don't need to write them explicitly; the compiler can infer them for you. We'll touch on them more in later parts when we encounter situations where they are needed. For now, it's enough to know that they exist and that they are the final piece of the puzzle that allows Rust to be both safe and fast without a garbage collector.

## Rust vs. Python: The Garbage Collector

In Python, you never have to think about who owns what. You can create objects, pass them around, and when they are no longer referenced, the garbage collector (GC) will automatically free the memory.

This is convenient, but it comes at a cost. The GC has to run periodically to find and free unused memory, which can cause your program to pause at unpredictable times. This is often not a problem for web applications or scripts, but for a high-performance graphics engine like Graphite, those pauses can be a deal-breaker.

Rust, on the other hand, knows at compile time exactly when a value will go out of scope and can insert the code to free the memory at that exact moment. This is what makes Rust so "predictably fast."

In the next part, we'll dive into `structs` and `enums`, the building blocks of Rust's type system, and see how they are used to model the world in Graphite.

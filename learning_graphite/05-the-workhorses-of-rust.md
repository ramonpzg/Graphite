
# Part 5: Vectors, Iterators, and Closures - The Workhorses of Rust

So far, we've focused on the grand, conceptual pillars of Rust and Graphite. Now, it's time to zoom in on the tools you'll be using in your day-to-day coding: collections, iterators, and closures. If `structs` and `enums` are the nouns of the language, then iterators and closures are the verbs—they're how you get things done.

## `Vec<T>`: A Growable List of Things

The most common collection you'll use in Rust is the `Vec<T>`, short for "vector." A `Vec<T>` is a growable, heap-allocated list of items of the same type `T`. It's the direct equivalent of a Python `list`.

In Part 2, we already used a `Vec<Star>` to store the stars in our `Starfield`.

```rust
// From Part 2
struct Starfield {
    stars: Vec<Star>,
}

impl Starfield {
    fn new(num_stars: usize) -> Self {
        let mut stars = Vec::new(); // Create an empty Vec
        for _ in 0..num_stars {
            stars.push(Star { ... }); // Add items to the Vec
        }
        Self { stars }
    }
}
```

This code is perfectly fine, but it's not the most "Rusty" way to do it. The `for` loop is a bit verbose. We can make it more concise and, in many cases, more efficient by using iterators.

## Iterators: The Soul of the Loop

In Rust, an iterator is a struct that implements the `Iterator` trait. The core of this trait is a single method: `next()`. The `next()` method returns an `Option<Self::Item>`, which is `Some(item)` as long as there are items to iterate over, and `None` when the iteration is finished.

This might sound a bit abstract, but it's a beautifully simple and powerful concept. The key is that iterators are *lazy*. They don't do any work until you call `next()`. This allows you to chain together complex operations in a very efficient way.

Almost every collection in Rust provides a way to get an iterator. For example, `Vec<T>` has three main methods for this:

*   `.iter()`: Returns an iterator that yields immutable references (`&T`) to the items in the vector.
*   `.iter_mut()`: Returns an iterator that yields mutable references (`&mut T`).
*   `.into_iter()`: Returns an iterator that takes ownership of the vector and yields the items themselves (`T`).

## Closures: Functions on the Fly

Closures are anonymous functions that you can create on the fly. They are often used in combination with iterators to perform operations on each item in a collection.

A closure's syntax is a pair of vertical pipes (`|...|`) for the arguments, followed by an expression for the body.

```rust
let add_one = |x: i32| x + 1;
let five = add_one(4); // five is 5
```

Closures can also "capture" variables from their environment. This is what makes them so powerful.

## Putting It All Together: A Rusty Starfield

Let's refactor our `Starfield::new` method to use iterators and closures.

```rust
// The more idiomatic, Rusty way
impl Starfield {
    fn new(num_stars: usize) -> Self {
        let stars = (0..num_stars)
            .map(|_| Star {
                x: rand::random(),
                y: rand::random(),
                brightness: rand::random(),
            })
            .collect();

        Self { stars }
    }
    // ... render method is the same
}
```

Let's break this down:

1.  `(0..num_stars)`: This creates a `Range`, which is a simple iterator that counts from `0` up to (but not including) `num_stars`.
2.  `.map(|_| ... )`: This is an iterator adaptor. It takes a closure and applies it to each item from the iterator. The `|`_|` means that we're not interested in the actual number from the range; we just want to do something `num_stars` times.
3.  `.collect()`: This is the final step. It consumes the iterator and collects all the items it produces into a new collection. In this case, because we're assigning the result to a variable of type `Vec<Star>`, the compiler is smart enough to know that it should collect the items into a `Vec<Star>`.

This version is more concise and declarative. It reads less like a set of instructions and more like a description of what you want to achieve. This is a very common pattern in Rust.

### Python Parallels

This iterator-based approach is very similar to Python's list comprehensions and generator expressions. The Rust code above is roughly equivalent to this Python code:

```python
# Python equivalent
stars = [
    Star(x=random.random(), y=random.random(), brightness=random.random())
    for _ in range(num_stars)
]
```

The main difference is that Rust's iterators are more explicit and give you more fine-grained control over ownership and borrowing.

In the next part, we'll finally dive into the rendering pipeline. We'll trace the journey of a shape from the node graph all the way to the pixels on your screen, and we'll make our first visible change to Graphite's output.

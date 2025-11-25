
# Part 7: Error Handling & Testing - Writing Robust Code

So far, we've been writing code that we assume will always work. But in the real world, things go wrong. Files are not where you expect them to be, network connections drop, and users enter invalid input. A robust program needs to be able to handle these situations gracefully.

In this part, we'll look at how Rust handles errors and how to write tests to ensure your code is correct.

## The `Option` Enum: The Possibility of Nothing

In many languages, the absence of a value is represented by a special `null` value. The problem with `null` is that it's easy to forget to check for it, which can lead to runtime errors.

Rust takes a different approach. It has an `enum` called `Option<T>` that represents the possibility of a value being absent.

```rust
enum Option<T> {
    Some(T),
    None,
}
```

An `Option<T>` can either be `Some(value)` or `None`. The key is that the compiler forces you to handle both cases. You can't just assume that a value will be there. You have to explicitly unwrap the `Option` to get to the value inside.

The most common way to do this is with a `match` expression:

```rust
let maybe_number: Option<i32> = Some(5);
// let maybe_number: Option<i32> = None;

match maybe_number {
    Some(number) => println!("We have a number: {}", number),
    None => println!("We have no number."),
}
```

This makes your code more robust because it forces you to think about the "nothing" case.

## The `Result` Enum: When Things Go Wrong

The `Option` enum is great for when a value can be either present or absent. But what about when an operation can fail? For this, Rust provides the `Result<T, E>` enum.

```rust
enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

A `Result<T, E>` can either be `Ok(value)` if the operation was successful, or `Err(error)` if it failed. `T` is the type of the success value, and `E` is the type of the error value.

Let's look at a real-world example from Graphite's `Color` struct. The `from_rgbaf32` function returns an `Option<Color>`, but it could have just as easily returned a `Result<Color, &str>`. Let's write a new function that does just that.

```rust
// In `node-graph/libraries/no-std-types/src/color/color_types.rs`, inside the `impl Color` block

pub fn from_rgbaf32_result(red: f32, green: f32, blue: f32, alpha: f32) -> Result<Color, &'static str> {
    if alpha > 1. || [red, green, blue, alpha].iter().any(|c| c.is_sign_negative() || !c.is_finite()) {
        return Err("Invalid color component");
    }
    let color = Color { red, green, blue, alpha };
    Ok(color)
}
```

This function now returns a more descriptive error message if something goes wrong.

## Testing: The Art of Not Breaking Things

Writing code is one thing. Being confident that it works is another. This is where testing comes in.

Rust has a built-in testing framework that's simple but powerful. To write a test, you create a function and annotate it with the `#[test]` attribute. Inside the test function, you can use assertions like `assert!`, `assert_eq!`, and `assert_ne!` to check that your code is behaving as expected.

Let's write a test for our new `from_rgbaf32_result` function. At the bottom of the `node-graph/libraries/no-std-types/src/color/color_types.rs` file, you'll find a `#[cfg(test)]` block. This is where tests are typically placed. Add a new test function to this block:

```rust
#[test]
fn test_from_rgbaf32_result() {
    // Test a valid color
    let valid_color = Color::from_rgbaf32_result(0.1, 0.2, 0.3, 0.4);
    assert!(valid_color.is_ok());

    // Test an invalid color (negative alpha)
    let invalid_color = Color::from_rgbaf32_result(0.1, 0.2, 0.3, -0.4);
    assert!(invalid_color.is_err());
}
```

To run the tests for the entire project, you can run `cargo test` from the root of the repository. This will run all the tests in all the crates.

## Python Parallels: Exceptions vs. `Result`

Python uses exceptions for error handling. When something goes wrong, you `raise` an exception, and you can use a `try...except` block to catch it.

The main difference between exceptions and `Result` is that `Result` forces you to deal with the error at compile time. If a function returns a `Result`, you *must* handle both the `Ok` and `Err` cases. With exceptions, it's easy to forget to wrap a function call in a `try...except` block, which can lead to your program crashing.

In the next part, we'll look at one of Rust's most exciting features: concurrency. We'll learn how Rust's safety guarantees make it possible to write parallel code without fear.

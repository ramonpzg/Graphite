
# Part 8: Concurrency - Fearless Parallelism

One of Rust's most touted features is "fearless concurrency." The same ownership and borrowing rules that prevent memory safety bugs at compile time also prevent a whole class of concurrency bugs called "data races." A data race occurs when two or more threads access the same memory location concurrently, and at least one of the accesses is a write. These are notoriously difficult bugs to track down in other languages.

In Rust, the compiler's strict enforcement of ownership and borrowing rules makes it impossible to accidentally share mutable state between threads in a way that would cause a data race. If you try, your code simply won't compile. This allows you to write concurrent code with a much higher degree of confidence.

## The Building Blocks of Concurrency

Rust's standard library provides a few key primitives for concurrent programming:

*   **`std::thread::spawn`**: This function creates a new thread and runs a closure in it.

    ```rust
    use std::thread;
    use std::time::Duration;

    thread::spawn(|| {
        for i in 1..10 {
            println!("hi number {} from the spawned thread!", i);
            thread::sleep(Duration::from_millis(1));
        }
    });

    for i in 1..5 {
        println!("hi number {} from the main thread!", i);
        thread::sleep(Duration::from_millis(1));
    }
    ```

*   **Channels**: Channels are a way to send messages between threads. A channel has two halves: a transmitter and a receiver. You can move the transmitter to a new thread and use it to send messages back to the thread that has the receiver.

*   **Mutexes and other synchronization primitives**: A `Mutex<T>` (short for "mutual exclusion") is a smart pointer that allows you to safely share data between threads. It ensures that only one thread can access the data at a time. The Rust compiler will check at compile time that you've correctly locked the mutex before accessing the data.

## A Challenge: Parallelizing the Renderer

Now for a challenge. Let's think about how we might parallelize a part of the Graphite rendering pipeline. Actually implementing this would be a major undertaking, but the process of thinking through the problem is a great way to learn.

A good candidate for parallelization is the rendering of vector data in `Table<Vector>`. Each row in the table represents a separate vector element that needs to be rendered. In theory, we could render multiple elements at the same time on different threads.

Let's look at the `render_svg` function for `Table<Vector>` in `node-graph/libraries/rendering/src/renderer.rs`.

```rust
// in node-graph/libraries/rendering/src/renderer.rs

impl Render for Table<Vector> {
    fn render_svg(&self, render: &mut SvgRender, render_params: &RenderParams) {
        for row in self.iter() {
            // ... a lot of rendering logic for each row ...
        }
    }
    // ...
}
```

The `for` loop here is the key. It iterates over each row and renders it sequentially. To parallelize this, we could use a library like `rayon`, which provides easy-to-use parallel iterators. With `rayon`, you can often just change a `.iter()` to a `.par_iter()` to get parallel execution.

However, it's not quite that simple here. The `render_svg` function needs to mutate the `SvgRender` struct to build up the final SVG string. If multiple threads tried to write to `render.svg` and `render.svg_defs` at the same time, that would be a data race.

To solve this, we could have each thread render its portion of the SVG to its own, separate string, and then at the end, we would join all the strings together.

Here's a sketch of what that might look like (this is pseudo-code and won't compile):

```rust
// This is just a conceptual sketch!

use rayon::prelude::*;

// ...

fn render_svg(&self, render: &mut SvgRender, render_params: &RenderParams) {
    let results: Vec<(String, String)> = self.iter().par_bridge().map(|row| {
        let mut thread_local_render = SvgRender::new();
        // ... rendering logic for the row, writing to thread_local_render ...
        (thread_local_render.svg.to_svg_string(), thread_local_render.svg_defs)
    }).collect();

    for (svg_part, defs_part) in results {
        render.svg.push(svg_part.into());
        render.svg_defs.push_str(&defs_part);
    }
}
```

This is a high-level overview, and there are many details to get right. But it shows the thought process: identify a piece of work that can be done in parallel, figure out how to manage the shared state, and then use Rust's concurrency tools to implement it.

In the next part, we'll get practical again. We'll pick a "good first issue" from the Graphite issue tracker and work through the process of contributing a real feature to the project. This will be a great way to apply everything we've learned so far.

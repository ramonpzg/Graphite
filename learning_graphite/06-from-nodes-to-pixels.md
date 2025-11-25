
# Part 6: The Rendering Pipeline - From Nodes to Pixels

We've spent a lot of time in the abstract world of node graphs and data structures. Now, it's time to get our hands dirty and make something appear on the screen. In this part, we'll trace the journey from the `NodeNetwork` we built in Part 4 to the final rendered image. This will demystify the rendering process and give us a foothold for making visual changes to Graphite.

## The `rendering` Crate

The core of Graphite's rendering logic lives in the `rendering` crate, located at `node-graph/libraries/rendering`. This is where the abstract representation of the node graph is turned into a concrete output format, like SVG or a bitmap for the screen.

The central piece of this crate is the `Render` trait. This trait defines a set of methods that any object that can be rendered must implement. The most important of these for our purposes is `render_svg`.

```rust
// A simplified version of the Render trait
pub trait Render {
    fn render_svg(&self, render: &mut SvgRender, render_params: &RenderParams);
    // ... other methods
}
```

This method takes an `SvgRender` context (which is essentially a string builder for creating the SVG) and some `RenderParams` (which control things like the level of detail).

Different types in Graphite implement this trait. The most important one is the `Graphic` enum, which we've seen before. The `Graphic` enum's implementation of `render_svg` simply matches on its variant and calls the `render_svg` method for the corresponding table (`Table<Vector>`, `Table<Raster>`, etc.).

## From a `NodeNetwork` to an SVG

So, how do we get from a `NodeNetwork` to a `Graphic` that can be rendered? This is the job of the executor. The `interpreted-executor` crate is responsible for taking a `NodeNetwork`, compiling it into an executable plan, and then running it to produce a final output.

The details of the executor are a bit beyond the scope of this tutorial. For now, it's enough to know that the end result of the execution of a node graph is a `TaggedValue`, and if that `TaggedValue` is a `Graphic`, it can be rendered.

## Your Turn: Adding a Border

Now for the fun part. We're going to make a small, visible change to the rendering output. We're going to add a thin, black border to every vector shape that's rendered.

Open up the file `node-graph/libraries/rendering/src/renderer.rs`. Find the implementation of `render_svg` for `Table<Vector>`. It's a large function, but the part we're interested in is where it creates the `path` tag.

Inside the closure that's passed to `render.leaf_tag("path", ...)`, we can add attributes to the SVG path element. We're going to add a `stroke` and `stroke-width` attribute.

Here's the change you need to make. Find this block of code:

```rust
render.leaf_tag("path", |attributes| {
    attributes.push("d", path.clone());
    let matrix = format_transform_matrix(element_transform);
    if !matrix.is_empty() {
        attributes.push("transform", matrix);
    }
    // ...
```

And add these two lines right after the `if !matrix.is_empty()` block:

```rust
// Add a black border to every vector shape
attributes.push("stroke", "black");
attributes.push("stroke-width", "1");
```

Now, run `npm start` and open the Graphite editor. Create a vector shape, like a rectangle or an ellipse. You should see that it now has a thin, black border!

This is a small change, but it's a significant one. You've now successfully modified the rendering pipeline to change the final output. You've traced the path from the high-level data structures all the way down to the final pixels.

In the next part, we'll turn our attention to two crucial aspects of writing robust software: error handling and testing. We'll learn how Rust's `Result` and `Option` types help you write code that's less likely to crash, and we'll write our first unit tests for the code we've written so far.

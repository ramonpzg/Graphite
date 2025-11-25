
# Part 9: Your First Contribution - A Practical Design Feature

This is the moment we've been building towards. You've learned the fundamentals of Rust, you've explored the architecture of Graphite, and you've even made a change to the rendering pipeline. Now, it's time to make your first real contribution to the project.

We're going to add a new shape to the vector tools: a pentagon. This is a great first contribution because it touches on several different parts of the codebase, but it's not so complex that we'll get lost in the weeds.

## Step 1: Create the Node

First, we need to create the node that will generate our pentagon. The shape generator nodes live in `node-graph/nodes/vector/src/generator_nodes.rs`. Open up that file.

You'll see a number of functions that are annotated with `#[node_macro::node]`. Each of these functions is a node in the Graphite node graph. We're going to create a new one for our pentagon.

A pentagon is just a regular polygon with 5 sides. So, we can use the existing `RegularPolygonNode` as a template. Copy the `regular_polygon` function and paste it at the bottom of the file (but before the `#[cfg(test)]` block).

Now, let's modify it to create a pentagon.

1.  Rename the function to `pentagon`.
2.  Change the `sides` parameter to be hardcoded to `5`.
3.  Remove the `sides` parameter from the function signature.

Here's what your new function should look like:

```rust
/// Generates a pentagon shape.
#[node_macro::node(category("Vector: Shape"))]
fn pentagon(
    _: impl Ctx,
    _primary: (),
    #[unit(" px")]
    #[default(50)]
    radius: f64,
) -> Table<Vector> {
    let points = 5;
    let radius: f64 = radius * 2.;
    Table::new_from_element(Vector::from_subpath(subpath::Subpath::new_regular_polygon(DVec2::splat(-radius), points, radius)))
}
```

And that's it! We've created a new node that generates a pentagon. The `#[node_macro::node]` macro takes care of all the boilerplate for creating a new node type and making it available to the rest of the system.

## Step 2: The Path to a UI Tool

Now that we have our node, the next step would be to add a tool to the UI so that users can actually draw a pentagon. This is a more involved process that requires knowledge of the frontend codebase, which is written in TypeScript. We won't be implementing it in this tutorial, but it's important to understand what would be involved.

Here's a high-level overview of the files you would need to change:

*   **`editor/src/messages/tool/tool_messages.rs`**: You would need to add a `Pentagon` variant to the `ShapeType` enum. This would register the new shape with the tool system.
*   **`frontend/src/components/widgets/buttons/ToolButton.vue`**: You would need to add a new icon for the pentagon tool to the toolbar.
*   **`frontend/src/state/tool-state.ts`**: You would need to add the logic for the pentagon tool to the frontend state machine. This would involve handling user input (clicking and dragging) to draw the pentagon.
*   **`frontend/src/io/editor-io.ts`**: You would need to add a message to the communication protocol between the frontend and the backend to create a new pentagon node.

As you can see, it's a significant amount of work that spans both the Rust backend and the TypeScript frontend. For now, we can be proud that we've successfully extended the backend with a new, functional node.

## Step 3: Run the Tests

Whenever you make a change to a codebase, it's important to run the tests to make sure you haven't broken anything. From the root of the Graphite repository, run:

```bash
cargo test
```

This will run all the tests for all the crates in the workspace. If they all pass, you can be reasonably confident that your change hasn't introduced any regressions.

And that's it! You've successfully added a new feature to Graphite. You've gone through the process of identifying the relevant code, making a change, and verifying that it works.

In the final part of our series, we'll create a simple animation to bring our new pentagon to life. We'll also look at the road ahead and discuss how you can continue to contribute to Graphite and other open-source projects.

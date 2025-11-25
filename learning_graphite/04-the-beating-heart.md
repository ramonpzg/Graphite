
# Part 4: The Node Graph - Graphite's Beating Heart

We've covered the basics of Rust's syntax and its core concepts. Now, we're ready to tackle the heart of Graphite: the node graph. This is the engine that powers Graphite's procedural, non-destructive workflow. Understanding it is the key to understanding Graphite itself.

## What is a Node Graph?

At a high level, a node graph is a collection of operations (nodes) connected by data flows (edges). Each node takes some data as input, performs an operation on it, and produces some data as output. The output of one node can be connected to the input of another, creating a chain of operations.

This is a powerful paradigm for graphics because it allows you to build up complex effects from simple building blocks. And because you're just defining a series of operations, not modifying the original data, it's completely non-destructive. You can always go back and change a parameter in an early node, and the changes will propagate through the entire graph.

## The `graph-craft` Crate

The core of Graphite's node graph system lives in the `graph-craft` crate, which you can find in the `node-graph/graph-craft` directory. Let's look at the key `structs` and `enums` that define the graph.

*   **`DocumentNode`**: This is the fundamental building block of the graph. It represents a single node, like a shape, a filter, or a transformation. A `DocumentNode` has a list of inputs and an `implementation`.

*   **`DocumentNodeImplementation`**: This enum defines what a node *is*. It can be a `ProtoNode`, which is a reference to a pre-defined Rust function, or it can be a `Network`, which is another, nested node graph. This is how you can build complex nodes out of simpler ones.

*   **`NodeInput`**: This enum defines where a node gets its input from. It can be from another node in the graph (`NodeInput::Node`), a hardcoded value (`NodeInput::Value`), or an input to the entire graph (`NodeInput::Import`).

*   **`TaggedValue`**: This is a crucial enum that wraps any value that can be passed between nodes. It's how the node graph can handle different types of data (colors, vectors, images, etc.) in a generic way. Each variant of the enum corresponds to a specific type of data.

*   **`NodeNetwork`**: This is the container for a graph. It holds a list of all the `DocumentNode`s in the graph and a list of `exports`, which define the outputs of the graph.

## Building a Simple Graph Programmatically

The best way to understand how these pieces fit together is to build a simple graph ourselves. We're going to create a graph that:

1.  Creates a red square.
2.  Transforms (moves) the square.
3.  Outputs the transformed square.

Here's how we can do it. In our `main` function in `editor/src/lib.rs`, add the following code:

```rust
// In editor/src/lib.rs

use glam::DVec2;
use graph_craft::document::{value::TaggedValue, DocumentNode, DocumentNodeImplementation, NodeId, NodeInput, NodeNetwork};
use graphene_core::Color;

#[wasm_bindgen]
pub fn main() {
    // A unique ID for each node
    let create_square_node_id = NodeId(0);
    let transform_node_id = NodeId(1);

    // 1. Create a red square
    let create_square_node = DocumentNode {
        implementation: DocumentNodeImplementation::ProtoNode("graphene_core::vector::nodes::RectangleNode".into()),
        inputs: vec![
            NodeInput::value(TaggedValue::DVec2(DVec2::new(100.0, 100.0)), false),
            NodeInput::value(TaggedValue::ColorNotInTable(Color::from_rgbf32_unchecked(1.0, 0.0, 0.0)), false),
        ],
        ..Default::default()
    };

    // 2. Transform the square
    let transform_node = DocumentNode {
        implementation: DocumentNodeImplementation::ProtoNode("graphene_core::transform::nodes::TransformNode".into()),
        inputs: vec![
            // The first input is the output of the create_square_node
            NodeInput::node(create_square_node_id, 0),
            // The other inputs define the transformation
            NodeInput::value(TaggedValue::DVec2(DVec2::new(50.0, 50.0)), false), // Translation
            NodeInput::value(TaggedValue::F64(0.0), false),                    // Rotation
            NodeInput::value(TaggedValue::DVec2(DVec2::new(1.0, 1.0)), false),  // Scale
        ],
        ..Default::default()
    };

    // 3. Create the network
    let network = NodeNetwork {
        exports: vec![NodeInput::node(transform_node_id, 0)],
        nodes: [
            (create_square_node_id, create_square_node),
            (transform_node_id, transform_node),
        ]
        .into_iter()
        .collect(),
        ..Default::default()
    };

    // Now, you would normally pass this network to the renderer to be displayed.
    // For now, we'll just print it to the console.
    println!("{:#?}", network);
}
```

This might look a bit intimidating, but if you break it down, it's just creating a few `structs` and linking them together. This is the core of what the Graphite editor is doing when you're interacting with the UI.

In the next part, we'll look at some of the common tools Rust gives you for working with collections of data, like `Vec<T>` and iterators. We'll use them to refactor our generative art example from Part 2 and make it more idiomatic and efficient.

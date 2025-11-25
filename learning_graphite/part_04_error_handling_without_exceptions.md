# Part 4: Error Handling Without Exceptions (Or: Making the Sad Path Visible)

## Start at the End

You're implementing image loading and node graph validation. Both can fail in numerous ways: file not found, corrupt data, invalid connections, type mismatches. By the end, you'll understand why Rust makes errors explicit values instead of invisible control flow, and why this matters when you're building software that can't crash mid-render.

Here's what success looks like:

```rust
pub fn load_and_process(path: &str) -> Result<ImageFrame<Color>, ProcessingError> {
    let data = std::fs::read(path)
        .map_err(|e| ProcessingError::FileRead(path.to_string(), e))?;

    let image = decode_image(&data)
        .ok_or_else(|| ProcessingError::InvalidFormat)?;

    validate_image(&image)?;

    Ok(process_image(image))
}
```

That `?` operator is doing more work than it looks like. And the fact that this function can't fail without your code explicitly acknowledging it? That's the point.

## Result: The Type That Forces Honesty

In Python, functions either return a value or raise an exception:

```python
def load_image(path: str) -> Image:
    with open(path, 'rb') as f:  # Can raise FileNotFoundError
        data = f.read()

    image = decode(data)  # Can raise ValueError
    return image
```

What can go wrong here? You'd have to read the implementation, or just wait for production to tell you.

In Rust:

```rust
pub fn load_image(path: &str) -> Result<Image, ImageError> {
    let data = std::fs::read(path)?;
    let image = decode(data)?;
    Ok(image)
}
```

The return type says "this function either succeeds with an `Image` or fails with an `ImageError`." There are no hidden exceptions. If a function can fail, its type signature says so.

`Result<T, E>` is an enum:

```rust
pub enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

That's it. Success or failure, explicit in the type.

## The Question Mark Operator

The `?` operator is syntactic sugar for error propagation:

```rust
let data = std::fs::read(path)?;
```

expands to:

```rust
let data = match std::fs::read(path) {
    Ok(value) => value,
    Err(e) => return Err(e.into()),
};
```

If the operation succeeds, unwrap the value. If it fails, convert the error (with `.into()`) and return early.

This is cleaner than Python's:

```python
try:
    data = read_file(path)
except IOError as e:
    # Wrap the error?
    raise ProcessingError(f"Failed to read {path}") from e
```

And it's visible. You can see every operation that might fail by scanning for `?`.

## Error Types in Graphite

Look at `editor/src/messages/portfolio/document/graph_operation/mod.rs`:

```rust
#[derive(Debug, Clone, thiserror::Error)]
pub enum GraphOperationError {
    #[error("Node {0} not found")]
    NodeNotFound(NodeId),

    #[error("Invalid connection: {0}")]
    InvalidConnection(String),

    #[error("Type mismatch: expected {expected}, got {actual}")]
    TypeMismatch { expected: String, actual: String },
}
```

The `thiserror::Error` derive macro implements the `Error` trait. The `#[error(...)]` attributes define error messages.

Now when Graphite tries to connect incompatible nodes:

```rust
fn connect_nodes(graph: &mut NodeNetwork, from: NodeId, to: NodeId) -> Result<(), GraphOperationError> {
    let from_node = graph.nodes.get(&from)
        .ok_or(GraphOperationError::NodeNotFound(from))?;

    let to_node = graph.nodes.get(&to)
        .ok_or(GraphOperationError::NodeNotFound(to))?;

    if !types_compatible(&from_node.output, &to_node.input) {
        return Err(GraphOperationError::TypeMismatch {
            expected: to_node.input.to_string(),
            actual: from_node.output.to_string(),
        });
    }

    // Perform connection
    Ok(())
}
```

Every failure case is explicit. The caller knows the function can fail and must handle it.

## Option: When Absence Is Not an Error

Sometimes something is missing, but that's not an error, it's a valid state.

```rust
pub enum Option<T> {
    Some(T),
    None,
}
```

Python uses `None` for this, but you can't distinguish "function returned None because it failed" from "function returned None because that's a valid value."

```python
def find_node(graph, node_id):
    return graph.get(node_id)  # Returns None if not found

result = find_node(graph, "foo")
# Is None an error, or is "foo" just not in the graph?
```

In Rust:

```rust
pub fn find_node(&self, id: NodeId) -> Option<&DocumentNode> {
    self.nodes.get(&id)
}
```

The `Option` says "this might not exist, and that's fine." If it's an error to not find the node, convert to `Result`:

```rust
pub fn get_node(&self, id: NodeId) -> Result<&DocumentNode, GraphError> {
    self.find_node(id)
        .ok_or(GraphError::NodeNotFound(id))
}
```

The `ok_or()` method converts `Option<T>` to `Result<T, E>`, supplying the error to use if it's `None`.

## Pattern Matching on Results

You can pattern match on `Result`:

```rust
match load_image(path) {
    Ok(image) => {
        println!("Loaded image: {}x{}", image.width, image.height);
        process(image);
    }
    Err(ImageError::FileNotFound(path)) => {
        eprintln!("File not found: {}", path);
    }
    Err(ImageError::InvalidFormat) => {
        eprintln!("Invalid image format");
    }
    Err(e) => {
        eprintln!("Other error: {}", e);
    }
}
```

The compiler enforces exhaustiveness. If `ImageError` gets a new variant and you don't handle it, compilation fails.

## Combinators: Functional Error Handling

`Result` and `Option` have methods for chaining operations:

```rust
fn get_node_opacity(graph: &NodeNetwork, id: NodeId) -> Option<f32> {
    graph.find_node(id)
        .and_then(|node| node.properties.get("opacity"))
        .and_then(|value| value.as_f32())
}
```

If any step returns `None`, the whole chain returns `None`. No need for nested `if let` statements.

Common combinators:

- `map()`: transform the success value
- `and_then()` (also called `flat_map`): chain operations that return `Result` or `Option`
- `or_else()`: provide a fallback if it's an error
- `unwrap_or()`: provide a default value if it's an error
- `unwrap_or_else()`: compute a default value if it's an error

```rust
let opacity = get_node_opacity(graph, id).unwrap_or(1.0);
```

If the node doesn't exist or doesn't have an opacity property, use `1.0`.

## The `unwrap()` Footgun

`Result` and `Option` have an `unwrap()` method:

```rust
let image = load_image(path).unwrap();
```

This panics (crashes the thread) if it's an `Err` or `None`. Use it when:

1. You're prototyping and don't care about errors yet
2. You've proven the error case is impossible
3. You want the program to crash if this fails

In production code, `unwrap()` is a code smell. Graphite uses it sparingly, mostly in tests or in cases where failure is genuinely unrecoverable.

Better alternatives:

- `expect("message")`: like `unwrap()`, but with a custom panic message
- `unwrap_or(default)`: provide a default value
- `?`: propagate the error to the caller

Search Graphite's codebase for `unwrap()` and you'll find it used mostly in:

1. Tests (where panics are fine)
2. Initialization code (where failure means the program can't run anyway)
3. Cases with a comment explaining why the error is impossible

## Error Conversion with `From`

The `?` operator uses the `From` trait to convert errors:

```rust
impl From<std::io::Error> for ProcessingError {
    fn from(err: std::io::Error) -> Self {
        ProcessingError::Io(err)
    }
}

impl From<ImageError> for ProcessingError {
    fn from(err: ImageError) -> Self {
        ProcessingError::Image(err)
    }
}

fn load_and_process(path: &str) -> Result<ProcessedImage, ProcessingError> {
    let data = std::fs::read(path)?;  // io::Error -> ProcessingError
    let image = decode(data)?;         // ImageError -> ProcessingError
    Ok(process(image))
}
```

The `?` operator automatically calls `.into()`, which uses the `From` implementation.

This is why `thiserror` is popular. It generates these implementations:

```rust
#[derive(thiserror::Error, Debug)]
pub enum ProcessingError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Image error: {0}")]
    Image(#[from] ImageError),

    #[error("Custom error: {0}")]
    Custom(String),
}
```

The `#[from]` attribute generates the `From` implementation.

## Multiple Error Types

What if you call functions with different error types?

```rust
fn complex_operation() -> Result<(), ???> {
    let data = std::fs::read(path)?;      // Returns io::Error
    let parsed = parse_json(&data)?;       // Returns serde_json::Error
    let result = process_data(parsed)?;    // Returns ProcessingError
    Ok(())
}
```

Options:

1. **Create a custom error enum that wraps all possible errors** (shown above)
2. **Use `anyhow::Error`** for applications (not libraries):

```rust
use anyhow::{Context, Result};

fn complex_operation() -> Result<()> {
    let data = std::fs::read(path)
        .context("Failed to read file")?;

    let parsed = parse_json(&data)
        .context("Failed to parse JSON")?;

    let result = process_data(parsed)
        .context("Failed to process data")?;

    Ok(())
}
```

`anyhow::Error` can hold any error type and includes a backtrace. The `context()` method adds additional information.

Graphite uses both approaches. Libraries define specific error types. Application code sometimes uses `anyhow` for convenience.

## Validating Node Graphs

Let's implement graph validation:

```rust
use std::collections::HashMap;

#[derive(Debug, Clone, thiserror::Error)]
pub enum ValidationError {
    #[error("Node {0} has no inputs but is not a source node")]
    NoInputs(NodeId),

    #[error("Node {0} has no outputs but is not a sink node")]
    NoOutputs(NodeId),

    #[error("Cycle detected involving node {0}")]
    Cycle(NodeId),

    #[error("Node {from} output type {from_type} incompatible with node {to} input type {to_type}")]
    TypeMismatch {
        from: NodeId,
        from_type: String,
        to: NodeId,
        to_type: String,
    },
}

pub fn validate_graph(graph: &NodeNetwork) -> Result<(), ValidationError> {
    for (id, node) in &graph.nodes {
        validate_node(*id, node)?;
    }

    detect_cycles(graph)?;

    Ok(())
}

fn validate_node(id: NodeId, node: &DocumentNode) -> Result<(), ValidationError> {
    if node.inputs.is_empty() && !node.is_source() {
        return Err(ValidationError::NoInputs(id));
    }

    if node.outputs.is_empty() && !node.is_sink() {
        return Err(ValidationError::NoOutputs(id));
    }

    Ok(())
}

fn detect_cycles(graph: &NodeNetwork) -> Result<(), ValidationError> {
    // Depth-first search to detect cycles
    let mut visited = HashMap::new();
    let mut stack = Vec::new();

    for id in graph.nodes.keys() {
        if !visited.contains_key(id) {
            visit(*id, graph, &mut visited, &mut stack)?;
        }
    }

    Ok(())
}

fn visit(
    id: NodeId,
    graph: &NodeNetwork,
    visited: &mut HashMap<NodeId, bool>,
    stack: &mut Vec<NodeId>,
) -> Result<(), ValidationError> {
    if stack.contains(&id) {
        return Err(ValidationError::Cycle(id));
    }

    if visited.get(&id) == Some(&true) {
        return Ok(());
    }

    stack.push(id);

    if let Some(node) = graph.nodes.get(&id) {
        for input in &node.inputs {
            if let NodeInput::Node { node_id, .. } = input {
                visit(*node_id, graph, visited, stack)?;
            }
        }
    }

    stack.pop();
    visited.insert(id, true);

    Ok(())
}
```

Every validation step can fail with a specific error. The `?` operator propagates failures up. If any validation fails, the whole function returns the error.

## Recoverable vs Unrecoverable Errors

Rust distinguishes between recoverable errors (use `Result`) and unrecoverable errors (use `panic!`).

Recoverable: file not found, network timeout, invalid user input. The program can handle these and continue.

Unrecoverable: array index out of bounds (from a bug), assertion failure, undefined behavior. The program is in an invalid state and should crash.

```rust
pub fn get_pixel(&self, x: usize, y: usize) -> Option<&Color> {
    if x >= self.width || y >= self.height {
        return None;  // Out of bounds is recoverable
    }

    Some(&self.pixels[y * self.width + x])
}

pub fn get_pixel_unchecked(&self, x: usize, y: usize) -> &Color {
    assert!(x < self.width && y < self.height, "Index out of bounds");
    &self.pixels[y * self.width + x]
}
```

The first version returns `Option` and lets the caller decide what to do. The second version panics if the indices are invalid, because calling it with bad indices is a programming error, not a runtime condition.

## How Graphite Handles Errors

Graphite's error handling philosophy:

1. **Library code uses specific error types.** Each module defines its own error enum.
2. **Application code uses `anyhow::Error` for convenience.**
3. **User-facing operations always return `Result`.** File loading, node operations, rendering can all fail.
4. **Internal invariants use `assert!`.** If an invariant is violated, it's a bug, so panic.

Look at `editor/src/messages/portfolio/document/node_graph/node_graph_message_handler/mod.rs`:

Operations on the node graph return `Result`. If a user tries to connect incompatible nodes, it's an error, but the program doesn't crash. The UI displays the error and lets the user fix it.

But in `node-graph/interpreted-executor/src/lib.rs`, you'll find assertions:

```rust
assert!(node_id < self.stack.len(), "Invalid node ID");
```

If the executor gets an invalid node ID, that's a bug in the graph compiler, not a user error. Panic and fix the bug.

## Your Task

Implement a image decoder that can fail in multiple ways:

```rust
#[derive(Debug, thiserror::Error)]
pub enum DecodeError {
    #[error("Unsupported format: {0}")]
    UnsupportedFormat(String),

    #[error("Invalid dimensions: {width}x{height}")]
    InvalidDimensions { width: usize, height: usize },

    #[error("Corrupt data at offset {0}")]
    CorruptData(usize),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

pub fn decode_image(data: &[u8]) -> Result<ImageFrame<Color>, DecodeError> {
    // Check magic bytes for format
    let format = detect_format(data)?;

    match format {
        Format::Png => decode_png(data),
        Format::Jpeg => decode_jpeg(data),
        _ => Err(DecodeError::UnsupportedFormat(format!("{:?}", format))),
    }
}

fn detect_format(data: &[u8]) -> Result<Format, DecodeError> {
    if data.len() < 4 {
        return Err(DecodeError::CorruptData(0));
    }

    // PNG magic bytes: 89 50 4E 47
    if &data[0..4] == b"\x89PNG" {
        return Ok(Format::Png);
    }

    // JPEG magic bytes: FF D8 FF
    if data[0] == 0xFF && data[1] == 0xD8 && data[2] == 0xFF {
        return Ok(Format::Jpeg);
    }

    Err(DecodeError::UnsupportedFormat("Unknown".to_string()))
}
```

Implement `decode_png` and `decode_jpeg` (you can use the `image` crate that Graphite already depends on, or implement a very simplified version yourself).

Handle all the error cases:
- Invalid dimensions (e.g., zero width or height, or absurdly large)
- Corrupt data (e.g., truncated file)
- Unsupported features (e.g., 16-bit color depth if you only support 8-bit)

## The Big Picture

```mermaid
graph TD
    A[Operation] --> B{Can Fail?}
    B -->|Yes, Recoverably| C[Return Result<T, E>]
    B -->|No| D[Return T]
    B -->|Yes, Unrecoverably| E[panic! or assert!]

    C --> F{Caller Handles}
    F -->|Propagate| G[Use ? operator]
    F -->|Handle Locally| H[Use match or combinator]
    F -->|Provide Default| I[Use unwrap_or or unwrap_or_else]

    E --> J[Program Terminates]
```

Errors are values. They flow through your program explicitly. The compiler ensures you don't ignore them. This is more verbose than exceptions, but it's visible. You can see the error handling, not guess at it.

In a graphics engine where a bug could corrupt hours of work, explicit error handling isn't pedantic, it's essential. Graphite doesn't crash when you load a corrupt file or connect incompatible nodes. It reports the error and lets you fix it.

Next: we'll explore macros, or how Rust lets you write code that writes code, and why Graphite uses this to reduce boilerplate in the node system.

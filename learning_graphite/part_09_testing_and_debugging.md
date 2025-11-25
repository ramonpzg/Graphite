# Part 9: Testing and Debugging (Or: How to Find Bugs Before Your Users Do)

## Start at the End

You're implementing a node graph compiler with thousands of edge cases. It needs to handle circular dependencies, type mismatches, missing inputs, and malformed data. By the end, you'll understand how to write tests that catch bugs early, debug complex issues efficiently, and use Rust's type system to make entire categories of bugs impossible.

Here's what comprehensive testing looks like:

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn test_simple_graph() {
        let graph = build_test_graph();
        let result = execute_graph(&graph);
        assert_eq!(result, expected_output());
    }

    #[test]
    #[should_panic(expected = "circular dependency")]
    fn test_circular_dependency() {
        let graph = build_circular_graph();
        execute_graph(&graph);
    }

    #[test]
    fn test_type_mismatch() {
        let graph = build_mismatched_graph();
        let result = validate_graph(&graph);
        assert!(matches!(result, Err(GraphError::TypeMismatch { .. })));
    }
}
```

Tests aren't afterthoughts. They're how you know your code works and continues to work after changes.

## Unit Tests: The Foundation

Unit tests test individual functions or small pieces of logic.

```rust
pub fn blend_colors(a: Color, b: Color, factor: f32) -> Color {
    Color {
        r: (a.r as f32 * (1.0 - factor) + b.r as f32 * factor) as u8,
        g: (a.g as f32 * (1.0 - factor) + b.g as f32 * factor) as u8,
        b: (a.b as f32 * (1.0 - factor) + b.b as f32 * factor) as u8,
        a: (a.a as f32 * (1.0 - factor) + b.a as f32 * factor) as u8,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_blend_colors_50_50() {
        let red = Color { r: 255, g: 0, b: 0, a: 255 };
        let blue = Color { r: 0, g: 0, b: 255, a: 255 };
        let result = blend_colors(red, blue, 0.5);

        assert_eq!(result.r, 127);
        assert_eq!(result.g, 0);
        assert_eq!(result.b, 127);
        assert_eq!(result.a, 255);
    }

    #[test]
    fn test_blend_colors_all_red() {
        let red = Color { r: 255, g: 0, b: 0, a: 255 };
        let blue = Color { r: 0, g: 0, b: 255, a: 255 };
        let result = blend_colors(red, blue, 0.0);

        assert_eq!(result, red);
    }

    #[test]
    fn test_blend_colors_all_blue() {
        let red = Color { r: 255, g: 0, b: 0, a: 255 };
        let blue = Color { r: 0, g: 0, b: 255, a: 255 };
        let result = blend_colors(red, blue, 1.0);

        assert_eq!(result, blue);
    }
}
```

Run with `cargo test`. Rust compiles and runs all functions marked with `#[test]`.

The `#[cfg(test)]` attribute includes the module only in test builds, not release builds.

## Integration Tests: Testing the Whole System

Integration tests live in `tests/` directory and test the public API as a whole:

```rust
// tests/graph_execution.rs
use graphite::*;

#[test]
fn test_execute_blur_opacity_pipeline() {
    let mut graph = NodeNetwork::new();

    let input = graph.add_node(ImageInputNode::new("test.png"));
    let blur = graph.add_node(BlurNode::new(5.0));
    let opacity = graph.add_node(OpacityNode::new(0.5));
    let output = graph.add_node(OutputNode::new());

    graph.connect(input, blur, 0);
    graph.connect(blur, opacity, 0);
    graph.connect(opacity, output, 0);

    let result = execute_graph(&graph).unwrap();
    assert_eq!(result.width, 800);
    assert_eq!(result.height, 600);
}
```

Integration tests ensure components work together correctly.

## Property-Based Testing with `proptest`

Sometimes you can't enumerate all test cases. Property-based testing generates random inputs and checks invariants.

```rust
use proptest::prelude::*;

proptest! {
    #[test]
    fn test_blend_commutative_at_50_percent(
        r1 in 0u8..=255,
        g1 in 0u8..=255,
        b1 in 0u8..=255,
        r2 in 0u8..=255,
        g2 in 0u8..=255,
        b2 in 0u8..=255,
    ) {
        let c1 = Color { r: r1, g: g1, b: b1, a: 255 };
        let c2 = Color { r: r2, g: g2, b: b2, a: 255 };

        let result1 = blend_colors(c1, c2, 0.5);
        let result2 = blend_colors(c2, c1, 0.5);

        // Blending should be commutative at 50%
        assert_eq!(result1, result2);
    }
}
```

This generates 100 (by default) random color pairs and verifies the property holds for all of them.

Properties to test:

- **Invariants**: constraints that should always hold
- **Commutativity**: `f(a, b) == f(b, a)`
- **Associativity**: `f(f(a, b), c) == f(a, f(b, c))`
- **Idempotence**: `f(f(x)) == f(x)`
- **Round-trip**: `decode(encode(x)) == x`

## Snapshot Testing

For complex outputs (images, node graphs), snapshot testing compares output to a saved reference.

```rust
use insta::assert_debug_snapshot;

#[test]
fn test_node_graph_serialization() {
    let graph = build_complex_graph();
    let json = serde_json::to_value(&graph).unwrap();

    assert_debug_snapshot!(json);
}
```

The first run saves the output. Subsequent runs compare against the saved snapshot. If it changes, the test fails and shows a diff.

For images:

```rust
#[test]
fn test_render_output() {
    let graph = build_test_graph();
    let image = render(&graph);

    // Save as PNG and compare with reference image
    let reference = load_image("tests/snapshots/expected_output.png");
    assert_images_equal(&image, &reference, tolerance: 0.01);
}
```

This catches regressions in rendering output.

## Testing Error Cases

Don't just test the happy path. Test error handling:

```rust
#[test]
fn test_divide_by_zero() {
    let result = divide(10.0, 0.0);
    assert!(matches!(result, Err(MathError::DivisionByZero)));
}

#[test]
#[should_panic(expected = "index out of bounds")]
fn test_invalid_index() {
    let img = Image::new(100, 100);
    img.get_pixel(200, 200);  // Should panic
}
```

The `#[should_panic]` attribute marks tests that are expected to panic.

## Mocking and Test Doubles

Sometimes you need to fake external dependencies:

```rust
trait FileSystem {
    fn read(&self, path: &str) -> Result<Vec<u8>, io::Error>;
    fn write(&self, path: &str, data: &[u8]) -> Result<(), io::Error>;
}

struct RealFileSystem;

impl FileSystem for RealFileSystem {
    fn read(&self, path: &str) -> Result<Vec<u8>, io::Error> {
        std::fs::read(path)
    }

    fn write(&self, path: &str, data: &[u8]) -> Result<(), io::Error> {
        std::fs::write(path, data)
    }
}

struct MockFileSystem {
    files: HashMap<String, Vec<u8>>,
}

impl FileSystem for MockFileSystem {
    fn read(&self, path: &str) -> Result<Vec<u8>, io::Error> {
        self.files.get(path)
            .cloned()
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "file not found"))
    }

    fn write(&self, path: &str, data: &[u8]) -> Result<(), io::Error> {
        // In a real mock, you'd store this
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_load_document() {
        let mut fs = MockFileSystem { files: HashMap::new() };
        fs.files.insert("test.graphite".to_string(), b"test data".to_vec());

        let doc = load_document(&fs, "test.graphite").unwrap();
        assert_eq!(doc.name, "test");
    }
}
```

The code uses the `FileSystem` trait. In production, pass `RealFileSystem`. In tests, pass `MockFileSystem`.

## Debugging with `dbg!` and `println!`

The quick and dirty approach:

```rust
pub fn complex_calculation(input: &[f32]) -> f32 {
    let intermediate = input.iter().sum::<f32>();
    dbg!(intermediate);  // Prints: [src/lib.rs:123] intermediate = 42.5

    let result = intermediate / input.len() as f32;
    dbg!(result);

    result
}
```

`dbg!()` prints the expression, file, and line number. It returns the value, so you can wrap any expression.

`println!()` for more control:

```rust
println!("Processing pixel at ({}, {}): {:?}", x, y, color);
```

In tests, use `cargo test -- --nocapture` to see print output.

## The Debugger: `rust-lldb` and `rust-gdb`

For complex bugs, use a debugger:

```bash
rust-lldb target/debug/graphite
```

Commands:

- `b src/main.rs:42`: set breakpoint at line 42
- `r`: run program
- `n`: step over (next line)
- `s`: step into (enter function)
- `p variable`: print variable value
- `bt`: backtrace (call stack)

VS Code and CLion have GUI debuggers for Rust. Set breakpoints, inspect variables, step through code.

## Logging with the `log` Crate

For production debugging, use structured logging:

```rust
use log::{debug, info, warn, error};

pub fn execute_node(node: &Node) -> Result<Output, Error> {
    info!("Executing node: {}", node.name);

    match node.eval() {
        Ok(output) => {
            debug!("Node {} produced output: {:?}", node.name, output);
            Ok(output)
        }
        Err(e) => {
            error!("Node {} failed: {}", node.name, e);
            Err(e)
        }
    }
}
```

Configure log level at runtime:

```bash
RUST_LOG=debug cargo run
```

Graphite uses `log` with different levels:

- `error`: something went wrong
- `warn`: something suspicious
- `info`: high-level operations (document loaded, graph executed)
- `debug`: detailed information for debugging
- `trace`: extremely verbose, every function call

Look at `editor/src/main.rs` for log initialization.

## Assertions and Debug Assertions

`assert!` panics if a condition is false:

```rust
pub fn set_pixel(&mut self, x: usize, y: usize, color: Color) {
    assert!(x < self.width && y < self.height, "Pixel coordinates out of bounds");
    self.pixels[y * self.width + x] = color;
}
```

This catches bugs early. If code tries to set an invalid pixel, it crashes immediately instead of corrupting memory.

`debug_assert!` only checks in debug builds:

```rust
pub fn get_pixel_unchecked(&self, x: usize, y: usize) -> Color {
    debug_assert!(x < self.width && y < self.height);
    self.pixels[y * self.width + x]
}
```

Use this for expensive checks that you don't want in release builds.

## Fuzzing with `cargo-fuzz`

Fuzzing generates random inputs to find crashes and panics:

```bash
cargo install cargo-fuzz
cargo fuzz init
```

Create a fuzz target:

```rust
// fuzz/fuzz_targets/parse_document.rs
#![no_main]
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(s) = std::str::from_utf8(data) {
        let _ = parse_document(s);  // Don't panic on invalid input
    }
});
```

Run:

```bash
cargo fuzz run parse_document
```

The fuzzer generates random inputs and looks for panics. When it finds one, it saves the input for reproduction.

This finds edge cases you'd never think to test manually.

## Testing WASM Code

WASM tests run in a browser (or Node.js):

```rust
#[cfg(test)]
#[cfg(target_arch = "wasm32")]
mod wasm_tests {
    use wasm_bindgen_test::*;

    #[wasm_bindgen_test]
    fn test_render_canvas() {
        let canvas = create_test_canvas();
        render_to_canvas(&canvas);

        // Verify canvas contents
    }
}
```

Run with:

```bash
wasm-pack test --headless --chrome
```

This runs tests in a headless browser.

## Your Task: Comprehensive Testing for Node Graph

Write a full test suite for the node graph:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_node() {
        let mut graph = NodeNetwork::new();
        let node_id = graph.add_node(TestNode::new());
        assert!(graph.get_node(node_id).is_some());
    }

    #[test]
    fn test_remove_node() {
        let mut graph = NodeNetwork::new();
        let node_id = graph.add_node(TestNode::new());
        graph.remove_node(node_id);
        assert!(graph.get_node(node_id).is_none());
    }

    #[test]
    fn test_connect_nodes() {
        let mut graph = NodeNetwork::new();
        let node1 = graph.add_node(SourceNode::new());
        let node2 = graph.add_node(ProcessNode::new());

        graph.connect(node1, node2, 0).unwrap();
        assert!(graph.is_connected(node1, node2));
    }

    #[test]
    fn test_circular_dependency_detection() {
        let mut graph = NodeNetwork::new();
        let node1 = graph.add_node(ProcessNode::new());
        let node2 = graph.add_node(ProcessNode::new());

        graph.connect(node1, node2, 0).unwrap();
        let result = graph.connect(node2, node1, 0);

        assert!(matches!(result, Err(GraphError::CircularDependency)));
    }

    #[test]
    fn test_type_compatibility() {
        let mut graph = NodeNetwork::new();
        let img_node = graph.add_node(ImageNode::new());
        let num_node = graph.add_node(NumberNode::new());

        let result = graph.connect(img_node, num_node, 0);
        assert!(matches!(result, Err(GraphError::TypeMismatch { .. })));
    }

    proptest! {
        #[test]
        fn test_graph_execution_deterministic(
            seed in 0u64..1000,
        ) {
            let graph = build_graph_from_seed(seed);

            let result1 = execute_graph(&graph);
            let result2 = execute_graph(&graph);

            // Same graph should produce same result
            assert_eq!(result1, result2);
        }
    }
}
```

Cover:

1. Basic operations (add, remove, connect nodes)
2. Error cases (invalid connections, missing nodes)
3. Edge cases (empty graph, disconnected nodes)
4. Performance (large graphs execute quickly)
5. Determinism (same input produces same output)

## Continuous Integration

Automate testing with CI (GitHub Actions, GitLab CI, etc.):

```yaml
# .github/workflows/test.yml
name: Test

on: [push, pull_request]

jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v2
      - uses: actions-rs/toolchain@v1
        with:
          toolchain: stable
      - run: cargo test --all
      - run: cargo test --all --release
      - run: cargo clippy -- -D warnings
      - run: cargo fmt -- --check
```

Every push runs tests, lints, and format checks. Catches issues before they reach main.

Graphite's CI is in `.github/workflows/`. It tests on Linux, macOS, Windows, and WASM.

## The Big Picture

```mermaid
graph TD
    A[Write Code] --> B[Write Tests]
    B --> C[Run Tests Locally]
    C --> D{Tests Pass?}

    D -->|No| E[Debug]
    E --> F[Fix Code]
    F --> C

    D -->|Yes| G[Push to GitHub]
    G --> H[CI Runs Tests]
    H --> I{CI Pass?}

    I -->|No| E
    I -->|Yes| J[Merge to Main]

    K[Fuzzer Finds Issue] --> E
    L[User Reports Bug] --> M[Write Reproduction Test]
    M --> E
```

Testing is a cycle. Write tests, fix bugs, write more tests. Eventually, the code becomes robust.

## When Tests Aren't Enough

Tests can't catch everything:

- **Logic errors**: the code does what you told it, not what you meant
- **Performance regressions**: tests pass but code is slower
- **UX issues**: code works but is confusing
- **Edge cases you didn't think of**: the inputs you didn't test

This is why code review, profiling, user testing, and fuzzing all matter.

But tests catch the majority of bugs. In Graphite, a PR without tests is rare. If you're fixing a bug, add a test that would have caught it.

Next: the final part, where you'll build your first real contribution to Graphite: a Jupyter kernel for experimenting with Graphite's node graph DSL.

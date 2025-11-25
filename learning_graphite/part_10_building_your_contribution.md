# Part 10: Building Your Contribution (Or: A Jupyter Kernel for Graphite's Node Graph)

## Start at the End

You're building a Jupyter kernel that lets users experiment with Graphite's node graph in notebooks. Users can write node graph code in cells, execute them, and see rendered output inline. This is your first real contribution to Graphite, combining everything you've learned: Rust fundamentals, ownership, traits, error handling, async, FFI, testing, and performance.

Here's what it looks like in action:

```python
# In a Jupyter notebook
%%graphite
input = load_image("photo.jpg")
blurred = blur(input, radius=5)
adjusted = opacity(blurred, factor=0.7)
output(adjusted)
```

The cell executes, the node graph compiles and runs in Rust, and the output image displays in the notebook.

This is the kind of contribution that makes Graphite more accessible to non-programmers and provides a playground for testing node combinations.

## The Architecture: Jupyter Protocol + Rust Backend

Jupyter notebooks communicate with kernels via the Jupyter messaging protocol (JSON over ZeroMQ). A kernel receives code execution requests, runs the code, and sends back results.

Our architecture:

```mermaid
graph LR
    A[Jupyter Notebook] -->|Execute Request| B[Python Kernel Wrapper]
    B -->|FFI Call| C[Rust Graphite Kernel]
    C -->|Parse| D[Node Graph]
    D -->|Compile| E[Executor]
    E -->|Execute| F[Result]
    F -->|Serialize| G[Image Data]
    G -->|FFI Return| B
    B -->|Display Result| A
```

We'll write:

1. **Rust library**: parses Graphite DSL, compiles and executes node graphs
2. **Python wrapper**: uses PyO3 to call Rust from Python
3. **Jupyter kernel**: implements the Jupyter protocol using the Python wrapper

## Part 1: The Rust Library

Create a new crate:

```bash
cd /path/to/graphite
mkdir -p graphite-kernel
cd graphite-kernel
cargo init --lib
```

`Cargo.toml`:

```toml
[package]
name = "graphite-kernel"
version = "0.1.0"
edition = "2021"

[lib]
crate-type = ["cdylib", "rlib"]

[dependencies]
graph-craft = { path = "../node-graph/graph-craft" }
graphene-core = { path = "../node-graph/nodes/gcore" }
serde = { workspace = true }
serde_json = { workspace = true }
anyhow = { workspace = true }
pyo3 = { version = "0.22", features = ["extension-module"] }
```

`src/lib.rs`:

```rust
use pyo3::prelude::*;
use pyo3::types::PyBytes;
use anyhow::Result;

mod parser;
mod executor;

/// Parse and execute Graphite DSL code
#[pyfunction]
fn execute_graphite(code: &str) -> PyResult<Vec<u8>> {
    match execute_internal(code) {
        Ok(image_data) => Ok(image_data),
        Err(e) => Err(PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(
            format!("Execution failed: {}", e)
        )),
    }
}

fn execute_internal(code: &str) -> Result<Vec<u8>> {
    // Parse the DSL into a node graph
    let graph = parser::parse_dsl(code)?;

    // Compile and execute the graph
    let result = executor::execute_graph(&graph)?;

    // Encode the result as PNG
    let image_data = encode_png(&result)?;

    Ok(image_data)
}

fn encode_png(image: &ImageFrame<Color>) -> Result<Vec<u8>> {
    // Use image crate to encode
    use image::{RgbaImage, ImageBuffer};

    let img = ImageBuffer::from_fn(image.width as u32, image.height as u32, |x, y| {
        let pixel = image.get_pixel(x as usize, y as usize);
        image::Rgba([pixel.red, pixel.green, pixel.blue, pixel.alpha])
    });

    let mut buffer = Vec::new();
    img.write_to(&mut std::io::Cursor::new(&mut buffer), image::ImageFormat::Png)?;

    Ok(buffer)
}

/// Python module
#[pymodule]
fn graphite_kernel(_py: Python, m: &PyModule) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(execute_graphite, m)?)?;
    Ok(())
}
```

## Part 2: The DSL Parser

We need a simple DSL for node graphs. Let's design something readable:

```
input = load_image("photo.jpg")
blurred = blur(input, radius=5.0)
adjusted = opacity(blurred, factor=0.7)
output(adjusted)
```

This maps to a node graph:

```
LoadImage("photo.jpg") → Blur(radius=5.0) → Opacity(factor=0.7) → Output
```

`src/parser.rs`:

```rust
use anyhow::{Result, bail};
use graph_craft::document::NodeNetwork;
use std::collections::HashMap;

pub fn parse_dsl(code: &str) -> Result<NodeNetwork> {
    let mut graph = NodeNetwork::new();
    let mut variables: HashMap<String, NodeId> = HashMap::new();

    for line in code.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        parse_statement(line, &mut graph, &mut variables)?;
    }

    Ok(graph)
}

fn parse_statement(
    line: &str,
    graph: &mut NodeNetwork,
    variables: &mut HashMap<String, NodeId>,
) -> Result<()> {
    // Match patterns like:
    // variable = function(args...)
    // function(args...)

    if let Some((var, expr)) = line.split_once('=') {
        let var = var.trim();
        let expr = expr.trim();
        let node_id = parse_expression(expr, graph, variables)?;
        variables.insert(var.to_string(), node_id);
    } else {
        parse_expression(line, graph, variables)?;
    }

    Ok(())
}

fn parse_expression(
    expr: &str,
    graph: &mut NodeNetwork,
    variables: &HashMap<String, NodeId>,
) -> Result<NodeId> {
    // Parse function calls like: blur(input, radius=5.0)

    let (func_name, args_str) = if let Some(idx) = expr.find('(') {
        let name = &expr[..idx];
        let args = &expr[idx+1..expr.len()-1]; // Remove ()
        (name, args)
    } else {
        bail!("Invalid expression: {}", expr);
    };

    match func_name {
        "load_image" => {
            let path = parse_string_arg(args_str)?;
            Ok(graph.add_node(create_image_input_node(path)))
        }
        "blur" => {
            let (input, radius) = parse_blur_args(args_str, variables)?;
            let node_id = graph.add_node(create_blur_node(radius));
            graph.connect(input, node_id, 0)?;
            Ok(node_id)
        }
        "opacity" => {
            let (input, factor) = parse_opacity_args(args_str, variables)?;
            let node_id = graph.add_node(create_opacity_node(factor));
            graph.connect(input, node_id, 0)?;
            Ok(node_id)
        }
        "output" => {
            let input = variables.get(args_str.trim())
                .ok_or_else(|| anyhow::anyhow!("Unknown variable: {}", args_str))?;
            let node_id = graph.add_node(create_output_node());
            graph.connect(*input, node_id, 0)?;
            Ok(node_id)
        }
        _ => bail!("Unknown function: {}", func_name),
    }
}

fn parse_string_arg(args: &str) -> Result<String> {
    // Parse "string" or 'string'
    let trimmed = args.trim();
    if (trimmed.starts_with('"') && trimmed.ends_with('"')) ||
       (trimmed.starts_with('\'') && trimmed.ends_with('\'')) {
        Ok(trimmed[1..trimmed.len()-1].to_string())
    } else {
        bail!("Expected string argument, got: {}", args);
    }
}

fn parse_blur_args(
    args: &str,
    variables: &HashMap<String, NodeId>,
) -> Result<(NodeId, f32)> {
    // Parse: input, radius=5.0
    let parts: Vec<&str> = args.split(',').collect();
    if parts.len() != 2 {
        bail!("blur() expects 2 arguments");
    }

    let input_var = parts[0].trim();
    let input = variables.get(input_var)
        .ok_or_else(|| anyhow::anyhow!("Unknown variable: {}", input_var))?;

    let radius_str = parts[1].trim();
    let radius = if let Some(val) = radius_str.strip_prefix("radius=") {
        val.parse::<f32>()?
    } else {
        bail!("Expected radius=<value>, got: {}", radius_str);
    };

    Ok((*input, radius))
}

// Similar parsers for other node types...
```

This is a simple recursive descent parser. For a real implementation, consider using a parser combinator library like `nom` or `pest`.

## Part 3: The Python Wrapper

Build the Rust library:

```bash
cd graphite-kernel
maturin develop  # Or `pip install maturin && maturin develop`
```

This builds the Rust code and installs it as a Python module.

Test it:

```python
import graphite_kernel

code = """
input = load_image("test.jpg")
blurred = blur(input, radius=5.0)
output(blurred)
"""

image_data = graphite_kernel.execute_graphite(code)

# Display in notebook
from IPython.display import Image, display
display(Image(data=image_data))
```

If this works, you have Rust executing from Python.

## Part 4: The Jupyter Kernel

Jupyter kernels implement the Jupyter messaging protocol. The simplest approach: extend an existing kernel.

Create `kernel.py`:

```python
from ipykernel.kernelbase import Kernel
import graphite_kernel

class GraphiteKernel(Kernel):
    implementation = 'Graphite'
    implementation_version = '0.1'
    language = 'graphite'
    language_version = '0.1'
    language_info = {
        'name': 'graphite',
        'mimetype': 'text/x-graphite',
        'file_extension': '.graphite',
    }
    banner = "Graphite Node Graph Kernel"

    def do_execute(self, code, silent, store_history=True, user_expressions=None, allow_stdin=False):
        if not silent:
            try:
                # Execute the Graphite code
                image_data = graphite_kernel.execute_graphite(code)

                # Send the image to the notebook
                self.send_response(self.iopub_socket, 'display_data', {
                    'data': {
                        'image/png': image_data
                    },
                    'metadata': {}
                })

                return {
                    'status': 'ok',
                    'execution_count': self.execution_count,
                    'payload': [],
                    'user_expressions': {},
                }
            except Exception as e:
                self.send_response(self.iopub_socket, 'stream', {
                    'name': 'stderr',
                    'text': f'Error: {str(e)}\n'
                })

                return {
                    'status': 'error',
                    'execution_count': self.execution_count,
                    'ename': type(e).__name__,
                    'evalue': str(e),
                    'traceback': [],
                }

        return {'status': 'ok', 'execution_count': self.execution_count}

if __name__ == '__main__':
    from ipykernel.kernelapp import IPKernelApp
    IPKernelApp.launch_instance(kernel_class=GraphiteKernel)
```

Register the kernel:

```bash
jupyter kernelspec install graphite_kernel --user
```

Create a `kernel.json`:

```json
{
  "argv": [
    "python",
    "-m",
    "graphite_kernel",
    "-f",
    "{connection_file}"
  ],
  "display_name": "Graphite",
  "language": "graphite"
}
```

Now launch Jupyter:

```bash
jupyter notebook
```

Create a new notebook with the "Graphite" kernel. Type:

```
input = load_image("photo.jpg")
blurred = blur(input, radius=5.0)
output(blurred)
```

Execute the cell. If all went well, you see the blurred image rendered inline.

## Part 5: Testing Your Kernel

Write tests for the parser:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_graph() {
        let code = r#"
            input = load_image("test.jpg")
            output(input)
        "#;

        let graph = parse_dsl(code).unwrap();
        assert_eq!(graph.nodes.len(), 2);
    }

    #[test]
    fn test_parse_blur_pipeline() {
        let code = r#"
            input = load_image("test.jpg")
            blurred = blur(input, radius=5.0)
            output(blurred)
        "#;

        let graph = parse_dsl(code).unwrap();
        assert_eq!(graph.nodes.len(), 3);
    }

    #[test]
    fn test_parse_error_unknown_variable() {
        let code = "output(unknown_var)";
        assert!(parse_dsl(code).is_err());
    }
}
```

Integration test with Python:

```python
# tests/test_kernel.py
import pytest
import graphite_kernel

def test_execute_simple_graph():
    code = """
    input = load_image("tests/fixtures/test.jpg")
    output(input)
    """

    result = graphite_kernel.execute_graphite(code)
    assert len(result) > 0  # Should return PNG data
    assert result[:8] == b'\x89PNG\r\n\x1a\n'  # PNG magic bytes

def test_execute_blur():
    code = """
    input = load_image("tests/fixtures/test.jpg")
    blurred = blur(input, radius=5.0)
    output(blurred)
    """

    result = graphite_kernel.execute_graphite(code)
    assert len(result) > 0

def test_error_unknown_function():
    code = "unknown_function()"

    with pytest.raises(RuntimeError, match="Unknown function"):
        graphite_kernel.execute_graphite(code)
```

## Part 6: Making It Fast

The kernel should be responsive. Optimize:

1. **Lazy loading**: don't load images until needed
2. **Caching**: cache loaded images between executions
3. **Parallel execution**: use Rayon to parallelize node execution
4. **Incremental compilation**: if only part of the graph changed, recompile only that part

Implement caching:

```rust
use std::sync::Arc;
use std::sync::Mutex;
use std::collections::HashMap;

lazy_static::lazy_static! {
    static ref IMAGE_CACHE: Arc<Mutex<HashMap<String, ImageFrame<Color>>>> =
        Arc::new(Mutex::new(HashMap::new()));
}

fn load_image_cached(path: &str) -> Result<ImageFrame<Color>> {
    let mut cache = IMAGE_CACHE.lock().unwrap();

    if let Some(image) = cache.get(path) {
        return Ok(image.clone());
    }

    let image = load_image_from_disk(path)?;
    cache.insert(path.to_string(), image.clone());

    Ok(image)
}
```

Between executions, images stay in cache. Loading the same image twice is instant.

## Part 7: Extending the DSL

Add more nodes:

```rust
// Color adjustment nodes
fn parse_brightness_args(...) -> Result<(NodeId, f32)> { ... }
fn parse_contrast_args(...) -> Result<(NodeId, f32)> { ... }
fn parse_saturation_args(...) -> Result<(NodeId, f32)> { ... }

// Geometric transforms
fn parse_rotate_args(...) -> Result<(NodeId, f32)> { ... }
fn parse_scale_args(...) -> Result<(NodeId, f32, f32)> { ... }

// Filters
fn parse_sharpen_args(...) -> Result<(NodeId, f32)> { ... }
fn parse_edge_detect_args(...) -> Result<NodeId> { ... }

// Compositing
fn parse_blend_args(...) -> Result<(NodeId, NodeId, BlendMode)> { ... }
```

Each node maps to Graphite's existing node implementations. You're just providing a text interface to the visual node graph.

## Part 8: Documentation and Examples

Write a tutorial notebook:

```markdown
# Graphite Node Graph Tutorial

## Loading Images

input = load_image("photo.jpg")
output(input)

## Applying Blur

blurred = blur(input, radius=10.0)
output(blurred)

## Chaining Operations

input = load_image("photo.jpg")
blurred = blur(input, radius=5.0)
adjusted = opacity(blurred, factor=0.8)
output(adjusted)

## Multiple Branches

input = load_image("photo.jpg")
blurred = blur(input, radius=5.0)
sharpened = sharpen(input, amount=2.0)
combined = blend(blurred, sharpened, mode="multiply")
output(combined)
```

Provide example notebooks users can run to learn the system.

## Part 9: Contributing Back to Graphite

Now you have a working Jupyter kernel. Time to contribute:

1. **Fork Graphite on GitHub**
2. **Create a feature branch**: `git checkout -b feature/jupyter-kernel`
3. **Add your code** to a new directory: `graphite-kernel/`
4. **Write tests** (you've already done this)
5. **Write documentation**: README explaining how to install and use
6. **Update main README**: mention the Jupyter kernel in the features list
7. **Create a pull request**

Your PR description:

```markdown
# Add Jupyter Kernel for Graphite Node Graphs

## Summary
This PR adds a Jupyter kernel that allows users to experiment with Graphite's node graph system in Jupyter notebooks. Users can write simple DSL code to build node graphs, execute them, and see results inline.

## Motivation
Lowering the barrier to entry for experimenting with Graphite's node system. Non-programmers can use the familiar notebook interface to learn and test node combinations.

## Implementation
- Rust library (`graphite-kernel`) that parses a simple DSL and compiles it to Graphite's node graph format
- Python bindings using PyO3
- Jupyter kernel implementation using ipykernel
- Comprehensive tests for parser and executor
- Example notebooks demonstrating usage

## Testing
- Unit tests for parser
- Integration tests for Python bindings
- Manual testing in Jupyter notebooks

## Screenshots
[Include screenshots of the kernel in action]

## Future Work
- Syntax highlighting for the DSL
- Auto-completion in the notebook
- Live preview of node graph structure
- Export notebooks to .graphite files
```

## Part 10: The Bigger Picture

You've built something that:

1. **Uses Rust's type system** to parse and validate node graphs
2. **Leverages ownership** to manage image data without leaks
3. **Employs traits** to make the parser extensible
4. **Handles errors gracefully** with Result types
5. **Uses macros** (if you extended the parser with macro_rules!)
6. **Bridges Rust and Python** with FFI
7. **Compiles to a Python extension** that's fast
8. **Integrates with Jupyter**, a major ecosystem
9. **Is thoroughly tested** with unit and integration tests
10. **Contributes to an open-source project**

This is Rust in the real world. Not toy examples, but actual useful software that combines multiple domains (graphics, parsing, FFI, Python interop).

## Your Journey

You started knowing Python but not Rust. Now you've:

- Written Rust code that manipulates graphics at the pixel level
- Understood ownership, borrowing, and lifetimes
- Mastered traits and generics
- Built error-handling systems
- Generated code with macros
- Handled async operations
- Compiled to both native and WebAssembly
- Optimized for performance
- Written comprehensive tests
- Built a real contribution

You're now a Graphite contributor. More than that, you're a Rust programmer who can build real systems.

## What's Next

Ideas for further contributions:

1. **Extend the DSL**: add variables, loops, conditionals
2. **Add a REPL**: interactive prompt for testing nodes
3. **Create a language server**: LSP for IDE support (autocomplete, go-to-definition)
4. **Build a visual debugger**: inspect node graph state during execution
5. **Implement a JIT compiler**: compile frequently-used graph patterns to specialized code
6. **Add GPU acceleration**: use wgpu for compute shaders
7. **Create a node library system**: package and share custom nodes

Each of these builds on what you've learned and pushes deeper into systems programming, compilers, graphics, and performance.

## The Endgame

Graphite is ambitious: a graphics engine that rivals proprietary software, built entirely in the open. Your contribution makes it more accessible, more useful, more complete.

But more importantly, you've learned to think in Rust. You understand why the borrow checker complains, why lifetimes matter, why traits are powerful. You can read Graphite's codebase and understand what it's doing. You can contribute not just this kernel, but improvements to the node system, the renderer, the editor.

This is the beginning, not the end. The codebase is yours to explore, improve, and extend. Every PR makes Graphite better. Every test prevents bugs. Every optimization makes it faster.

Welcome to the Graphite community. Now go build something remarkable.

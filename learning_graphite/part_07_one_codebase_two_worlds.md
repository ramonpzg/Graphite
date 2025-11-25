# Part 7: One Codebase, Two Worlds (Or: How Graphite Runs Natively and in the Browser)

## Start at the End

You're implementing a rendering function that works identically on desktop (native x86/ARM) and in the browser (WebAssembly). Same Rust code, two completely different execution environments. By the end, you'll understand why this is possible and why it gives Graphite a massive advantage over traditional graphics software.

Here's the same function running in both environments:

```rust
#[cfg_attr(target_arch = "wasm32", wasm_bindgen)]
pub fn render_node_graph(graph_json: &str) -> Vec<u8> {
    let graph: NodeNetwork = serde_json::from_str(graph_json).unwrap();
    let executor = GraphExecutor::new(graph);
    let result = executor.execute();
    encode_image(result)
}
```

On desktop, this compiles to a native function. In WASM, it becomes a JavaScript-callable function. The logic is identical.

## WebAssembly: The Portable Binary

WebAssembly (WASM) is a binary instruction format designed as a compilation target. It's:

- **Fast**: near-native performance
- **Safe**: sandboxed, memory-safe by design
- **Portable**: runs anywhere (browsers, servers, embedded)
- **Language-agnostic**: compile from Rust, C, C++, Go, etc.

Rust has first-class WASM support. You write normal Rust code, compile to WASM, and it runs in the browser.

Compare to alternatives:

**JavaScript**: interpreted, dynamically typed, can't match native performance for heavy computation

**Emscripten (compile C++ to JS)**: generates huge files, still runs in JS engine, not as fast as WASM

**Native apps**: fast, but can't run in a browser

WASM gives you native performance in the browser. This is why Graphite can do real-time graphics manipulation on the web.

## The WASM Compilation Target

Rust supports WASM as a target:

```bash
rustup target add wasm32-unknown-unknown
cargo build --target wasm32-unknown-unknown
```

The `wasm32-unknown-unknown` target means:

- `wasm32`: 32-bit WebAssembly
- `unknown`: no operating system (WASM is OS-agnostic)
- `unknown`: no environment ABI (generic WASM)

Graphite's `frontend/wasm/Cargo.toml` defines the WASM build:

```toml
[lib]
crate-type = ["cdylib"]  # C-compatible dynamic library (what WASM needs)

[dependencies]
wasm-bindgen = "0.2"
```

The `cdylib` crate type produces a dynamic library that JavaScript can call.

## wasm-bindgen: The Bridge

`wasm-bindgen` is the glue between Rust and JavaScript. It generates the JavaScript bindings to call your Rust code.

```rust
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[wasm_bindgen]
pub struct Color {
    r: u8,
    g: u8,
    b: u8,
}

#[wasm_bindgen]
impl Color {
    #[wasm_bindgen(constructor)]
    pub fn new(r: u8, g: u8, b: u8) -> Color {
        Color { r, g, b }
    }

    pub fn red(&self) -> u8 {
        self.r
    }
}
```

Compile this, and `wasm-bindgen` generates JavaScript code:

```javascript
export function add(a, b) {
    return wasm.add(a, b);
}

export class Color {
    constructor(r, g, b) {
        const ret = wasm.color_new(r, g, b);
        return Color.__wrap(ret);
    }

    red() {
        return wasm.color_red(this.ptr);
    }
}
```

From JavaScript:

```javascript
import { add, Color } from './my_wasm.js';

console.log(add(5, 3));  // 8

const color = new Color(255, 0, 0);
console.log(color.red());  // 255
```

The Rust functions are callable from JavaScript as if they were native JS functions.

## Passing Data Between Rust and JavaScript

Simple types (integers, floats, booleans) are copied across the boundary. Complex types (strings, arrays, objects) need more care.

**Strings**:

```rust
#[wasm_bindgen]
pub fn greet(name: &str) -> String {
    format!("Hello, {}!", name)
}
```

From JavaScript:

```javascript
console.log(greet("Graphite"));  // "Hello, Graphite!"
```

`wasm-bindgen` handles UTF-8 encoding/decoding.

**Arrays**:

```rust
#[wasm_bindgen]
pub fn process_pixels(pixels: &[u8]) -> Vec<u8> {
    pixels.iter().map(|&p| p.saturating_add(10)).collect()
}
```

From JavaScript:

```javascript
const pixels = new Uint8Array([100, 150, 200]);
const result = process_pixels(pixels);
console.log(result);  // Uint8Array [110, 160, 210]
```

The array is copied across the boundary. For large data, use shared memory instead.

**Shared Memory** (zero-copy):

```rust
#[wasm_bindgen]
pub fn process_image_in_place(pixels: &mut [u8]) {
    for pixel in pixels.iter_mut() {
        *pixel = pixel.saturating_add(10);
    }
}
```

From JavaScript:

```javascript
const memory = new WebAssembly.Memory({ initial: 10 });
const pixels = new Uint8Array(memory.buffer, 0, 1000);
pixels.fill(100);

process_image_in_place(pixels);
console.log(pixels[0]);  // 110
```

The array lives in WASM's linear memory. JavaScript accesses it directly, no copy needed.

## Graphite's WASM Architecture

Look at `frontend/wasm/src/lib.rs`:

```rust
#[wasm_bindgen]
pub struct WasmEditorInstance {
    editor: Editor,
}

#[wasm_bindgen]
impl WasmEditorInstance {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        // Initialize editor
        WasmEditorInstance {
            editor: Editor::new(),
        }
    }

    pub fn handle_message(&mut self, message: &str) -> String {
        // Deserialize message from JSON
        let message: Message = serde_json::from_str(message).unwrap();

        // Process message
        let responses = self.editor.handle_message(message);

        // Serialize responses to JSON
        serde_json::to_string(&responses).unwrap()
    }
}
```

The JavaScript frontend sends messages as JSON strings. The Rust editor processes them and returns responses as JSON.

This architecture:

1. Minimal data crossing the JS/Rust boundary (just JSON strings)
2. All heavy computation in Rust (fast)
3. UI in JavaScript/TypeScript (flexible, good browser APIs)

## Conditional Compilation for Platform-Specific Code

Some code only makes sense on certain platforms:

```rust
#[cfg(target_arch = "wasm32")]
fn get_window() -> web_sys::Window {
    web_sys::window().expect("no window")
}

#[cfg(not(target_arch = "wasm32"))]
fn get_window() -> NativeWindow {
    // Native window handling
}
```

The `#[cfg(...)]` attribute includes or excludes code based on the target.

Graphite uses this extensively. Look at `editor/src/messages/input_mapper/mod.rs`:

```rust
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

#[cfg(not(target_arch = "wasm32"))]
use native_dialog::FileDialog;
```

On WASM, use browser APIs. On native, use native file dialogs.

## The web-sys Crate: Browser APIs in Rust

`web-sys` provides Rust bindings to browser APIs:

```rust
use web_sys::{window, Document, HtmlCanvasElement};

fn get_canvas() -> HtmlCanvasElement {
    let window = window().unwrap();
    let document = window.document().unwrap();
    document.get_element_by_id("canvas")
        .unwrap()
        .dyn_into::<HtmlCanvasElement>()
        .unwrap()
}

fn draw_on_canvas() {
    let canvas = get_canvas();
    let context = canvas
        .get_context("2d")
        .unwrap()
        .unwrap()
        .dyn_into::<web_sys::CanvasRenderingContext2d>()
        .unwrap();

    context.set_fill_style(&"red".into());
    context.fill_rect(0.0, 0.0, 100.0, 100.0);
}
```

This is Rust code calling browser APIs. It compiles to WASM that calls the actual JavaScript APIs.

Graphite uses `web-sys` for rendering in the browser. Look at `frontend/wasm/src/render.rs` (hypothetically, the actual file structure may differ).

## The js-sys Crate: JavaScript Standard Library

`js-sys` provides bindings to JavaScript's standard library:

```rust
use js_sys::{Date, Math};

fn current_timestamp() -> f64 {
    Date::now()
}

fn random_color() -> (u8, u8, u8) {
    let r = (Math::random() * 256.0) as u8;
    let g = (Math::random() * 256.0) as u8;
    let b = (Math::random() * 256.0) as u8;
    (r, g, b)
}
```

## FFI: Calling Native Libraries

On desktop, you can call native libraries using FFI (Foreign Function Interface).

Suppose you want to call a C library:

```c
// my_lib.h
int add(int a, int b);
```

From Rust:

```rust
extern "C" {
    fn add(a: i32, b: i32) -> i32;
}

fn main() {
    unsafe {
        let result = add(5, 3);
        println!("Result: {}", result);
    }
}
```

The `extern "C"` block declares foreign functions. Calling them requires `unsafe` because Rust can't verify their safety.

Graphite uses FFI for platform-specific features. Look at `desktop/src/cef/` for Chromium Embedded Framework integration.

## Building for Both Targets

Graphite's build process:

**Native**:

```bash
cargo build --release
```

Produces a native executable.

**WASM**:

```bash
cd frontend/wasm
wasm-pack build --target web
```

Produces WASM and JavaScript bindings.

The core logic (`node-graph/`, `editor/`) is shared. Only the frontend differs (native UI vs browser UI).

## Your Task

Implement a simple drawing application that runs on both native and WASM:

```rust
pub struct DrawingApp {
    pixels: Vec<u8>,
    width: usize,
    height: usize,
}

impl DrawingApp {
    pub fn new(width: usize, height: usize) -> Self {
        DrawingApp {
            pixels: vec![255; width * height * 4],  // RGBA
            width,
            height,
        }
    }

    pub fn set_pixel(&mut self, x: usize, y: usize, r: u8, g: u8, b: u8) {
        let idx = (y * self.width + x) * 4;
        self.pixels[idx] = r;
        self.pixels[idx + 1] = g;
        self.pixels[idx + 2] = b;
        self.pixels[idx + 3] = 255;
    }

    pub fn get_pixels(&self) -> &[u8] {
        &self.pixels
    }
}

// WASM bindings
#[cfg(target_arch = "wasm32")]
mod wasm {
    use super::*;
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen]
    pub struct WasmDrawingApp {
        app: DrawingApp,
    }

    #[wasm_bindgen]
    impl WasmDrawingApp {
        #[wasm_bindgen(constructor)]
        pub fn new(width: usize, height: usize) -> Self {
            WasmDrawingApp {
                app: DrawingApp::new(width, height),
            }
        }

        pub fn set_pixel(&mut self, x: usize, y: usize, r: u8, g: u8, b: u8) {
            self.app.set_pixel(x, y, r, g, b);
        }

        pub fn get_pixels(&self) -> Vec<u8> {
            self.app.get_pixels().to_vec()
        }
    }
}

// Native bindings (hypothetical GUI framework)
#[cfg(not(target_arch = "wasm32"))]
mod native {
    use super::*;

    pub fn run_app() {
        let mut app = DrawingApp::new(800, 600);

        // Event loop
        loop {
            // Handle input
            // Update app
            // Render pixels to screen
        }
    }
}
```

Add features:

1. Drawing lines (Bresenham's algorithm)
2. Flood fill
3. Saving/loading images (platform-specific: file system on native, `localStorage` on WASM)

## WASM Limitations

WASM in browsers has constraints:

- **No file system**: use browser APIs (File API, `localStorage`)
- **No threads (yet)**: single-threaded, though WASM threads are coming
- **No direct DOM access**: must go through JavaScript
- **Limited debugging**: improving, but not as good as native

Graphite works around these:

- File operations use browser's File API via `web-sys`
- Heavy computation is single-threaded in WASM (multi-threaded on native)
- Rendering uses Canvas API or WebGPU via JavaScript bridge

## The Performance Story

WASM is fast, but not as fast as native:

- **WASM**: ~80% of native performance (source: various benchmarks)
- **JavaScript**: ~20-50% of native performance (highly variable)

The gap comes from:

- WASM's sandboxing overhead
- No direct system calls
- Single-threaded (for now)

But 80% of native is plenty for most graphics work. Graphite's WASM version is responsive, smooth, and fast enough for professional use.

## The Big Picture

```mermaid
graph TD
    A[Rust Source Code] --> B{Compilation Target}

    B -->|Native| C[rustc]
    C --> D[Native Binary]
    D --> E[Desktop App]

    B -->|WASM| F[wasm-pack]
    F --> G[WASM Module]
    G --> H[wasm-bindgen]
    H --> I[JavaScript Bindings]
    I --> J[Web App]

    K[Shared Core Logic] --> A
    L[Platform-Specific Code] --> A

    E --> M[Native UI]
    J --> N[Browser UI]
```

The same Rust code compiles to both native and WASM. Platform-specific code is gated by `#[cfg(...)]`. The core logic is 100% shared.

This is Graphite's superpower: write once, run everywhere. Not "write once, debug everywhere" like Java. Actually the same code, running at near-native performance, on desktop and web.

## Why This Matters

Traditional graphics software:

- **Photoshop**: native app, no web version (Photoshop on web is a thin client streaming from servers)
- **Figma**: web app, custom rendering engine, not portable to native
- **GIMP**: native app, no web version

Graphite: both. Same codebase, same features, same performance (mostly), native and web.

For users: access from any device, no installation for web version, or full native performance on desktop.

For developers: one codebase to maintain, bugs fixed in both versions simultaneously.

Next: we'll explore performance optimization, or how to make Rust code go faster when the compiler's automatic optimizations aren't enough.

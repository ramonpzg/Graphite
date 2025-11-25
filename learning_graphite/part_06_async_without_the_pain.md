# Part 6: Async Without the Pain (Or: How to Do I/O Without Blocking the Universe)

## Start at the End

You're implementing document loading in Graphite's editor. When a user opens a file, you need to read it from disk (slow), parse it (potentially slow), build the node graph (complex), and update the UI (fast). You can't block the UI thread waiting for disk I/O, or the editor freezes.

By the end, you'll understand how Rust's async system lets you write code that looks synchronous but runs asynchronously, and why this is more efficient than Python's asyncio or JavaScript's promises.

Here's what we're building:

```rust
async fn load_document(path: &str) -> Result<Document, DocumentError> {
    let data = read_file(path).await?;
    let parsed = parse_document(&data).await?;
    let graph = build_node_graph(parsed).await?;
    Ok(Document::new(graph))
}
```

That `.await` is where the magic happens. The function pauses without blocking the thread, lets other work happen, and resumes when the data is ready.

## Async vs Threads vs Callbacks

Three ways to handle long-running operations:

**Threads** (Python's `threading`):

```python
def load_document(path):
    thread = threading.Thread(target=_load_document, args=(path,))
    thread.start()
    thread.join()  # Blocks current thread
    return result
```

Every thread has a stack (typically 1-2MB). A thousand concurrent operations need gigabytes of memory.

**Callbacks** (JavaScript's old style):

```javascript
loadDocument(path, (err, data) => {
    if (err) return handleError(err);
    parseDocument(data, (err, parsed) => {
        if (err) return handleError(err);
        buildGraph(parsed, (err, graph) => {
            if (err) return handleError(err);
            // Welcome to callback hell
        });
    });
});
```

Callback hell. Error handling repeated everywhere. No linear flow.

**Async/await** (Rust, modern Python/JavaScript):

```rust
async fn load_document(path: &str) -> Result<Document, Error> {
    let data = read_file(path).await?;
    let parsed = parse_document(&data).await?;
    let graph = build_node_graph(parsed).await?;
    Ok(Document::new(graph))
}
```

Linear flow, error handling with `?`, looks like synchronous code. But it doesn't block threads.

## Futures: Lazy Computation

When you call an `async fn`, it doesn't run immediately. It returns a `Future`:

```rust
async fn compute() -> i32 {
    expensive_operation()
}

let future = compute();  // Nothing happens yet
let result = future.await;  // Now it runs
```

A `Future` is like a suspended computation. It's a state machine that knows how to make progress.

Compare to Python:

```python
async def compute():
    return expensive_operation()

coro = compute()  # Creates a coroutine
result = await coro  # Runs it
```

Similar, but Rust's futures are zero-cost. They're state machines compiled to efficient machine code. Python's coroutines use frame objects and have runtime overhead.

## The `async` Keyword

An `async fn` is sugar for a function that returns a `Future`:

```rust
async fn load_file(path: &str) -> Result<String, io::Error> {
    let data = tokio::fs::read_to_string(path).await?;
    Ok(data)
}
```

expands to:

```rust
fn load_file(path: &str) -> impl Future<Output = Result<String, io::Error>> {
    async move {
        let data = tokio::fs::read_to_string(path).await?;
        Ok(data)
    }
}
```

The `impl Future<Output = T>` means "returns something that implements `Future` with output type `T`."

## The `.await` Operator

The `.await` operator pauses execution until the future completes:

```rust
let data = read_file(path).await;
```

Under the hood, this:

1. Polls the future to see if it's ready
2. If ready, extracts the value
3. If not ready, yields control back to the executor
4. Resumes later when the future is ready

The function doesn't block a thread. It yields, lets other work happen, and resumes when data is ready.

## Executors: The Runtime

Futures don't run themselves. You need an executor (also called a runtime) to poll them.

```rust
#[tokio::main]
async fn main() {
    let result = load_document("test.graphite").await;
    println!("{:?}", result);
}
```

The `#[tokio::main]` macro creates a Tokio runtime that executes the async main function.

Without it:

```rust
fn main() {
    let runtime = tokio::runtime::Runtime::new().unwrap();
    runtime.block_on(async {
        let result = load_document("test.graphite").await;
        println!("{:?}", result);
    });
}
```

The runtime manages a thread pool, schedules futures, and handles I/O events.

Graphite uses different runtimes for different targets:

- Desktop: Tokio (multi-threaded executor)
- WASM: `wasm-bindgen-futures` (single-threaded, browser event loop)

## Async in the Node Graph

Look at `node-graph/interpreted-executor/src/lib.rs`:

```rust
pub async fn execute_node(&self, node_id: NodeId) -> Result<Box<dyn DynAny>, ExecutionError> {
    let proto_node = &self.nodes[node_id];

    // Evaluate inputs asynchronously
    let mut input_values = Vec::new();
    for input in &proto_node.inputs {
        let value = self.execute_node(input.node_id).await?;
        input_values.push(value);
    }

    // Construct and evaluate the node
    let output = proto_node.eval(input_values).await?;
    Ok(output)
}
```

Each node's evaluation is async. If a node needs to load an image from disk, it can `.await` the file read without blocking other nodes from executing.

The graph executor can interleave node execution. While one node waits for I/O, another can compute.

## Combining Futures

You can run multiple futures concurrently:

```rust
use tokio::join;

async fn load_assets() -> Result<(Image, Font, Audio), Error> {
    let (image, font, audio) = join!(
        load_image("logo.png"),
        load_font("sans.ttf"),
        load_audio("beep.wav"),
    );

    Ok((image?, font?, audio?))
}
```

The `join!` macro runs all three futures concurrently and waits for all to complete. If you ran them sequentially:

```rust
let image = load_image("logo.png").await?;
let font = load_font("sans.ttf").await?;
let audio = load_audio("beep.wav").await?;
```

Total time would be the sum of all three. With `join!`, it's the maximum of the three.

For dynamic collections:

```rust
use futures::future::join_all;

let image_paths = vec!["img1.png", "img2.png", "img3.png"];
let futures = image_paths.into_iter().map(load_image);
let images = join_all(futures).await;
```

All images load concurrently.

## Error Handling in Async

The `?` operator works in async functions:

```rust
async fn process_document(path: &str) -> Result<Document, Error> {
    let data = read_file(path).await?;  // Propagate I/O errors
    let parsed = parse_json(&data)?;     // Propagate parse errors
    Ok(build_document(parsed))
}
```

Errors propagate the same way as synchronous code.

## Async Traits (The Rough Edge)

You can't write `async fn` in traits (yet, as of Rust 1.75):

```rust
trait DocumentLoader {
    async fn load(&self, path: &str) -> Result<Document, Error>;  // Error!
}
```

Workaround: use `async-trait` crate or return a boxed future:

```rust
use std::pin::Pin;
use std::future::Future;

trait DocumentLoader {
    fn load(&self, path: &str) -> Pin<Box<dyn Future<Output = Result<Document, Error>>>>;
}
```

Or with `async-trait`:

```rust
use async_trait::async_trait;

#[async_trait]
trait DocumentLoader {
    async fn load(&self, path: &str) -> Result<Document, Error>;
}

#[async_trait]
impl DocumentLoader for FileLoader {
    async fn load(&self, path: &str) -> Result<Document, Error> {
        // Implementation
    }
}
```

The macro expands `async fn` to the boxed future version.

Graphite uses this pattern for the executor's trait in `node-graph/interpreted-executor/src/lib.rs`.

## Pinning: The Part Everyone Skips

Some futures contain self-referential data (pointers to their own fields). These can't be moved in memory, or the pointers become invalid.

`Pin` ensures a value can't be moved:

```rust
let future = some_async_operation();
let pinned = Box::pin(future);
```

Once pinned, the future can't move. This is safe for self-referential structs.

You usually don't need to think about pinning unless you're implementing `Future` yourself. When using async/await, the compiler handles it.

But you'll see `Pin<Box<dyn Future<...>>>` in trait definitions. That's why.

## Spawning Tasks

You can spawn futures to run in the background:

```rust
tokio::spawn(async {
    loop {
        save_autosave().await;
        tokio::time::sleep(Duration::from_secs(60)).await;
    }
});
```

This spawns a task that autosaves every 60 seconds. It runs concurrently with your main code.

Tasks are like lightweight threads. They're multiplexed onto a thread pool by the executor.

## Channels: Async Communication

Channels let you send messages between tasks:

```rust
use tokio::sync::mpsc;

let (tx, mut rx) = mpsc::channel(100);

// Producer task
tokio::spawn(async move {
    for i in 0..10 {
        tx.send(i).await.unwrap();
    }
});

// Consumer task
tokio::spawn(async move {
    while let Some(value) = rx.recv().await {
        println!("Received: {}", value);
    }
});
```

The channel is async. `.send().await` pauses if the channel is full. `.recv().await` pauses if the channel is empty.

Graphite uses channels for communicating between the editor backend and the frontend. Look at `editor/src/messages/message.rs`.

## Async in WASM

In the browser, there's only one thread (usually). But async still works.

```rust
#[wasm_bindgen]
pub async fn load_document(path: String) -> Result<JsValue, JsValue> {
    let data = fetch_from_url(&path).await?;
    let document = parse_document(&data)?;
    Ok(serde_wasm_bindgen::to_value(&document)?)
}
```

The browser's event loop acts as the executor. When you `.await` a fetch, the browser handles it and resumes your code when data arrives.

Graphite's WASM build uses `wasm-bindgen-futures` to integrate Rust futures with browser promises.

## Blocking Code in Async

What if you need to call a blocking function (like `std::fs::read` on native, which blocks the thread)?

Don't do this:

```rust
async fn bad_load(path: &str) -> Result<Vec<u8>, io::Error> {
    std::fs::read(path)  // Blocks the thread!
}
```

This blocks the executor thread, preventing other tasks from running.

Instead, use `tokio::task::spawn_blocking`:

```rust
async fn good_load(path: &str) -> Result<Vec<u8>, io::Error> {
    let path = path.to_string();
    tokio::task::spawn_blocking(move || std::fs::read(path))
        .await
        .unwrap()
}
```

This runs the blocking operation on a separate thread pool designed for blocking I/O.

Or use async I/O:

```rust
async fn best_load(path: &str) -> Result<Vec<u8>, io::Error> {
    tokio::fs::read(path).await
}
```

`tokio::fs` uses non-blocking I/O under the hood.

## Your Task

Implement a document caching system that loads documents asynchronously and caches them:

```rust
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

pub struct DocumentCache {
    cache: Arc<RwLock<HashMap<String, Document>>>,
}

impl DocumentCache {
    pub fn new() -> Self {
        DocumentCache {
            cache: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub async fn get(&self, path: &str) -> Result<Document, Error> {
        // Check cache first
        {
            let cache = self.cache.read().await;
            if let Some(doc) = cache.get(path) {
                return Ok(doc.clone());
            }
        }

        // Not in cache, load it
        let doc = load_document(path).await?;

        // Store in cache
        {
            let mut cache = self.cache.write().await;
            cache.insert(path.to_string(), doc.clone());
        }

        Ok(doc)
    }

    pub async fn invalidate(&self, path: &str) {
        let mut cache = self.cache.write().await;
        cache.remove(path);
    }
}
```

The `RwLock` allows multiple readers or one writer, and it's async-aware. `.read().await` pauses if there's a writer. `.write().await` pauses if there are any readers or writers.

Extend this to:

1. Limit cache size (evict least recently used)
2. Preload multiple documents concurrently
3. Watch for file changes and invalidate cache

## Structured Concurrency

The `tokio::select!` macro lets you wait for multiple futures, taking whichever completes first:

```rust
use tokio::time::{sleep, Duration};

async fn load_with_timeout(path: &str) -> Result<Document, Error> {
    tokio::select! {
        result = load_document(path) => result,
        _ = sleep(Duration::from_secs(5)) => Err(Error::Timeout),
    }
}
```

If loading takes more than 5 seconds, return a timeout error.

You can also cancel operations:

```rust
use tokio::sync::oneshot;

let (cancel_tx, cancel_rx) = oneshot::channel();

let load_task = tokio::spawn(async move {
    tokio::select! {
        result = load_document(path) => result,
        _ = cancel_rx => Err(Error::Cancelled),
    }
});

// Later, if you want to cancel:
cancel_tx.send(()).unwrap();
```

## The Big Picture

```mermaid
graph TD
    A[async fn call] --> B[Returns Future]
    B --> C{.await?}
    C -->|Not Ready| D[Yield to Executor]
    C -->|Ready| E[Extract Value]

    D --> F[Executor Polls Other Futures]
    F --> G[I/O Event Completes]
    G --> H[Wake Future]
    H --> C

    E --> I[Continue Execution]

    J[Thread Pool] --> F
    K[Event Loop] --> F
```

When you `.await` a future:

1. Poll it to see if it's ready
2. If not, register a waker and yield to the executor
3. Executor runs other futures
4. When I/O completes, the waker is called
5. Executor polls the original future again
6. It's now ready, execution continues

No threads blocked. Work happens when data is ready.

## Async Performance

Async Rust is efficient because:

1. **No allocations per operation**: Futures are state machines, stored inline
2. **No context switching**: Tasks are scheduled cooperatively, not preemptively
3. **No runtime reflection**: The executor is generic, monomorphized for your specific futures

Compare to Python's asyncio:

```python
async def load_document(path):
    async with aiofiles.open(path) as f:
        data = await f.read()
    return parse(data)
```

Python's coroutines are objects allocated on the heap. The event loop uses dynamic dispatch. Async operations have runtime overhead.

Rust's futures compile to state machines that are often optimized to the point where the async overhead disappears entirely.

## When Not to Use Async

Async is for I/O-bound work. For CPU-bound work, use threads or Rayon (data parallelism):

```rust
use rayon::prelude::*;

fn process_images(images: Vec<Image>) -> Vec<ProcessedImage> {
    images.par_iter().map(|img| process_image(img)).collect()
}
```

This uses all CPU cores to process images in parallel. No async needed.

Graphite uses async for:
- File loading/saving
- Network requests (fonts, image imports)
- Document operations that might take time

And threads/Rayon for:
- Rendering (parallelizing pixel processing)
- Node graph compilation
- Image filters

Choose based on the bottleneck. I/O-bound? Async. CPU-bound? Threads or data parallelism.

## Async Graphite

Graphite's architecture:

- **Editor backend**: runs async operations (file I/O, graph execution)
- **Frontend**: sends messages to backend, receives updates
- **Node executor**: evaluates nodes asynchronously when they have async operations

Look at `editor/src/messages/portfolio/document/node_graph/node_graph_message_handler/mod.rs` for examples of async message handling.

The editor is a message-driven architecture. User actions generate messages, which are processed asynchronously, updating the document state.

Next: we'll explore FFI and WebAssembly, or how Graphite compiles the same Rust code to native binaries and runs it in the browser.

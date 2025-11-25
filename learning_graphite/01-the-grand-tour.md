
# Part 1: The Grand Tour & Your First Pixel

Welcome to the start of your journey into Rust and Graphite. Forget everything you think you know about programming for a moment. Rust is a different beast, but a friendly one. It's like a very strict, but very helpful, personal assistant who prevents you from making a mess.

The goal of this series is not just to teach you Rust, but to do so in the context of a real-world, ambitious project. We'll be exploring the Graphite codebase, understanding its architecture, and by the end, you'll be well-equipped to contribute to it.

## Setting Up Your Workshop

First things first, we need to get your development environment set up. This is the boring part, like setting up your tools before you start sculpting. But get it right once, and you're good to go.

The official Graphite contributor guide has the most up-to-date instructions. Here's a summary:

### Dependencies

You'll need to install a few things. If you already have them, make sure they're recent versions.

*   **Node.js:** The latest LTS version.
*   **Rust:** The latest stable release.
*   **Git:** Any recent version.

### Additional Tools

Graphite uses a few extra tools for development. You can install them with `cargo`, Rust's package manager (the equivalent of `pip` in Python).

```bash
cargo install cargo-watch
cargo install wasm-pack
cargo install -f wasm-bindgen-cli --version 0.2.82
```

### Get the Code

Clone the Graphite repository from GitHub:

```bash
git clone https://github.com/GraphiteEditor/Graphite.git
cd Graphite
```

### Running the Beast

To run the Graphite editor, you'll use `npm`, the Node.js package manager. This might seem odd for a Rust project, but Graphite's frontend is a web application.

From the root of the Graphite directory, run:

```bash
npm start
```

This will start a development server at `http://localhost:8080`. Open that URL in your browser, and you should see the Graphite editor. Any changes you make to the code will be automatically recompiled and reloaded.

## Your First Pixel: A "Hello, World!" for Graphics

Traditionally, the first program you write in a new language is "Hello, World!". In graphics, the equivalent is drawing a single pixel. We're not going to do that just yet, because it would involve diving deep into the rendering pipeline. Instead, we'll do the next best thing: we'll print a message to the console from within the Graphite editor's Rust code.

Find the file `editor/src/application.rs`. This file contains the main `Editor` struct, which is the top-level container for the application's state. Open it up, and find the `Editor::new()` function. This is the constructor for the `Editor` struct, and it's called once when the application starts.

Add the following line to the top of the `Editor::new()` function:

```rust
pub fn new() -> Self {
    println!("Hello from the depths of Graphite!");
    Self { dispatcher: Dispatcher::new() }
}
```

Now, if you run `npm start` and open your browser's developer console, you should see our message.

Let's break down what's happening here.

*   `fn new() -> Self`: This is the constructor for the `Editor` struct. `Self` is an alias for the type of the current `impl` block, which in this case is `Editor`.
*   `println!("Hello...")`: This is a macro that prints a line of text to the standard output. The `!` indicates that it's a macro, not a regular function.
*   `Self { dispatcher: Dispatcher::new() }`: This is how you create a new instance of a struct in Rust. It's similar to calling a class constructor in Python.

## The Big Picture: Graphite's Architecture

Graphite is not a monolithic application. It's a collection of smaller, independent libraries called "crates" that work together. This is a common pattern in Rust, and it helps to keep the code organized and maintainable.

Here's a simplified view of the main crates and how they relate to each other:

```mermaid
graph TD
    A[Frontend (TypeScript)] --> B(Editor Crate)
    B --> C(Node Graph Crate)
    B --> D(Graphene Crate)
    C --> D
```

*   **Frontend:** This is the user interface, written in TypeScript. It's what you see in your browser. It communicates with the Rust backend.
*   **Editor Crate:** This is the main "backend" crate for the editor. It orchestrates everything, handling user input, managing the document, and so on.
*   **Node Graph Crate:** This is the heart of Graphite's procedural engine. It's where the magic of non-destructive editing happens. We'll be spending a lot of time here.
*   **Graphene Crate:** This is the rendering engine. It takes the document from the editor and turns it into the image you see on the screen.

## Rust vs. Python: A Tale of Two Compilers

You're an experienced Python programmer, so you're used to writing code and running it immediately. Python is an "interpreted" language, which means that a program called the interpreter reads your code line by line and executes it.

Rust is a "compiled" language. When you run `npm start`, it's calling the Rust compiler (`rustc`) to translate your Rust code into machine code that the computer can understand directly. This is a bit like translating a book from English to French before anyone can read it.

The main advantage of compiling is speed. The compiled code is highly optimized for your specific computer, so it runs much faster than interpreted code. The downside is that you have to wait for the compilation to finish before you can run your code.

This compilation step is also where Rust's famous safety checks happen. The compiler is your strict but helpful assistant. It will analyze your code and refuse to compile it if it finds any potential bugs, like trying to use a variable that might be empty. This can be frustrating at first, but it saves you from a whole class of bugs that are common in other languages.

In the next part, we'll dive into the single most important feature of Rust: the ownership system. It's the key to understanding how Rust achieves its safety and performance.

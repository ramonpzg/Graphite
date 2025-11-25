# Learning Rust and Graphite: A 10-Part Series

Welcome to this comprehensive tutorial series that takes you from Rust novice to Graphite contributor. This series is designed for programmers who know Python well but are new to Rust, emphasizing practical, hands-on learning through the Graphite graphics engine codebase.

## Philosophy

This series is:

- **Hands-on**: You'll write code from the first part
- **Top-down**: Starting from what you want to build, working backward to fundamentals
- **Practical**: Using real Graphite code, not toy examples
- **Honest**: Acknowledging both good and questionable parts of the codebase
- **Terse**: No marketing fluff, just what you need to know

## Prerequisites

- Advanced Python programming experience
- Basic understanding of types and data structures
- Curiosity about systems programming
- Willingness to fight with the compiler (it's for your own good)

## The Series

### [Part 1: Types and Compilation](./part_01_types_and_compilation.md)

Start by building a real color manipulation node. Learn why Rust's type system isn't pedantic overhead but essential for performance and correctness. Understand memory layout, type aliases, and enums that actually carry data.

**Key concepts**: Static typing, memory representation, zero-cost abstractions, enums as sum types

### [Part 2: Ownership and the Node Graph](./part_02_ownership_and_the_node_graph.md)

Build a node graph execution engine that processes images without copying them. Discover why ownership prevents entire categories of bugs that plague C++ and require runtime checks in Python.

**Key concepts**: Ownership, borrowing, lifetimes, move semantics, the borrow checker

### [Part 3: Traits and Generic Nodes](./part_03_traits_and_generic_nodes.md)

Implement generic nodes that work with any type. Learn how traits provide the power of duck typing with compile-time verification, and why this enables zero-cost abstractions.

**Key concepts**: Traits, generics, associated types, trait bounds, monomorphization, trait objects

### [Part 4: Error Handling Without Exceptions](./part_04_error_handling_without_exceptions.md)

Build robust image loading and graph validation that can't fail silently. Understand why making errors explicit values instead of invisible control flow leads to more reliable software.

**Key concepts**: Result and Option types, the `?` operator, error propagation, pattern matching

### [Part 5: Macros and Code Generation](./part_05_macros_code_that_writes_code.md)

Understand how Graphite's `#[node]` macro turns a simple function into hundreds of lines of boilerplate. Learn when macros are appropriate and when they're overkill.

**Key concepts**: Declarative macros, procedural macros, derive macros, the `quote!` macro, code generation

### [Part 6: Async Without the Pain](./part_06_async_without_the_pain.md)

Implement document loading that doesn't block the UI. Learn how Rust's futures provide async programming with zero runtime overhead, unlike Python's asyncio.

**Key concepts**: async/await, futures, executors, async traits, channels, structured concurrency

### [Part 7: One Codebase, Two Worlds](./part_07_one_codebase_two_worlds.md)

Make your code run identically on desktop and in the browser. Understand how WebAssembly and conditional compilation let Graphite share 95% of its code between native and web.

**Key concepts**: WebAssembly, wasm-bindgen, FFI, conditional compilation, platform-specific code

### [Part 8: Making It Fast](./part_08_making_it_fast.md)

Optimize a Gaussian blur from 2 seconds to 80ms. Learn to profile, identify real bottlenecks (not imagined ones), and apply optimizations that matter.

**Key concepts**: Profiling, cache locality, SIMD, Rayon parallelism, branch prediction, the `unsafe` keyword

### [Part 9: Testing and Debugging](./part_09_testing_and_debugging.md)

Write comprehensive tests for the node graph system. Learn testing strategies that catch bugs before production and debugging techniques for when they slip through.

**Key concepts**: Unit tests, integration tests, property-based testing, fuzzing, debugging tools, logging

### [Part 10: Building Your Contribution](./part_10_building_your_contribution.md)

Build a Jupyter kernel for Graphite's node graph DSL. This capstone project combines everything you've learned into a real contribution to the Graphite project.

**Key concepts**: DSL parsing, Python FFI with PyO3, Jupyter protocol, caching, documentation, contributing to open source

## How to Use This Series

1. **Read linearly**: Parts build on each other. Don't skip ahead.
2. **Write the code**: Type out examples yourself. Muscle memory matters.
3. **Do the exercises**: The tasks at the end of each part are essential practice.
4. **Experiment**: Break things. See what errors the compiler gives. Learn from them.
5. **Read Graphite's code**: Cross-reference with the actual codebase frequently.

## Setting Up Your Environment

1. Install Rust:
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

2. Clone Graphite:
   ```bash
   git clone https://github.com/GraphiteEditor/Graphite.git
   cd Graphite
   ```

3. Build Graphite:
   ```bash
   cargo build
   ```

4. Run tests:
   ```bash
   cargo test
   ```

## Additional Resources

- [The Rust Book](https://doc.rust-lang.org/book/): Comprehensive Rust introduction
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/): Learning through examples
- [Graphite Documentation](https://graphite.rs/): Official Graphite docs
- [Graphite Discord](https://discord.graphite.rs/): Ask questions, get help
- [This Book's Repository](https://github.com/GraphiteEditor/Graphite): See the code in context

## Contributing

Found errors? Have suggestions? Want to add more parts? This tutorial series is open source. Submit PRs to improve it.

## About the Author

This series was created for programmers who want to contribute to Graphite but don't know Rust. It's written in the style of someone explaining to Feynman, Einstein, Ali Wong, Jimmy Carr, and Mrs. Maisel simultaneously: precise, clever, occasionally sarcastic, and never condescending.

## License

This tutorial series is licensed under the same terms as Graphite: Apache 2.0 or MIT, at your option.

---

Now stop reading and start building. The compiler awaits.

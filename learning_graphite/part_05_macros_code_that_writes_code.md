# Part 5: Macros and Code Generation (Or: Writing Code That Writes Code So You Don't Have To)

## Start at the End

You're implementing the `#[node]` macro that Graphite uses to turn a simple function into a full node implementation with all the boilerplate. By the end, you'll understand how Graphite reduces hundreds of lines of repetitive code to a single attribute, and why this is possible in Rust but not in most languages.

Here's what you write:

```rust
#[node_macro::node(category("Raster: Adjustments"))]
fn opacity(
    _input: (),
    #[default(ImageFrame::empty())] image: ImageFrame<Color>,
    #[range(0.0, 100.0)] factor: f32,
) -> ImageFrame<Color> {
    let factor = factor / 100.0;
    image.map_pixels(|c| Color {
        red: c.red,
        green: c.green,
        blue: c.blue,
        alpha: c.alpha * factor,
    })
}
```

Here's what the macro generates:

```rust
pub struct OpacityNode<ImageInput, FactorInput> {
    image: ImageInput,
    factor: FactorInput,
}

impl<'i, ImageInput, FactorInput> Node<'i, ()> for OpacityNode<ImageInput, FactorInput>
where
    ImageInput: Node<'i, (), Output = ImageFrame<Color>>,
    FactorInput: Node<'i, (), Output = f32>,
{
    type Output = ImageFrame<Color>;

    fn eval(&'i self, _input: ()) -> Self::Output {
        let image = self.image.eval(());
        let factor = self.factor.eval(());

        let factor = factor / 100.0;
        image.map_pixels(|c| Color {
            red: c.red,
            green: c.green,
            blue: c.blue,
            alpha: c.alpha * factor,
        })
    }
}

// Plus node registry entries, document node definitions, property panel code...
```

That's a lot of boilerplate you didn't have to write. And if you change the function signature, the macro regenerates everything.

## Two Kinds of Macros

Rust has two macro systems:

1. **Declarative macros** (`macro_rules!`): pattern matching on code
2. **Procedural macros** (proc macros): arbitrary code that transforms syntax trees

Declarative macros are like fancy find-and-replace. Procedural macros are full programs that manipulate code as data.

Graphite uses both. Declarative macros for simple repetitive patterns. Procedural macros for complex code generation like `#[node]` and `#[derive(DynAny)]`.

## Declarative Macros: Pattern Matching on Code

The `vec!` macro you've been using:

```rust
let v = vec![1, 2, 3];
```

is actually:

```rust
macro_rules! vec {
    ( $( $x:expr ),* ) => {
        {
            let mut temp_vec = Vec::new();
            $(
                temp_vec.push($x);
            )*
            temp_vec
        }
    };
}
```

This says: match a comma-separated list of expressions (`$( $x:expr ),*`), and for each one, generate code to push it into a vector.

Let's write a macro for creating nodes:

```rust
macro_rules! value_node {
    ($value:expr) => {
        CopiedNode($value)
    };
}

// Usage
let pi = value_node!(3.14159);
let name = value_node!("Graphite");
```

More useful: a macro for testing nodes:

```rust
macro_rules! assert_node_eval {
    ($node:expr, $input:expr => $expected:expr) => {
        assert_eq!($node.eval($input), $expected);
    };
}

// Usage
let double = |x: i32| x * 2;
assert_node_eval!(double, 5 => 10);
assert_node_eval!(double, -3 => -6);
```

This is clearer than repeating `assert_eq!(node.eval(input), expected)` dozens of times in tests.

Look at Graphite's `node-graph/nodes/gcore/src/lib.rs` for macros like:

```rust
macro_rules! concrete {
    ($t:ty) => {
        // Generates a concrete type representation
    };
}
```

This reduces boilerplate when registering node types.

## Procedural Macros: The Real Magic

Procedural macros are Rust programs that run at compile time. They receive code as input (as a syntax tree) and output transformed code.

Three kinds:

1. **Derive macros** (`#[derive(Debug)]`): generate trait implementations
2. **Attribute macros** (`#[node(...)]`): transform items (functions, structs, etc.)
3. **Function-like macros** (`sql!("SELECT * FROM users")`): look like function calls but expand at compile time

Graphite uses all three.

## Derive Macros: Automatic Trait Implementation

You've seen:

```rust
#[derive(Debug, Clone, Copy)]
pub struct Point {
    x: f32,
    y: f32,
}
```

The `#[derive(...)]` attribute generates implementations of `Debug`, `Clone`, and `Copy`.

Graphite has a custom derive macro for `DynAny`. Look at `libraries/dyn-any/derive/src/lib.rs`:

```rust
#[proc_macro_derive(DynAny)]
pub fn derive_dyn_any(input: TokenStream) -> TokenStream {
    // Parse input as a Rust item
    let input = parse_macro_input!(input as DeriveInput);

    // Generate the implementation
    let name = input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();

    let expanded = quote! {
        impl #impl_generics DynAny for #name #ty_generics #where_clause {
            fn as_any(&self) -> &dyn std::any::Any {
                self
            }

            fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
                self
            }
        }
    };

    TokenStream::from(expanded)
}
```

The `quote!` macro generates code. The `#name` and `#ty_generics` are variables that get substituted.

When you write:

```rust
#[derive(DynAny)]
pub struct Color {
    pub red: f32,
    pub green: f32,
    pub blue: f32,
    pub alpha: f32,
}
```

The derive macro generates:

```rust
impl DynAny for Color {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
```

## The #[node] Macro

This is Graphite's most complex macro. Look at `node-graph/node-macro/src/lib.rs`.

When you write:

```rust
#[node_macro::node(category("Math"))]
fn add(_input: (), a: f64, b: f64) -> f64 {
    a + b
}
```

The macro:

1. Parses the function signature
2. Extracts parameter types and names
3. Generates a struct with generic fields for each parameter
4. Generates the `Node` trait implementation
5. Generates node registry entries
6. Generates document node definitions
7. Generates property panel code

This is hundreds of lines of boilerplate you don't write.

The macro uses `syn` to parse the function and `quote` to generate code:

```rust
#[proc_macro_attribute]
pub fn node(attr: TokenStream, item: TokenStream) -> TokenStream {
    let attr = parse_macro_input!(attr as NodeAttributes);
    let func = parse_macro_input!(item as ItemFn);

    // Extract function details
    let fn_name = &func.sig.ident;
    let inputs = &func.sig.inputs;
    let output = &func.sig.output;

    // Generate struct
    let struct_name = format!("{}Node", to_pascal_case(&fn_name.to_string()));
    let struct_name = Ident::new(&struct_name, fn_name.span());

    // Generate generic parameters for inputs
    let input_generics = generate_input_generics(inputs);

    // Generate Node impl
    let node_impl = quote! {
        pub struct #struct_name<#(#input_generics),*> {
            // Fields for each input parameter
        }

        impl<'i, #(#input_generics),*> Node<'i, ()> for #struct_name<#(#input_generics),*>
        where
            // Trait bounds for each generic
        {
            type Output = /* return type */;

            fn eval(&'i self, input: ()) -> Self::Output {
                // Call the original function with evaluated inputs
            }
        }
    };

    TokenStream::from(node_impl)
}
```

The actual implementation is more complex (handling default values, parameter attributes, multiple input types, etc.), but the principle is the same: parse the input, generate code, output it.

## The `quote!` Macro

The `quote!` macro is how you generate code in proc macros. It's like a template engine for Rust code.

```rust
let name = Ident::new("MyStruct", Span::call_site());
let field_count = 3;

let generated = quote! {
    pub struct #name {
        field_count: usize,
    }

    impl #name {
        pub fn new() -> Self {
            #name {
                field_count: #field_count,
            }
        }
    }
};
```

The `#name` substitutes the identifier. The `#field_count` substitutes the value. You can also iterate:

```rust
let fields = vec![
    Ident::new("red", Span::call_site()),
    Ident::new("green", Span::call_site()),
    Ident::new("blue", Span::call_site()),
];

let generated = quote! {
    pub struct Color {
        #(pub #fields: f32),*
    }
};
```

This generates:

```rust
pub struct Color {
    pub red: f32,
    pub green: f32,
    pub blue: f32,
}
```

## Parsing with `syn`

The `syn` crate parses Rust code into syntax trees. Look at how Graphite uses it in `node-graph/node-macro/src/node.rs`:

```rust
let func = parse_macro_input!(item as ItemFn);

for param in func.sig.inputs.iter() {
    match param {
        FnArg::Typed(pat_type) => {
            // Extract parameter name and type
            let param_name = match &*pat_type.pat {
                Pat::Ident(pat_ident) => &pat_ident.ident,
                _ => panic!("Unsupported pattern"),
            };

            let param_type = &pat_type.ty;

            // Look for attributes like #[default(...)]
            for attr in &pat_type.attrs {
                if attr.path.is_ident("default") {
                    // Parse default value
                }
            }
        }
        _ => {}
    }
}
```

This walks the syntax tree, extracting the information needed to generate code.

## Why Not Just Use Python's Decorators?

Python has decorators that seem similar:

```python
@node
def opacity(image, factor):
    return apply_opacity(image, factor)
```

But Python decorators run at runtime. They wrap the function, adding overhead on every call. Rust macros run at compile time. The generated code is as if you'd written it by hand. Zero runtime cost.

Plus, Python decorators can't access the function's type annotations reliably (PEP 484 types are optional hints, not enforced). Rust macros work with the actual type system.

## Conditional Compilation

Rust macros can generate different code based on the target platform:

```rust
#[cfg(target_arch = "wasm32")]
fn render() {
    // WebAssembly-specific rendering
}

#[cfg(not(target_arch = "wasm32"))]
fn render() {
    // Native rendering
}
```

Graphite uses this to have different implementations for web and desktop. Look at `editor/src/messages/input_mapper/mod.rs`:

```rust
#[cfg(target_arch = "wasm32")]
use web_sys::window;

#[cfg(not(target_arch = "wasm32"))]
fn get_window() -> NativeWindow {
    // Desktop window handling
}
```

The `#[cfg(...)]` attribute is a macro that includes or excludes code at compile time based on configuration.

## The `construct_node!` Macro

Graphite has a macro for constructing nodes from proto-nodes. Look at `node-graph/interpreted-executor/src/lib.rs`:

```rust
macro_rules! construct_node {
    ($args:expr, $node_type:ty, [$($input_type:ty),*]) => {{
        // Parse construction arguments
        // Evaluate input nodes
        // Construct the node with evaluated inputs
    }};
}
```

This is used in node registration:

```rust
let node = construct_node!(args, graphene_core::raster::OpacityNode<_>, [f32]).await;
```

The macro generates code to:
1. Extract the input nodes from `args`
2. Evaluate them to get their values
3. Construct an `OpacityNode` with those values

Without the macro, you'd write this boilerplate for every node type.

## Your Task

Write a derive macro for automatic `Default` implementation with custom default values:

```rust
#[derive(DefaultWith)]
struct Config {
    #[default(100)]
    width: usize,

    #[default(100)]
    height: usize,

    #[default("Untitled".to_string())]
    name: String,
}
```

Should generate:

```rust
impl Default for Config {
    fn default() -> Self {
        Config {
            width: 100,
            height: 100,
            name: "Untitled".to_string(),
        }
    }
}
```

You'll need to:

1. Create a new crate (proc macros must be in a separate crate)
2. Parse the struct and its fields
3. Extract `#[default(...)]` attributes
4. Generate the `Default` implementation
5. Handle fields without defaults (use their type's `Default`)

The crate structure:

```
default-with/
├── Cargo.toml
└── src/
    └── lib.rs
```

`Cargo.toml`:

```toml
[package]
name = "default-with"
version = "0.1.0"
edition = "2021"

[lib]
proc-macro = true

[dependencies]
syn = { version = "2.0", features = ["full"] }
quote = "1.0"
proc-macro2 = "1.0"
```

`src/lib.rs`:

```rust
use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, DeriveInput, Data, Fields};

#[proc_macro_derive(DefaultWith, attributes(default))]
pub fn derive_default_with(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);

    // Your implementation here
    // Hint: walk the fields, check for #[default(...)] attributes,
    // generate field initializations

    TokenStream::from(quote! {
        // Generated code
    })
}
```

## The Macro Ecosystem

Graphite uses many macros from the ecosystem:

- `thiserror::Error`: generates `Error` trait implementations
- `serde::{Serialize, Deserialize}`: generates serialization code
- `specta::Type`: generates TypeScript type definitions
- `derivative::Derivative`: like `#[derive(...)]` but with more options

Each one is a proc macro generating boilerplate you'd otherwise write by hand.

## The Big Picture

```mermaid
graph TD
    A[Source Code with Macros] --> B[Macro Expansion]
    B --> C[Generated Code]
    C --> D[Type Checking]
    D --> E[Compilation]
    E --> F[Optimized Binary]

    G[Proc Macro Crate] --> B
    H[Declarative Macro] --> B

    B --> I[TokenStream Input]
    I --> J[Parse with syn]
    J --> K[Transform AST]
    K --> L[Generate with quote]
    L --> M[TokenStream Output]
```

Macros run before type checking. They generate Rust code, which is then compiled normally. The macro can't generate invalid code (it would fail type checking), but it can generate a lot of valid code very quickly.

## Macro Limitations

Macros are powerful but have limits:

1. **Compile times**: every macro invocation increases compile time
2. **Error messages**: errors in generated code can be confusing
3. **Debugging**: you can't step through macro-generated code easily
4. **Hygiene**: macros can accidentally capture variables from the surrounding scope

Graphite balances macro usage with manual implementations. The `#[node]` macro is worth it because it eliminates hundreds of lines of boilerplate per node. But not everything is a macro. Sometimes explicit code is clearer.

## When to Use Macros

Use macros when:

1. You're writing the same code pattern repeatedly
2. The pattern is complex enough that copy-paste is error-prone
3. The pattern needs to stay in sync with type definitions
4. You need compile-time code generation

Don't use macros when:

1. A function or trait would suffice
2. The pattern appears only once or twice
3. The macro would be more complex than the code it replaces
4. Debuggability matters more than conciseness

Graphite's `#[node]` macro is a good use case. Hundreds of nodes, each needing the same boilerplate, and any change to the pattern would require updating all of them manually.

Next: we'll explore async Rust, or how Graphite handles operations that take time (file I/O, network requests) without blocking the UI thread.

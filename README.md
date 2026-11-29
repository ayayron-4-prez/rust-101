# Rust 101
#Programming #Rust
- My journey of learning **Rust**.
- **Resources**:
	- [Trevor Sullivan on YouTube](https://www.youtube.com/@TrevorSullivan).
	- [Rustfinity](https://www.rustfinity.com/).
	- [CodeWars](https://www.codewars.com/).
	- [Coddy](https://coddy.tech/).

---
## Table of Contents
1. [Intro to Rust](#1-intro-to-rust)
2. [Algebraic Data Types](#2-algebraic-data-types)
3. [Conditionals and Loops](#3-conditionals-and-loops)
4. [Modules and Closures](#4-modules-and-closures)

. [Error Handling](#-error-handling)
. [Generics](#5-generics)
. [Traits](#) TODO: Start from std traits!
. [Cargo](#)
. [Linting](#)
. [Collections](#)
. [Testing](#)
. [Threading](#)
. [Lifetimes and Smart Pointers](#9)
. [Macros](#)

---
## 1. Intro to Rust
- Rust is a systems programming language focused on **safety, speed, and concurrency**. It achieves memory safety without a garbage collector through its "*ownership and borrowing model*."
- *"Everything in Rust is designed to blame you!"* The compiler enforces strict rules at compile time so you don't encounter undefined behavior or data races at runtime.
- Rust acts as a formal system that classifies expressions by their types, dictating how data can be manipulated, ensuring program safety, and linking computation directly to formal logic. It draws heavily from *Functional Programming*:
	FIXME: Add more for functions...
	- **Pure Functions & Immutability**: Variables and structures are immutable by default (`let x = 5;`). Mutations must be explicitly opted into with `mut`.
	- **First-Class & Higher-Order Functions**: Functions and closures can be assigned to variables, passed as arguments, and returned from other functions.
	- **Substructural Type System (Affine Types)**: Resources are used at most once. Transferring ownership (move semantics) statically invalidates the previous identifier.
	- **Ordered Regions (Lifetimes)**: The compiler tracks where a reference is born and where it dies to prevent dangling pointers.
	- **Trait-based Polymorphism**: Modeled after Haskell's Typeclasses.
- A Rust program will always start execution from a `main()` function.
```rust
fn main() {
	println! ( "Hello, World!" );
}
```
- We will discuss the `println!()` ... later in [Macros]#().

### 1.1. Basic Data Types
- Rust includes *Scalar Data Types* (single values) and *compound types* (multiple values), plus the standard library's *collections* (covered later in [...]).
- *Scalar types* include:
	- *Signed Integers* (`i8`..`i128`, `isize`): ...
	- *Unsigned Integers* (`u8`..`u128`, `usize`): ...
	- *Floating-point Numbers* (`f32` and `f64`): ...
	- *Booleans*
	- *Chars*: Single quotes, 4-byte unicode characters.
	- *Strings and String Slices*: ...

#### Example 1: Scalar Types and Strings.
```rust
let signed_val_positive: i8 = 25;
let signed_val_negative: i8 = -25;
let unsigned_val: u8 = 25;

let fx: f64 = 25.0; // Float.

let boolean: bool = false; // Boolean.

let letter: char = 'A'; // Char.
let slice: &str = "Name"; // String slice.
let owned: String = String::from( "Hello" ); // String.

let empty: () = (); // Unit type.
```

#### Example 2: Casting.
- ...
```rust
let fx: f64 = 25.0;
let float_to_int: i8 = fx as i8;
```

- *Compund types* include:
	- *Arrays*: Fixed size, homogeneous, stack-allocated collection of items.
	- *Vectors*: Dynamic size, homogeneous, heap-allocated collection of items.
****
#### Example 3: Compound Types.
```rust
let arr: [u8; 6] = [1, 2, 3, 4, 5, 6];
let slice = &arr[1..=4]; // Inclusive slice: [2, 3, 4, 5].

let vector: Vec<u8> = vec! [1, 2, 3, 4, 5, 6];
```

- We can iterate over arrays and vectors using loops, which we'll cover later.

### 1.2. Ownership, Move Semantics, and the Borrow Checker
> How does Rust's memory management differ from other languages?
> - **C**: Manual memory management (`malloc`/`free`). Fast, but error-prone (use-after-free, double-free).
> - **C++**: Manual + RAII + smart pointers. Powerful, but still allows dangling references.
> - **Java/Python**: Garbage Collector (GC). Safe, but introduces runtime pauses and overhead.
> - **Rust**: Deterministic, compile-time memory safety with zero garbage collection.

#### Example 1: Ownership, Move Semantics, and Cloning.
```rust
let s1 = String::from( "This has a value!" );

// Move semantics: Ownership transfers from `s1` to `s2`.
// `s1` is statically invalidated by the compiler and can't be used again.
let s2 = s1;
// println! ( "{:?}", s1 ); // Compile Error: Borrow of moved value `s1`.

// Deep copy: `.clone()` allocates new heap memory so both `s2` and `s4` own independent data.
let s4 = s2.clone();

println! ( "s2: {:?}, s4: {:?}", s2, s4 );
```

#### Example 2: The Borrow Checker (Immutable vs. Mutable Borrowing).
- At any given time, you can have either any number of immutable references (`&T`) or exactly one mutable reference (`&mut T`), never both simultaneously.
```rust
let mut text = String::from( "Hello" );

// Multiple immutable borrows are allowed simultaneously (read-only).
let r1 = &text;
let r2 = &text;

println! ( "Readers: {} and {}", r1, r2 );
// `r1` and `r2` are no longer used after this point.

// Now we can take one exclusive mutable borrow.
let r3 = &mut text;
r3.push_str(", Rust!");

println! ( "Writer: {}", r3 );
```

#### Example 3: ...
- Rust stores ... on the *Stack* and *Heap*, determined by the variables' data types.
```rust
// Stored purely on the stack (fixed, known size at compile time).
let x: i32 = 10;
let y: bool = true;

// `String` stores (ptr, len, cap) on the stack; "Hello" bytes live on the heap.
let s: String = String::from( "Hello" );

// `&str` string literal stores (ptr, len) on the stack; bytes live in binary read-only memory.
let s_lit: &'static str = "World";
```

---
## 2. Algebraic Data Types
- *Algebraic Data Types (ADTs)* are composite types built by combining simpler types via two algebraic operations:
	- *Product Types ("AND" types)*: Combines multiple values into one structure (e.g., *Tuples*, *Structs*).
	- *Sum Types ("OR" types):* Represents a value that can be one of several predefined variants at a time (e.g., *Enums*).

### 2.1. Product Types: Tuples & Structs
- ...

#### Example 1: Tuples
```rust
...
```

#### Example 2: Structs
```rust
...
```

### 2.2. Sum Types: Enums
- ...

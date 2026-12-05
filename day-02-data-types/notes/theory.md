# Day 02 – Data Types in Rust

## 1. Introduction

Data types define what kind of values a variable can store. Rust is a statically typed language, meaning every variable has a specific data type determined at compile time.

Rust supports several built-in data types.

## 2. Integer Types

Integer types are used to store whole numbers without decimal points.

- `i8`, `i16`, `i32`, `i64`, `i128`: Signed integers that can store negative, zero, and positive values.
- `u8`, `u16`, `u32`, `u64`, `u128`: Unsigned integers that can store zero and positive values only.

**Example:**

```rust
let age: i32 = 18;
let marks: u32 = 85;
let temperature: i32 = -5;
```

The default integer type in Rust is `i32` when the type is inferred.

## 3. Floating-Point Types

Floating-point types are used to store numbers with decimal points.

Rust provides two floating-point types:

- `f32`: 32-bit floating-point number.
- `f64`: 64-bit floating-point number.

The default floating-point type is `f64`.

**Example:**

```rust
let height: f32 = 5.6;
let pi: f64 = 3.141592;
let temperature: f64 = 36.5;
```

Floating-point numbers are approximations, so some decimal calculations may not produce perfectly exact results.

## 4. Boolean Type

The Boolean type (`bool`) represents logical values.

It has only two possible values:

- `true`
- `false`

**Example:**

```rust
let is_student: bool = true;
let is_working: bool = false;
let is_learning: bool = true;
```

Boolean values are commonly used in conditions and decision-making.

## 5. Character Type

Rust uses the `char` type to represent a single Unicode character.

- Characters are written using single quotation marks.
- Rust supports letters, symbols, and Unicode characters.

**Example:**

```rust
let letter: char = 'A';
let symbol: char = 'न';
let emoji: char = '🦀';
```

A Rust `char` occupies 4 bytes.

## 6. Key Takeaways

1. Rust is a statically typed language.
2. Integer types store whole numbers.
3. Floating-point types store decimal numbers.
4. Boolean types represent `true` or `false`.
5. Character types represent individual Unicode characters.

---

**Day 02 Progress:** Practised integers, floating-point numbers, and Boolean values. Character type introduced for the next practice session.
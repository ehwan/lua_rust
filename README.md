# lua_rust
[![crates.io](https://img.shields.io/crates/v/lua_ir.svg)](https://crates.io/crates/lua_ir)
[![docs.rs](https://docs.rs/lua_ir/badge.svg)](https://docs.rs/lua_ir)

lua syntax parser & runtime interpreter in Rust

 - LALR tables and depth-first backtracking with [RustyLR 5](https://github.com/ehwan/RustyLR)
 - syntax referenced from [lua 5.4 reference manual](https://www.lua.org/manual/5.4/manual.html)
 - ***Greatly in progress***
    - grammar fully implemented
    - std library barely implemented

## Cargo Features
 - `32bit`: use 32bit integer and float for `lua numeric` type

## Regenerating the parser

Cargo builds the checked-in Rust module. After editing the [Lua grammar](parser/src/parser.rustylr), regenerate it with `rustylr` 2.0.x for the `rusty_lr` 5.0.x runtime.

```sh
cargo install rustylr --version '~2.0.0'
rustylr parser/src/parser.rustylr parser/src/parser_expanded.rs
rustfmt --edition 2021 parser/src/parser_expanded.rs
cargo test --workspace
```

The grammar intentionally accepts a standalone call such as `f()` as both a statement and an expression. The REPL prefers the expression so it can print the return values. File parsing keeps only the statement interpretation.

## How to use

### As REPL interpreter
clone this repository and simply run
```
$ cargo run <source_file.lua>
```
or
```
$ cargo run
```
will start lua REPL. Note that this executable is not `cargo publish`ed.

### As Library
add [`lua_ir`](https://crates.io/crates/lua_ir) crate to your `Cargo.toml`
```toml
[dependencies]
lua_ir = "..."
```

```rust
let mut env = lua_ir::LuaEnv::new();

env.eval_chunk( b"var_hello = 'Hello'" )?;
env.eval_chunk( b"var_world = 'World'" )?;
env.eval_chunk( b"print( var_hello .. ', ' .. var_world .. '!' )" )?;
// Hello, World!

let hello_value = env.get_global( "var_hello" )?;
let world_value = env.get_global( "var_world" )?;
env.set_global( "var_hello", 10.into() )?;
```



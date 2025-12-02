# Context

We need to communicate with callbacks, where the callbacks themselves
are free functions with C-ABI `extern "C" fn free_func(args)`.

## Closures

Basically registers another closure, that is called, when the
raw c callback is fired. The pro's: We can use objects within scopes - and not global state.

```sh
cargo run --bin closures
```

## With methods

The same is possible with methods, as long as the members of
the object in question are interrior mutable, e.g. via `Arc<Mutex<T>>`

```sh
cargo run --bin closures
```

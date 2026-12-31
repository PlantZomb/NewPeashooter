# New Peashooter

A Peashooter (Plants vs. Zombies) moveset plugin for Super Smash Bros. Ultimate, on Mario's costume slots (c65 and c82-c89).

I'm rewriting my Peashooter moveset by hand. Some early parts were written with help from Claude, and I'm replacing them as I go. Help is welcome!

## What's in here

- `src/normals.rs` - jab, tilts, dash attack
- `src/aerials.rs` - aerials
- `src/smashes.rs` - smash attacks
- `src/specials.rs` - specials (only neutral special so far)
- `src/lib.rs` - sets up the plugin and the costume slots

## Building

You need [cargo-skyline](https://github.com/jam1garner/cargo-skyline) installed.

```
cargo skyline build --release
```

The plugin ends up in `target/aarch64-skyline-switch/release/libnew_peashooter.nro`.

## Helping out

Open an issue if you find a bug or have an idea, or send a pull request.

# Compatibility

What callers can rely on across releases.

## Versioning

Releases follow Semantic Versioning. Before 1.0.0, a minor release may break a
covered surface, and its changelog entry says so with **Breaking:**; a patch
release never breaks one. From 1.0.0, only a major release breaks a surface,
after a minor release has deprecated what it removes: the old form keeps working
and warns, naming its replacement and the release that removes it. A security
fix may break a surface in a patch release, and its changelog entry names the
old and the new behavior.

## What Is Covered

- The public API: each item the crate root exports, with its signature and the
  behavior its docs describe.
- The Cargo features, and what each enables.
- The command line's flags, output, exit codes, and diagnostic prefixes.
- The behavior the reference describes.

## What Is Not Covered

- The wording of error messages.
- The wording of a diagnostic after its prefix.
- Release candidates (`X.Y.Z-rc.N`).
- An item the docs hide with `#[doc(hidden)]`.

## Rust Versions

The minimum supported Rust version is 1.85, the `rust-version` in `Cargo.toml`.
A minor release may raise the minimum supported Rust version, and its changelog
entry names the new one.

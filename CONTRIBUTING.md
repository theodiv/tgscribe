# Contributing to TGScribe

This document defines the standards, workflow, and expectations for all
submissions.

## Code of Conduct

Every participant follows the [code of conduct](CODE_OF_CONDUCT.md).

## Code Layout

Each domain holds one responsibility: `parse`, `lower`, `fit`, `encode`. Each
builds on `model`, which imports no domain. `conversion` wires them together,
and no domain imports it.

## Development Setup

Work from a clone of the repository, since the package on crates.io holds the
sources alone, without the tests:

```bash
cargo install --locked just@1.60.0
just setup
```

`just setup` installs the toolchain `rust-toolchain.toml` pins, which every
command below runs on, and each tool the justfile pins, through `cargo install`,
which puts it in Cargo's own folder of programs, on `PATH` through rustup's
setup. It checks two tools that Cargo cannot build, so each goes on `PATH`
first: shellcheck 0.12.0, which `just scripts` runs, from
[its release](https://github.com/koalaman/shellcheck/releases/tag/v0.12.0),
which holds an archive for each system, and `jq` which the scripts that read the
crate's version run, from [its releases](https://github.com/jqlang/jq/releases).

## Toolchain

`rust-toolchain.toml` pins the toolchain and its components, and the justfile
pins each tool the gates run, which `just setup` installs and CI reads; `just`
itself is pinned in the setup above and in `ci.yml`. A pin moves only through a
Dependabot pull request or a `chore`. The lints live in `[workspace.lints]` of
`Cargo.toml`, the formatter's settings in `rustfmt.toml`, and the supply-chain
policy in `deny.toml`.

## Quality Gates

Every gate must pass in CI; before opening a pull request, run them all:

```bash
just check
```

It runs the gates in turn, prints each gate's command before running it, and
stops at the first gate that fails. Named gates run alone, as in
`just lint tests`; the gates are `format`, `lint`, `docs`, `tests`, `coverage`,
`dependencies`, `workflows`, `scripts`, `msrv`, `package`, `semver`, and
`just --list` shows what each checks. A recipe's lines are its commands, which
`just --dry-run <recipe>` prints as they would run, so they also run by hand,
without `just`.

The tests require 90% line coverage, which `just coverage` holds with
`--fail-under-lines 90`, and `just fix` applies the fixes that format and lint
offer.

## Testing Standards

- A unit test must sit at the end of the module it tests, in
  `#[cfg(test)] mod tests`, and an integration test must join a target in
  `tests/` that `Cargo.toml` lists.
- Every bug fix must add a regression test that fails on the unfixed code.
- Tests must assert outcomes, such as outputs, exit codes, or lines of standard
  error, not that an internal call happened.
- A test of the output must pass it through its checker in `tests/oracle/`.
- Tests must not reach the network beyond `127.0.0.1`, read real credentials, or
  write outside a temporary folder they create.
- A new or changed snapshot must be read before it is accepted.

## Pull Request Process

1. Fork the repository, and create a branch from `main` named
   `<type>/<short-kebab-summary>`.
2. Keep each pull request to one change, with its tests and its documentation.
3. Run every gate: `just check`.
4. Open the pull request from its template: state the why in its description,
   and mark each item of its checklist once it holds.

Each change callers see adds an entry under `[Unreleased]` in the
[changelog](CHANGELOG.md), in the pull request that makes it.

Report a security defect as the [security policy](SECURITY.md) describes, never
in a public issue or pull request.

## Commit Convention

Each pull request lands as one squash merge, so its title becomes the commit's
subject on `main`, and must follow
[Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/):

```text
<type>(<scope>)[!]: <summary>
```

- Types: `feat`, `fix`, `perf`, `refactor`, `docs`, `test`, `ci`, `chore`.
- Scopes, optional, and none for a `ci` title: `markdown`, `html`, `text`,
  `formatting`, `links`, `output`, `split`, `diagnostics`, `api`, `cli`,
  `python`.
- The summary must be imperative and lowercase, with no trailing period.
- A title must hold at most 68 characters, `<type>(<scope>)` and `!` included,
  and no issue link; `Closes #N` goes on its own line in the description, where
  the pull request resolves that issue.
- A breaking change adds `!` after the scope, and its description states what
  callers must change in a `**Breaking:**` line.

CI refuses a title with a type or scope not listed here, an uppercase summary, a
trailing period, or more than 68 characters; `scripts/check-title.sh "<title>"`
runs the same check before a pull request opens.

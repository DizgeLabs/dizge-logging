# AGENTS.md

A Rust library that writes the logs of a service as JSON, one line for each entry.

## Layout

- `src/`: the library; `docs/development/how-it-works.md` says what each file does and why
- `tests/unit/`: tests of the library inside the test process
- `tests/integration/`: programs that run as their own process, and calls that must not compile
- `examples/`: one small program for each feature
- `docs/`: one page for each thing a user wants to do

## Commands

- `task check`: lint and unit tests, before every commit
- `task test`: every test
- `task test:unit -- <name>`: one test

## Rules

- Every value enters a record through `Fields::insert`, because it is masked there.
- A change in behavior comes with a test that fails without it.
- Everything a test needs is in `tests/`.
- A change in behavior also changes the page in `docs/` that describes it, in the same commit.
- A change that a user of the library notices gets a line in `CHANGELOG.md`, in the same commit. It says
  what is different for them, not what was done in the code. Until the release, it stands under
  `## [Unreleased]` at the top.
- Write documentation for someone who has never seen this library. Explain a term where it first
  appears, and leave it out if the reader does not need it.
- Run an example before you paste its output.
- Examples are about a service that stores and resizes images.
- A push to `main` with a new `version` in `Cargo.toml` publishes that version, and nobody can take it
  back. Change the version only when you are asked for a release. In the same commit, `## [Unreleased]`
  becomes the version and the date, and `Cargo.lock` has the new version too.
- Start commit messages with `feat:`, `fix:`, `docs:` or `test:`, and end them with
  `Assisted By: Dizge`.

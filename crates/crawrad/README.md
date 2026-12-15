# crawrad

The command line of [CrawRAD](https://www.isaquepinheiro.com.br/crawrad), the
visual IDE for Rust. It looks after the **notes**: documentation that lives in
Markdown files beside the code instead of in long `///` blocks inside it. You do
not need the IDE to use it.

```text
cargo install crawrad
```

## What a note is

An item in the source carries only an anchor:

```rust
use crawrad_note::note;

#[note("sum")]
pub fn sum(a: i32, b: i32) -> i32 {
    a + b
}
```

Its documentation sits in `.crawrad/notes/sum.md`, beside `Cargo.toml`. At
compile time the [`crawrad-note`](https://crates.io/crates/crawrad-note) macro
reads that file and turns it into rustdoc, doctests included.

## The commands

Run them in the crate folder, the one with `Cargo.toml`, or give its path at
the end.

| command | what it does |
|---|---|
| `crawrad note new sum` | writes `.crawrad/notes/sum.md` with the front matter filled in and prints the anchor to put on the item. `--internal` writes a working note that never becomes rustdoc; `--title` sets the title |
| `crawrad note --check` | finds orphan notes, anchors without a note, kind mismatches and stale signatures, without compiling anything. Exit code 1 on a problem, for CI |
| `crawrad note --missing` | lists public items with no documentation |
| `crawrad note --links` | also runs `cargo doc` and maps broken intra-doc links to their notes |
| `crawrad note extract` | turns existing `///` comments into notes and leaves anchors in their place |
| `crawrad note inline` | the reverse: puts the notes back as `///` and removes the anchors |
| `crawrad lint` | runs `cargo clippy`, which obeys the package's `[lints]` table, lists each finding and counts them by lint. `--check` exits 1 when anything was found, for CI |

For an existing crate with pre-existing findings, `crawrad lint --update-baseline` records them in `lint-baseline.json` (keyed by file, lint and message, not line number). When `lint-baseline.json` is present, `crawrad lint` and `crawrad lint --check` report and fail only on new findings.

### Team lint rules

A `crawrad-rules.toml` file next to `Cargo.toml` adds structural rules (`macro`, `call`, `method`, `type`, `use`) checked directly on the Rust syntax tree:

```toml
[[rule]]
id = "team::no_println"
level = "warn"
message = "use the logger, not println!"
macro = "println"
paths = ["src/**"]
except = ["src/bin/**"]
```

### External analyzers

The same `crawrad-rules.toml` can also run external tools that report in SARIF 2.1.0:

```toml
[[analyzer]]
name = "company"                       # the tool part of each finding's lint: company::<ruleId>
command = ["company-lint", "--sarif"]  # argv; run in the crate folder
output = "target/company.sarif"        # optional: read this file after the run; without it, stdout is the SARIF
```

An analyzer is a command the repository asks to run — the same trust `cargo clippy` already needs, since it runs the project's build scripts.

A first note, from nothing:

```text
cargo add crawrad-note
crawrad note new sum --title "Sum"
```

Then put `#[crawrad_note::note("sum")]` on `sum`, replace the `TODO` lines in
the note, and run `cargo doc --open`.

## The family

| crate | what it is |
|---|---|
| [`crawrad`](https://crates.io/crates/crawrad) | this command |
| [`crawrad-note`](https://crates.io/crates/crawrad-note) | the `#[note("id")]` macro: notes become rustdoc |
| [`crawrad-note-format`](https://crates.io/crates/crawrad-note-format) | the note file format, for tools and editor plugins of your own |

The IDE, its source and its roadmap are at
<https://github.com/ModernRustWorks/crawrad>.

## Licence

MIT or Apache-2.0, at your option.

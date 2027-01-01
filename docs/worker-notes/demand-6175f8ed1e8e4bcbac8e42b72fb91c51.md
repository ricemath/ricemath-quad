This attempt fixes the reported static typing and append-pattern findings in the C number-forms generator.
I will preserve generated signatures and behavior, and reuse the existing parsed header types.
I will run focused generator, lint, and C number-form checks; the full gate is reserved for the factory.
Reused the parser Function type under TYPE_CHECKING, checked the optional regex match, and replaced consecutive appends with extend. Pyright and refurb pass; Ruff requested parentheses around the joined string, now fixed. Focused C tests are running.
Pyright reports zero errors and warnings; Refurb, Ruff check/format, and generator freshness pass. All 38 C number-form tests pass via focused Cargo targets after mw-test failed on an unrelated Python path argument. Repository lint standard check passes; checking Rust format and Clippy next.

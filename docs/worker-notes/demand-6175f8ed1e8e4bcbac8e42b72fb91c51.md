This attempt fixes the reported static typing and append-pattern findings in the C number-forms generator.
I will preserve generated signatures and behavior, and reuse the existing parsed header types.
I will run focused generator, lint, and C number-form checks; the full gate is reserved for the factory.
Reused the parser Function type under TYPE_CHECKING, checked the optional regex match, and replaced consecutive appends with extend. Pyright and refurb pass; Ruff requested parentheses around the joined string, now fixed. Focused C tests are running.

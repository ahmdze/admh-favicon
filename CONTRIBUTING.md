# Contributing

Everyone is welcome. The flow is the classic one:

1. **Fork** this repository.
2. **Open an issue first** for big changes, so we agree on direction
   before you write code. Small fixes can go straight to a PR.
3. Work on a branch in your fork, keep the **tests green**
   (`cargo test`), and add a test for every fix.
4. Open a **pull request**. Ahmed and Muse review every PR together;
   merging is Ahmed's final word.
5. Once merged, you are a listed contributor. Thank you.

## Adding a language

Locale files are simple: one file per language with the same keys as
English, checked for parity automatically. Copy the English file,
translate the values, and open a PR — that is the whole job.

## Ground rules

- No new external libraries without an issue agreeing to it first.
- Offline by default: nothing phones home.
- Be kind. See CODE_OF_CONDUCT.md.

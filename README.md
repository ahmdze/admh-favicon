<!-- Logo/banner (ADMH identity) lands here before launch, design approved separately. -->
<!-- Badges go live with the first release, two rows:
     release · downloads · stars · discussions
     platforms · Rust · offline zero telemetry · languages en/ar RTL · MIT -->
<!-- Hero screenshot/GIF of the tool running lands here with the first working build. -->

<div align="center">

# admh-favicon

**One image in. Every favicon your site needs out — and proof the live site serves them.**

[العربية](README.ar.md) · [Changelog](CHANGELOG.md) · [Contributing](CONTRIBUTING.md)

[Download](https://github.com/ahmdze/admh-favicon/releases/latest) ·
[Install](#install) · [What's inside](#whats-inside) ·
[Commands](#command-reference) · [Security](#security-and-privacy) ·
[Community](#community-and-whats-next)

</div>

> **Official downloads only.** The only official source is
> [github.com/ahmdze/admh-favicon/releases](https://github.com/ahmdze/admh-favicon/releases),
> verified against `SHA256SUMS.txt` in every release.

<details>
<summary><b>Table of contents</b></summary>

- [The lying 200](#the-lying-200)
- [Why this tool](#why-this-tool)
- [Install](#install)
- [What's inside](#whats-inside)
- [Command reference](#command-reference)
- [Security and privacy](#security-and-privacy)
- [FAQ](#faq)
- [Community and what's next](#community-and-whats-next)
- [For developers](#for-developers)
- [About](#about)
- [License](#license)

</details>

## The lying 200

Your site can return `200 OK` for `/favicon.ico` while serving an HTML page
instead of an icon — search engines then show a grey globe, and nobody
notices. admh-favicon was born fixing exactly that, four sites in a row.

It does two things in one small Rust binary:

- **`generate`** — from one source image, produce every icon file a modern
  site needs, plus the exact HTML tags to paste.
- **`check`** — audit a live site and name what is missing or wrong, by
  reading the actual bytes, not just the status code.

```bash
admh-favicon generate logo.png --out ./icons
admh-favicon check https://example.com
```

<!-- Real output samples land here with the first working build. -->

## Why this tool

<p align="center"><b>2</b> commands · <b>6</b> icon files + manifest ·
<b>2</b> languages · <b>0</b> telemetry · <b>1</b> binary</p>

<table>
<tr>
<td width="33%" valign="top"><b>Real ICO, not a renamed PNG</b><br>A true multi-size <code>favicon.ico</code> (16/32/48) that browsers and search engines accept as an icon, never an HTML page in disguise.</td>
<td width="33%" valign="top"><b>Honest audit</b><br><code>check</code> reads magic bytes, content types, and actual dimensions, and names every missing or lying file.</td>
<td width="33%" valign="top"><b>Offline and private</b><br><code>generate</code> never touches the network. Your logo never leaves your machine. Zero telemetry, zero accounts.</td>
</tr>
<tr>
<td width="33%" valign="top"><b>English + Arabic RTL</b><br>Full Arabic interface with mirrored RTL layout, one locale file per language, so adding a language is one new file.</td>
<td width="33%" valign="top"><b>One small binary</b><br>Windows, Linux, and macOS downloads from the first release. No runtime, no installer maze.</td>
<td width="33%" valign="top"><b>Scriptable</b><br><code>--json</code> output and clean exit codes, ready for CI checks that fail the build when an icon goes missing.</td>
</tr>
</table>

## Install

With Cargo:

```bash
cargo install admh-favicon
```

Or grab a direct download from the
[latest release](https://github.com/ahmdze/admh-favicon/releases/latest).
Every release ships `SHA256SUMS.txt` to verify your download.

| Platform | File | Size |
| :--- | :--- | ---: |
| Windows x64 | `admh-favicon-x86_64-pc-windows-msvc.zip` | at release |
| Linux x64 | `admh-favicon-x86_64-unknown-linux-gnu.tar.gz` | at release |
| macOS Apple Silicon | `admh-favicon-aarch64-apple-darwin.tar.gz` | at release |
| macOS Intel | `admh-favicon-x86_64-apple-darwin.tar.gz` | at release |

Verify integrity after downloading:

```powershell
# Windows (PowerShell)
Get-FileHash .\admh-favicon-x86_64-pc-windows-msvc.zip -Algorithm SHA256
```

```sh
# Linux / macOS
sha256sum -c SHA256SUMS.txt --ignore-missing
```

The first release is **v0.1.0**: complete and usable, with the command
interface still allowed to learn from its first users. 1.0.0 comes when
the flags and JSON output are frozen by real use.

### SmartScreen warnings

Windows binaries are not code-signed yet, so SmartScreen may show an
"Unknown publisher" warning. Confirm the download is genuine by checking
its SHA-256 hash against `SHA256SUMS.txt` on the release page; the full
source is open in this repository under the MIT license.

## What's inside

### `generate` outputs

| File | Size | Purpose |
| :--- | :--- | :--- |
| `favicon.ico` | 16/32/48 | The classic icon browsers and search engines ask for |
| `favicon-16x16.png` | 16×16 | Browser tab |
| `favicon-32x32.png` | 32×32 | Browser tab, retina |
| `apple-touch-icon.png` | 180×180 | iOS home screen |
| `icon-192.png` | 192×192 | Android / PWA manifest |
| `icon-512.png` | 512×512 | PWA splash and install |
| `site.webmanifest` | — | Manifest referencing the icons above |

Plus the exact `<link>` tags to paste into your `<head>`, printed ready
to copy.

### `check` audits

| # | Check | Catches |
| :--- | :--- | :--- |
| 1 | `/favicon.ico` is a real ICO | The lying 200: HTML served as an icon |
| 2 | Declared icon links resolve | Tags pointing at files that do not exist |
| 3 | Content types are images | `text/html` or wrong MIME on an icon URL |
| 4 | Declared sizes match bytes | `sizes="32x32"` on a 16×16 file |
| 5 | `apple-touch-icon` present | Missing or wrong-size iOS icon |
| 6 | Manifest icons exist | PWA manifest referencing missing files |

Every failure is named, with the URL and what was actually served.

## Command reference

```text
admh-favicon generate <INPUT> [--out DIR] [--lang en|ar] [--json]
admh-favicon check <URL> [--lang en|ar] [--json] [--timeout SECS]
admh-favicon --help
admh-favicon --version
```

| Option | Default | What it does |
| :--- | :--- | :--- |
| `--out DIR` | `./icons` | Where `generate` writes the icon set |
| `--lang en\|ar` | `en` | Interface language; Arabic is full RTL |
| `--json` | off | Machine-readable output for scripts and CI |
| `--timeout SECS` | `10` | Per-request timeout for `check` |

Exit codes: `0` success / all checks pass · `1` check found problems ·
`2` usage, input, or network error.

## Security and privacy

- **`generate` is fully offline.** It reads your image and writes icons.
  Nothing is uploaded, ever.
- **`check` asks only for what it audits:** the homepage, `/favicon.ico`,
  and the icon URLs the page itself declares. No accounts, no tracking,
  no telemetry in either command.
- **Memory safety:** the core compiles with `#![forbid(unsafe_code)]`.
- Found a vulnerability? See [SECURITY.md](SECURITY.md) — please report
  privately, not in a public issue.

<!-- Benchmarks land here after the first build: reproducible method,
     generate/check timings, and binary size. No numbers before measuring. -->

## FAQ

**Does it upload my logo anywhere?** No. `generate` runs fully offline.

**Which source image works best?** A square PNG or JPEG, 512×512 or larger.

**Why does `check` need the network?** It audits the live site, so it
fetches the homepage and its declared icons — nothing else.

**Windows warned me about the download. Is it safe?** Verify the SHA-256
hash against `SHA256SUMS.txt` on the official release page; see
[SmartScreen warnings](#smartscreen-warnings).

**Can I add my language?** Yes — one locale file, see
[Contributing](CONTRIBUTING.md).

## Community and what's next

- **Questions and ideas:** [GitHub Discussions](https://github.com/ahmdze/admh-favicon/discussions)
- **Bugs and requests:** [Open an issue](https://github.com/ahmdze/admh-favicon/issues/new/choose)
- **Support the tool:** star the repository, share it with a site owner
  whose icon is a grey globe, or translate it into your language.
- **Roadmap:** January 2027 in four weekly batches — `generate`, then
  `check`, then full locales and a Windows trial, then the v0.1.0 release.
  Changes are recorded in [CHANGELOG.md](CHANGELOG.md).

Contributions are open to everyone: fork the repo, open an issue first for
big changes, keep the tests green, and send a pull request. We review every
PR together before merging. Details in [CONTRIBUTING.md](CONTRIBUTING.md).

<!-- Contributors wall and star history land here once there are
     contributors and stars worth showing. -->

## For developers

The core is a library, separate from the CLI shell, so other surfaces can
be added later as thin layers over the same engine without a rewrite.

```mermaid
flowchart LR
    CLI["admh-favicon CLI<br/>generate · check"] --> Core
    subgraph Core["core library (forbid unsafe_code)"]
        G["generate<br/>ICO + PNG set + manifest"]
        C["check<br/>live audit, byte-level"]
        L["locales<br/>en · ar RTL"]
    end
```

```text
admh-favicon/
├── src/
│   ├── main.rs        CLI shell: arguments, exit codes
│   ├── lib.rs         Core library entry
│   ├── generate.rs    Icon set generation
│   ├── check.rs       Live site audit
│   └── locales/       en.json · ar.json
└── tests/             Fixture sites and images
```

Requires stable Rust. No Node.js or npm needed.

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

## About

Tool #1 of the **36-language challenge**: one small, useful, open-source tool
in a different programming language every month, January 2027 – December
2029, ending with a language of our own, ADMHM. Built by Ahmed Zeyad
with Muse.

## License

[MIT](LICENSE)

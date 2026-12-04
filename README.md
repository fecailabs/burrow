# burrow

```
 _
| |__  _   _ _ __ _ __ _____      __
| '_ \| | | | '__| '__/ _ \ \ /\ / /
| |_) | |_| | |  | | | (_) \ V  V /
|_.__/ \__,_|_|  |_|  \___/ \_/\_/

        github.com/fecailabs
```

burrow is a fast, recursive web content and endpoint fuzzer. It probes a target with a
wordlist, matches and filters responses by status, size, words, lines or regex, calibrates
away wildcard responses, and recurses into every directory it discovers — mapping the
reachable surface of a web application in one pass. Written in Rust, it ships as a single
static binary and runs keyless with a built-in wordlist.

## Installation

Requires Rust 1.85 or newer.

```bash
git clone https://github.com/fecailabs/burrow
cd burrow
cargo build --release
```

The binary is written to `target/release/burrow`.

## Usage

Discover content with the built-in wordlist:

```bash
burrow https://example.com
```

Fuzz an explicit position with the `FUZZ` keyword:

```bash
burrow https://example.com/FUZZ -u https://example.com/api/FUZZ
```

Recurse into discovered directories, four levels deep:

```bash
burrow https://example.com -r --depth 4
```

Append extensions and keep only interesting codes:

```bash
burrow https://example.com -x php,bak,old --match-codes 200,403
```

Hide a noisy response by size, with a custom wordlist and rate limit:

```bash
burrow https://example.com -w words.txt --filter-size 1234 --rate 200
```

Fuzz a POST body and write results as JSON (`FUZZ` is substituted in the URL, method,
headers, cookie and body alike):

```bash
burrow https://example.com/login -m POST -d 'user=admin&pass=FUZZ' -H 'Content-Type: application/x-www-form-urlencoded' --json -o hits.json
```

Use several wordlists with named keywords (clusterbomb tries every combination, pitchfork
walks them in parallel):

```bash
burrow https://example.com/login -m POST -d 'user=FUZZ&pass=FUZ2Z' -w users.txt:FUZZ -w passwords.txt:FUZ2Z --mode clusterbomb
```

Route through an intercepting proxy and write a Markdown report:

```bash
burrow https://example.com --proxy http://127.0.0.1:8080 -k --md -o report.md
```

## Options

| Option | Description |
|--------|-------------|
| `URL...`, `-u <URL>` | One or more targets; `FUZZ` marks the fuzz position, otherwise the word is appended as a path. When `FUZZ` appears only in the method, headers, cookie or body, the URL is left fixed |
| `-w <FILE[:KEYWORD]>` | Wordlist, repeatable; bind it to a keyword such as `FUZ2Z` (default keyword: `FUZZ`, default list: built-in) |
| `--mode <MODE>` | Multi-wordlist strategy: `clusterbomb` (every combination) or `pitchfork` (parallel) |
| `-x <LIST>` | Comma-separated extensions to append (e.g. `php,bak`) |
| `-t <N>` | Concurrent requests (default: 40) |
| `-m <METHOD>` | HTTP method (default: GET) |
| `-H <HEADER>` | Custom header `Key: Value`, repeatable |
| `-b <COOKIE>` | Cookie header |
| `-d <BODY>` | Request body |
| `-a <UA>` | User-Agent (default: burrow) |
| `--timeout <SECS>` | Per-request timeout (default: 10) |
| `--retries <N>` | Retries on network error (default: 2) |
| `--rate <RPS>` | Requests per second, 0 for unlimited (default: 0) |
| `--match-codes <LIST>` | Status codes to show; ranges and `all` allowed |
| `--filter-codes <LIST>` | Status codes to hide |
| `--match-size` / `--filter-size <LIST>` | Response size in bytes |
| `--match-words` / `--filter-words <LIST>` | Response word count |
| `--match-lines` / `--filter-lines <LIST>` | Response line count |
| `--match-regex` / `--filter-regex <RE>` | Regex against the response body |
| `-r`, `--recurse` | Recurse into discovered directories |
| `--extract-links` | Parse href/src links and robots.txt rules from responses and scan same-origin paths |
| `--depth <N>` | Maximum recursion depth (default: 4) |
| `-L`, `--follow` | Follow redirects |
| `-k`, `--insecure` | Skip TLS certificate verification |
| `--proxy <URL>` | Route requests through an HTTP or SOCKS proxy |
| `--no-calibrate` | Disable wildcard auto-calibration (also off automatically when fuzzing only the body/headers) |
| `-o <FILE>` | Write output to a file |
| `--json` | Write results as JSON |
| `--csv` | Write results as CSV |
| `--md` | Write results as a Markdown table |
| `--no-color` | Disable coloured output |
| `-q` | Suppress the banner and progress |

## Matching and calibration

When no matcher is given, burrow shows responses with status `200, 204, 301, 302, 307, 308,
401, 403, 405, 500`. Any matcher you set replaces that default; filters then remove responses
from what the matchers kept. Matchers and filters accept exact values, ranges such as
`301-399`, and `all`.

Before scanning a directory, burrow requests a few random paths and records their responses.
Any later response that matches one of those fingerprints is treated as a wildcard and
dropped, so catch-all pages do not bury the real hits. Disable this with `--no-calibrate`.

## Legal notice

burrow is intended for authorised security testing, bug bounty programs and educational use
only. Fuzz only hosts you own or are explicitly permitted to assess.

## License

MIT. See [LICENSE](LICENSE).

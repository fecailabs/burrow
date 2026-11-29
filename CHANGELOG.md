# Changelog

All notable changes to this project are documented in this file. The format is based on
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and this project adheres to
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0]

### Added
- Wordlist-driven web content and endpoint fuzzing with a built-in wordlist and the `FUZZ`
  keyword for explicit fuzz positions.
- Concurrent requests with configurable methods, headers, cookies, body, rate limit,
  timeout and retries.
- Matchers and filters on status, size, words, lines and response-body regex, with ranges
  and `all` supported.
- Recursive discovery into found directories with configurable depth.
- Wildcard auto-calibration that drops catch-all responses.
- Extension expansion, plain and JSON output, coloured terminal output and multiple targets.

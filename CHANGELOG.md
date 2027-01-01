# Changelog

All notable changes to admh-favicon are documented here.
The format follows [Keep a Changelog](https://keepachangelog.com/),
and versions follow semantic versioning.

## [Unreleased]

### Added
- Project scaffold: README (English + Arabic), contributing guide,
  security policy, issue and PR templates. No code yet — January 2027.
- Week 1 batch (January 2027): core library separate from the CLI shell
  with `#![forbid(unsafe_code)]`, and the `generate` command — from one
  PNG or JPEG source it writes a real multi-size `favicon.ico`
  (16/32/48), PNG icons at 16/32/180/192/512, `site.webmanifest`, and
  ready-to-paste HTML tags. Fully offline, `--json` output, exit codes
  0/2, English and Arabic interface with matching locale keys guarded
  by a parity test. The `check` command arrives in the week 2 batch;
  calling it now explains that and exits 2.

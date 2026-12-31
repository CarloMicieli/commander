# Contributing

Thanks for your interest in contributing to this project! The following guidelines will help you get started and ensure a smooth collaboration.

## Code of Conduct

Please read and follow the project's Code of Conduct: see [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md).

## How to File Issues

- Search existing issues before opening a new one.
- Use clear titles and provide a reproducible description with steps, expected vs actual behavior, and environment details.
- For feature requests, explain the use case and possible approaches.

> Use the GitHub templates when opening issues: Bug reports and Feature requests are available under `.github/ISSUE_TEMPLATE/`.

## Branching & PRs

- Create a topic branch from `main` named `feat/brief-description` or `fix/brief-description`.
- Keep changes focused and small; one logical change per PR.
- Include tests or screenshots where applicable.

> Use the repository Pull Request template at `.github/PULL_REQUEST_TEMPLATE.md`. Start your PR title with a Conventional Commit-style summary (e.g. `feat(ui): add model details panel`).

## Commit Messages

This project follows Conventional Commits. Commit messages should follow the format:

```
<type>(<scope>): <subject>

<body>

(BREAKING CHANGE: )<footer>
```

Common types: `feat`, `fix`, `docs`, `style`, `refactor`, `perf`, `test`, `build`, `ci`, `chore`.

A few examples:

- `feat(ui): add model details panel`
- `fix: correct date parsing in exporter`
- `docs: update contributing guide`

Enable the hook that checks commit messages, once per clone:

```bash
git config core.hooksPath .githooks
```

## Code Style & Tests

- Read [AGENTS.md](AGENTS.md) for the architecture, the constraints and the checks that every change must pass.
- Run `cargo fmt` for Rust code.
- Add or update tests for new features or bug fixes.

## Reviewing & Merging

- PRs should include a description of what changed and why.
- Maintain a respectful tone in reviews; reference the Code of Conduct when necessary.
- Maintainers may squash, rebase, or request changes before merging.

## Releasing

Maintainers publish new versions as described in [docs/releasing.md](docs/releasing.md).

## Thank You

We appreciate your contributions. If you need help getting started, open an issue labeled `good first issue` or ask in the project's communication channels.

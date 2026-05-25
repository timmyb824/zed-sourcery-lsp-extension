# zed-sourcery-lsp-extension

Sourcery language server extension for Zed.

## Requirements

- `sourcery` CLI installed and on PATH: `pip install sourcery` or `uv tool install sourcery`
- A Sourcery account token or login with `sourcery login` in your terminal.

## Setup

Tthe token env var is only needed if for some reason you can't or don't want to use the login flow (e.g. a CI environment or a machine where you want to avoid an interactive login).

Set your token in your environment or Zed settings:

```json
"env": {
  "SOURCERY_TOKEN": "your-token-here"
}
```

## Installing

Open Zed, command palette → `zed: extensions` → Install Dev Extension → point at this repo. If you want to update the extension, uninstall and then reinstall it.

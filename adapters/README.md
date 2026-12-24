# Native Domain-Filter Adapters (macOS, Linux, Windows)

These scripts provide **explicit, opt-in, 100% reversible** domain-level blocking generated directly from `focusforge-cli export-hosts <policy.json>` or the Desktop dashboard's **Export** tab.

They do **not** run silently, do **not** install kernel drivers, and always create a timestamped backup before touching the system hosts file.

## Generate a snippet

```bash
cargo run --manifest-path engine/focus-rules/Cargo.toml --bin focusforge-cli -- init-policy policy.json
cargo run --manifest-path engine/focus-rules/Cargo.toml --bin focusforge-cli -- export-hosts policy.json > focusforge-hosts.txt
```

## macOS & Linux

```bash
sudo bash adapters/unix/focusforge-hosts.sh apply focusforge-hosts.txt
bash adapters/unix/focusforge-hosts.sh status
sudo bash adapters/unix/focusforge-hosts.sh remove
```

## Windows (Run PowerShell as Administrator)

```powershell
.\adapters\windows\focusforge-hosts.ps1 -Action apply -SnippetPath .\focusforge-hosts.txt
.\adapters\windows\focusforge-hosts.ps1 -Action status
.\adapters\windows\focusforge-hosts.ps1 -Action remove
```

> **Tip:** Domain-level filtering cannot distinguish `instagram.com/reels/` from `instagram.com/direct/`. Use the FOCUSFORGE browser extension for fine-grained Instagram & YouTube path filtering so DMs, Stories, and regular videos keep working.

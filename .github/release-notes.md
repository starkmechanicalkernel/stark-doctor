**Stark Doctor** — one command that checks a Mac or Linux computer and explains, in plain English, what to fix. By [StarkMK](https://starkmk.com).

### Install (macOS and Linux)

```sh
curl -fsSL https://raw.githubusercontent.com/starkmechanicalkernel/stark-doctor/main/install.sh | sh
```

Then run `stark-doctor`. Use `--problems` to see only what needs fixing, `--json` for tickets and scripts, `--quick` to skip the update check.

Every download is listed with its SHA-256 checksum in `SHA256SUMS.txt`; the installer checks it for you.

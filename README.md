# Stark Doctor

> **Stark Doctor is now part of [Stark OBD](https://github.com/starkmechanicalkernel/stark-obd).**
> The same health check runs with `stark-obd check` (or `stark-obd doctor`), and as the Health tab in its live dashboard. It now covers Windows too.
> This repository is archived and no longer updated. Install Stark OBD instead:
>
> ```sh
> curl -fsSL https://raw.githubusercontent.com/starkmechanicalkernel/stark-obd/main/install.sh | sh
> ```

**One command that checks a computer and explains what to fix — in plain English.**

```
$ stark-doctor

Stark Doctor  office-mac · ada

Security
  ✓ Disk encryption (FileVault)    On. A lost or stolen Mac cannot be read.
  ✓ Firewall                       On.

Storage
  ! Free disk space                9.1 GB free of 228 GB (4%)
    → Delete or move large files, empty the bin, and clear old downloads.
  ! Backup (Time Machine)          No Time Machine backup is set up.
    → Set up Time Machine with an external disk or network drive.

Updates
  ! macOS and app updates          2 update(s) waiting: macOS Tahoe 26.7.4; Safari
    → System Settings → General → Software Update → Update Now.

Needs attention: 1 problem(s), 2 warning(s).  9 ok · 2 warnings · 1 problems
```

For IT people and helpdesks: instead of a long back-and-forth, ask the user to run `stark-doctor` and send you the result. For yourself: a quick health check after setting up a new machine or before a trip.

- **macOS and Linux** (Debian, Ubuntu, Fedora, RHEL, Arch and others).
- **Read-only.** It looks, it never changes anything.
- **Private.** Nothing is sent anywhere. The only network use is a plain connection test to 1.1.1.1/8.8.8.8 and a DNS lookup of example.com.
- **One small program,** no dependencies, no admin rights needed (some checks show more with `sudo`).

Made by [Stark Mechanical Kernel (StarkMK)](https://starkmk.com). Free and open source under the Apache License 2.0; see [Credit and licence](#credit-and-licence).

## Install

```sh
curl -fsSL https://raw.githubusercontent.com/starkmechanicalkernel/stark-doctor/main/install.sh | sh
```

This downloads the latest [release](https://github.com/starkmechanicalkernel/stark-doctor/releases) for your computer, checks its SHA-256 checksum and installs `stark-doctor` into `~/.local/bin`.

<details><summary>Build it yourself</summary>

```sh
git clone https://github.com/starkmechanicalkernel/stark-doctor.git
cd stark-doctor && cargo build --release    # target/release/stark-doctor
```
</details>

## Use

| Command | What it does |
|---|---|
| `stark-doctor` | Full check |
| `stark-doctor --problems` | Only warnings and problems |
| `stark-doctor --quick` | Skip the update check (that one can take a minute) |
| `stark-doctor --json` | Machine-readable report, for tickets, scripts and monitoring |
| `stark-doctor --no-color` | Plain text, for pasting into an email |

**Exit codes:** `0` healthy, `1` warnings, `2` problems. That makes it easy to use in scripts and monitoring:

```sh
stark-doctor --quick --json > report.json || echo "Something needs attention"
```

## What it checks

| Area | macOS | Linux |
|---|---|---|
| **System** | macOS version, model, memory, MDM enrolment | Distribution, kernel, CPU cores, clock sync |
| **Security** | FileVault, firewall, Gatekeeper, System Integrity Protection | Firewall (ufw, firewalld, nftables), disk encryption (LUKS), SSH password and root login |
| **Storage** | Free disk space, Time Machine backup | Free disk space |
| **Updates** | Waiting macOS and app updates | Waiting packages (apt, dnf, pacman) and security updates, restart needed |
| **Network** | Internet connection, name lookup (DNS) | Internet connection, name lookup (DNS) |
| **Accounts** | Admin accounts, automatic login | Accounts with sudo |
| **Health** | Battery condition and capacity, time since restart | Memory, CPU load, failed services, time since restart |

Every warning and problem comes with a one-line fix. The JSON report has a stable `id` per check (for example `security.filevault`), so you can track results over time.

## Credit and licence

Stark Doctor is free and open source under the **[Apache License 2.0](LICENSE)**.
Copyright © 2026 Stark Mechanical Kernel (StarkMK).

You may use it, change it and ship it, also commercially. In return, **you must credit StarkMK**: keep the [`NOTICE`](NOTICE) file and the copyright lines with every copy you share, changed or not, and say so in files you change (Apache License 2.0, section 4). If you build it into your own product or helpdesk, we ask you to show "Stark Doctor by StarkMK — https://starkmk.com" in its about or credits screen.

Questions, bugs and ideas: open an issue on [GitHub](https://github.com/starkmechanicalkernel/stark-doctor/issues) or write through [starkmk.com/contact](https://starkmk.com/contact/).

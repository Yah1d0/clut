# clut

A Rust CLI toolkit for inspecting the file system. Currently ships one command:
`sfl` — a tree-style file listing with platform-aware columns.

> **Status: alpha.** `sfl` works end-to-end (listing, recursion, sorting,
> coloring, symlinks, platform-specific columns). Filtering is partial —
> only `type:` is implemented. `gpr` (find/grep/head/tail) exists as a module
> but is not wired to the CLI yet.

> [!WARNING]
> Work on this repository is ongoing
> please note that there are still many issues to be resolved and information needed for debugging.

---

## Why

Everyone uses derived utilities like `ls`.
Most `ls` alternatives optimize for beauty. `sfl` optimizes for **metadata**:
on Unix it can show inode, uid, gid, blocks, block size; on Windows it shows
file attributes (readonly, hidden, system, archive). One binary, platform-specific
columns, same tree output.

I personally use clut instead of `ls`!

---

## Install

```bash
git clone https://github.com/Yah1d0/clut
cd clut
cargo build --release
# binary: target/release/clut
```

During development:

```bash
cargo run -- sfl .
```

---

## Usage

### sfl

Get help:

```bash
$ clut sfl --help
```

Usage:

```bash
clut sfl [PATH] [OPTIONS]
```

| Flag                | Short    | Description                             | Default                          |
| ------------------- | -------- | --------------------------------------- | -------------------------------- |
| `PATH`              |          | Directory to list                       | `.`                              |
| `--all`             | `-a`     | Show hidden entries                     | false                            |
| `--columns`         | `-c`     | Comma-separated column list             | `file-name,entry-type,file-size` |
| `--sort-by`         | `-s`     | Sort key (column name)                  | first column                     |
| `--reverse`         | `-r`     | Reverse sort order                      | false                            |
| `--recursive`       | `-R`     | Recurse into subdirectories             | false                            |
| `--depth`           | `-d`     | Max depth (implies recursion up to N)   | 1                                |
| `--filter`          | `-f`     | Filter pattern (`type:f` / `type:d`)    | none                             |
| `--inverted_filter` | `-F`     | Invert filter (parsed, not yet applied) | false                            |

### Columns

**Common:**

- `file-name`
- `entry-type`
- `file-size`
- `create-time`
- `access-time`
- `modify-time`

**Unix only:**

- `permissions` — rwxrwxrwx
- `user-id` — uid
- `group-id` — gid
- `device-id` — dev
- `device-type` — rdev
- `links-count` — nlink
- `blocks`
- `block-size` — blksize
- `inode`

**Windows only:**

- `file-attributes` — R / H / S / A

---

## Examples

Basic listing:

```text
$ clut sfl .
File name          Entry type  File size
Desktop            directory   8.19KB
┊┄┄ My_projects    directory   0B
┊┄┄ Мій_проєкт     directory   0B
╰┄┄ projects.lnk   file        825B
```

Recursive with depth limit:

```bash
$ clut sfl C:\Users\me -R --depth 2
```

Largest files first:

```bash
$ clut sfl . -R --sort-by file-size -r
```

Unix: permissions and inode:

```bash
$ clut sfl /tmp -c file-name,permissions,inode
```

Filter only directories:

```bash
$ clut sfl . --filter type:dir
```

---

## Architecture

Layered so each concern is testable independently:

```bash
src/
├── sfl/
│   ├── args.rs       # clap CLI args
│   ├── fs/           # DirEntry → EntryInfo
│   ├── model/        # EntryInfo, EntryType, Column
│   ├── platform/     # unix.rs / win.rs via traits
│   ├── process/      # filter + sort
│   ├── render/       # formatting, tree prefixes, colors
│   └── tree/         # recursion orchestration
└── main.rs
```

Platform abstraction via `PlatformExt` / `PlatformTypeExt` traits, selected at
compile time with `#[cfg(unix)]` / `#[cfg(windows)]`.

---

## Known limitations

- `--filter` supports only `type:` (`file` / `dir`)
- `--inverted_filter` is parsed but not applied
- `--depth 0` panics (usize underflow — `max_depth - 1`)
- `gpr` module (find/grep/head/tail) is not wired to CLI
- No integration tests (unit tests cover `format_file_size` and `format_datetime`)

---

## License

Apache-2.0

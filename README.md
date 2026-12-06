<div align="center">
  <h2> TUI manager for YubiKey </h2>
</div>

## 📸 Demo

![]("https://github.com/user-attachments/assets/0a40dbd6-2b99-4f59-babd-ea78b128f041")

## 💡 Prerequisites

- A Linux based OS

## 🚀 Installation

### 📥 Binary release

You can download the pre-built **static** binaries from the release page [release page](https://github.com/pythops/yubitui/releases)

### ⚒️ Build from source

Make sure you have those libraries installed in your system first:

```
libudev-dev
libpcsclite-dev
```

Then run those commands:

```shell
git clone https://github.com/pythops/yubitui
cd yubitui
cargo build --release
```

This will produce an executable file at `target/release/yubitui` that you can copy to a directory in your `$PATH`.

## 🪄 Usage

```
$ yubitui
```

## 🤝 Contributing

- Strict No LLM.
- Only submit a pull request after having a prior issue or discussion where it is agreed on.
- Keep PRs small and focused.

## ⚖️ License

GPLv3

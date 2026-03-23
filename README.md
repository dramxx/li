# li

Large model files scattered across your drives, duplicated across multiple AI tools?

`li` creates and tracks symlinks — put your files in one place and let everything else just see them.

---

## Installation

### From source

```bash
cargo install --path .
```

Requires Rust. On Windows, either run as Administrator or enable **Developer Mode** in `Settings → System → For developers` — Windows requires elevated permissions to create symlinks.

### Windows installer

```powershell
.\install.ps1
```

---

## Usage

### Link a folder into another

```
li D:\AI\models\llms C:\Users\you\AppData\Local\ollama\models
```

Every file inside `llms\` will appear as if it lives in Ollama's models folder. The files don't move — only pointers are created. Run the same command again pointing at LM Studio, Jan, or any other tool and they'll all see the same files.

### Link a single file

```
li D:\AI\models\mistral-7b.gguf C:\Users\you\AppData\Local\lmstudio\models
```

### See what's linked

```
li list
```

```
[1]  D:\AI\models\llms\mistral-7b.gguf
         → C:\Users\you\AppData\Local\ollama\models\mistral-7b.gguf  ✓
[2]  D:\AI\models\llms\mistral-7b.gguf
         → C:\Users\you\AppData\Local\lmstudio\models\mistral-7b.gguf  ✓
[3]  D:\AI\models\llms\phi-3-mini.gguf
         → C:\Users\you\AppData\Local\ollama\models\phi-3-mini.gguf  ✓
```

### Remove a link

```
li remove 2
```

```
Remove symlink C:\Users\you\AppData\Local\lmstudio\models\mistral-7b.gguf? [y/N]
```

Removes the symlink from the filesystem and from tracking. The original file is never touched.

### Help

```
li
```

---

## License

MIT

```

```

# Matrix Poem Rain · 矩阵诗雨

Matrix-style green digital rain screensaver with falling Chinese poetry, written in Rust for Omarchy (Wayland).

黑客帝国风格的绿色字符雨屏保，融入随机下落的中国古诗。用 Rust 编写，运行在 Omarchy（Wayland）上。

## Effect · 效果

- Borderless fullscreen window with a black background and falling green characters.
- Bright leading head and a fading trail for every column. Each column has its own speed, trail length, and refresh point.
- Random characters include half-width katakana, digits, symbols, and common Chinese characters.
- About one in seven columns shows a random Chinese poem line in a brighter jade color. Poem columns fall slower, keep their text fixed, and change to a new poem when the line finishes.
- 52 classic Chinese poem lines are built in, such as “床前明月光” and “海上生明月”.
- Any key press, mouse click, or mouse movement exits the screensaver. Input is ignored for the first 0.8 seconds, so the launch gesture does not close it.

## Build · 构建

```bash
cargo build --release
```

The binary is `target/release/matrix-poem-rain`.

## Run · 运行

```bash
./target/release/matrix-poem-rain
```

Test it in a window without covering the desktop:

```bash
./target/release/matrix-poem-rain --windowed --duration 5
```

## Options · 参数

| Option | Description |
| --- | --- |
| `--windowed` | Run in a 960x600 window instead of fullscreen |
| `--duration <SECS>` | Exit automatically after the given number of seconds |
| `--fps <N>` | Frame rate (default: 30) |
| `--font <PATH>` | Use a specific font file |
| `-h`, `--help` | Show help |

## Details · 说明

- Rendering: `winit` (Wayland window) + `softbuffer` (CPU framebuffer) + `ab_glyph` (font glyphs).
- Font: the system monospace font from `fc-match monospace`, with fallbacks. The font must contain Chinese glyphs for the poems and Chinese characters to show.
- Character set: katakana, digits, symbols, and common Chinese characters, filtered by what the font contains.
- If the font has no Chinese glyphs, the program still runs as plain Matrix rain.

## Use as the Omarchy screensaver · 设为 Omarchy 默认屏保

The Omarchy idle service and the menu's Screensaver item both call `omarchy-launch-screensaver` through `bash -lc`. Define a shell function with that name in `~/.bashrc`, above the interactive-only `return`, so non-interactive login shells see it:

```bash
omarchy-launch-screensaver() {
  local saver="$HOME/Projects/matrix-poem-rain/target/release/matrix-poem-rain"
  local args=()
  local arg
  for arg in "$@"; do
    [[ "$arg" == "force" ]] && continue
    args+=("$arg")
  done
  command "$saver" "${args[@]}"
}
```

Then idle timeout and the menu's Screensaver item use this program. The idle timeout is `idle.screensaver` in `~/.config/omarchy/shell.json` (in seconds; default 150).

The stock Omarchy screensaver binary is at `/usr/share/omarchy/bin/omarchy-launch-screensaver`, which comes before `~/.local/bin` in `PATH`, so a wrapper script in `~/.local/bin` does not replace it.

## License · 许可

MIT

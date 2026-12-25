# Fontasmagoria

Render a single line of up to 256 character calls to a PNG. Each TOML document defines its own alphabet: a character is a call to a local drawing function, not a code point. The same number can mean completely different things in two files.

## Examples

**[Hello](examples/hello.toml)** uses the same function for both `L`s. One argument changes the length of the bottom stroke.

![HELLO in navy letters with an orange exclamation mark on a cream background](examples/hello.png)

**[Orbits](examples/orbits.toml)** calls one function six times, varying each planet’s color and size and the position of its moon.

![Six colorful planets with small ivory moons at different points along their orbits](examples/orbits.png)

**[Tiles](examples/tiles.toml)** cuts curved notches into rectangles by painting circles in the background color.

![Three groups of notched tiles and pairs of beads in teal, red, gold, and black](examples/tiles.png)

## Usage

To regenerate the previews, run these commands from the project root:

```sh
cargo run -- examples/hello.toml examples/hello.png
cargo run -- examples/orbits.toml examples/orbits.png
cargo run -- examples/tiles.toml examples/tiles.png
```

The Rust API is `fontasmagoria::draw_to_png(input_path, output_path)`. The loader compiles every function into typed drawing instructions and resolves parameter names to argument slots once per document. There is no native code generation, JIT, font lookup, or execution of embedded Rust. The renderer paints the pixels itself; `png` encodes them.

## A document

```toml
height = 12
scale = 8
padding = 2
palette = [0xfff4df, 0x17214a, 0xff542a]
text = [[0, 1, 5], [1], [0, 2, 3]]

[[functions]]
width = 12
params = ["color", "radius"]
body = """
ink color
circle 6 6 radius
"""

[[functions]]
width = 4
body = ""
```

This draws a large navy disc, a gap, and a small orange disc. The first number of each call is the **zero-based position** of a `[[functions]]` entry. The remaining numbers bind to `params` in order. `[1]` calls the second function with no arguments. An empty body advances the cursor without painting; there is no reserved space character.

## Drawing language

Write one command per line. Operands are decimal integers or parameter names. A `#` after whitespace starts a comment.

| Command | Effect |
| --- | --- |
| `ink index` | Choose a palette entry for subsequent commands. |
| `rect x y width height` | Fill a rectangle from its upper-left corner. |
| `circle x y radius` | Fill a disc centered at `(x, y)`. |
| `line x1 y1 x2 y2 thickness` | Draw a segment with round ends. |

- Each call starts at the top left of its own `width` × `height` cell. Right is positive X, down is positive Y. Painting is clipped to the cell. Cells follow one another left to right.
- `palette` holds RGB colors (`0xRRGGBB`). Index `0` is the paper; `1` is the initial ink for **each** call. Use `ink 0` to cut holes in a shape.
- `width`, `height`, and `scale` are integers from 1 to 255. `scale` is pixels per drawing unit. Optional `padding` adds 0–255 units around the entire line. The output is capped at 16,777,216 pixels.
- Arguments and numeric operands range from 0 to 65535. Parameter names start with an ASCII letter and may contain letters, digits, and underscores. Omit `params` for a zero-argument function.

# pixel-toggler-matrix

Small library for painting to a matrix, e.g. LED

> [!NOTE]
> This is a learning project to get more familiar with Rust, embedded programming in AI agents.
> Use on your own risk.

## Overview

- `no_std`, no heap allocation and no dependencies
- The matrix size is fixed at compile time, the color type is generic
- Horizontal and arbitrary lines, bitmap tiles and nested clipping regions
- Text output for terminals

## Example

```rust
use pixel_toggler_matrix::{Matrix, Rect, Style};

let mut matrix = Matrix::<8, 8, bool>::default();

matrix.render(false, |renderer| {
    renderer.line((0, 0), (7, 7), true);
    renderer.region(Rect::new((0, 0), 4, 4), |renderer| {
        renderer.hline((0, 2), 8, true); // clipped after 4 pixels
    });
});

print!("{}", matrix.display(Style::SIMPLE));
```

More examples are in `examples/`, run them with `cargo run --example <name>`.

## API

| Type | Purpose |
|---|---|
| `Matrix` | Pixel buffer; `render` clears it and draws a new frame |
| `Renderer` | Drawing methods: `hline`, `line`, `hline_blt`, `bitblt`, `bitblt_transparent`, `region` |
| `Point`, `Rect` | Positions and areas; a tuple `(x, y)` works as a `Point` |
| `BitmapTilesView` | Borrowed bitmap consisting of equally sized tiles |
| `Style`, `Text` | Text output via `matrix.display(style)` |

Positions may lie outside the matrix, drawing is clipped.
Run `cargo doc --open` for the full documentation.

## License

Apache-2.0, see the file `LICENSE`.


use pixel_toggler_matrix::{Matrix, Style};

fn main() {
    let mut matrix = Matrix::<8, 8, bool>::default();

    matrix.render(false, |renderer| {
        renderer.hline((1, 6), 6, true);
        renderer.line((0, 0), (6, 6), true);
        renderer.line((6, 1), (6, 6), true);
    });

    print!("{}", matrix.display(Style::PRETTY));
}

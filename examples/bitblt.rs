use pixel_toggler_matrix::{BitmapTilesView, Matrix, Style};

const X: bool = true;
const O: bool = false;

fn main() {
    let mut matrix = Matrix::<8, 8, bool>::default();

    // Define a smiley pattern with 6x6 pixels
    let smily = [
        [O, X, X, X, X, O],
        [X, O, O, O, O, X],
        [X, X, O, O, X, X],
        [X, O, O, O, O, X],
        [X, O, X, X, O, X],
        [O, X, X, X, X, O],
    ];
    let bitmap = BitmapTilesView::from_rows(1, &smily);

    matrix.render(false, |renderer| {
        renderer.bitblt((1, 1), 0, bitmap);
    });

    print!("{}", matrix.display(Style::PRETTY));
}

use pixel_toggler_matrix::string_matrix::prelude::*;

fn main() {
    let mut matrix = StringMatrix::<8, 8, 4, bool>::new();

    matrix.render(false, |renderer| {
        renderer.hline(1, 6, 6, true);
        renderer.line(0, 0, 6, 6, true);
        renderer.line(6, 1, 6, 6, true);
    });

    print!("{}", matrix.build_string(&PRETTY_CONFIG));
}

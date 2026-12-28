use mini_ui::matrix::Matrix;
use mini_ui::string_matrix::{PRETTY_CONFIG, StringMatrix};

fn main() {
    let mut matrix = StringMatrix::<8, 8, 4, bool>::new();

    matrix.render(|renderer| {
        renderer.hline(1, 6, 6, true);
        renderer.line(0, 0, 6, 6, true);
        renderer.line(6, 1, 6, 6, true);
    });

    print!("{}", matrix.build_string(&PRETTY_CONFIG));
}

use pixel_toggler_matrix::string_matrix::prelude::*;

#[test]
fn renders_hline() {
    let mut matrix = StringMatrix::<3, 2, 4, bool>::new();

    matrix.render(|renderer| {
        renderer.hline(0, 2, 1, true);
    });

    assert_eq!(
        matrix.build_string(&SIMPLE_CONFIG), "◯ ◯ ◯ \r\n● ● ● \r\n"
    );
}

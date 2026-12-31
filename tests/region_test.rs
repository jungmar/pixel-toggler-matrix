use pixel_toggler_matrix::string_matrix::prelude::*;

#[test]
fn region_begin_end() {
    let mut matrix = StringMatrix::<3, 3, 2, bool>::new();

    matrix.render(false, |renderer| {
        renderer.region(1, 1, 2, 2, |renderer| {
            renderer.hline(0, 2, 1, true);
        });
    });

    assert_eq!(
        matrix.build_string(&SIMPLE_CONFIG),
        "◯ ◯ ◯ \r\n◯ ● ◯ \r\n◯ ◯ ◯ \r\n"
    );
}

#[test]
fn region_is_restored_after_closure() {
    let mut matrix = StringMatrix::<3, 3, 2, bool>::new();

    matrix.render(false, |renderer| {
        renderer.region(1, 1, 2, 2, |_| {});
        renderer.hline(0, 2, 0, true);
    });

    assert_eq!(
        matrix.build_string(&SIMPLE_CONFIG),
        "● ● ● \r\n◯ ◯ ◯ \r\n◯ ◯ ◯ \r\n"
    );
}

#[test]
fn region_is_clipped_to_matrix() {
    let mut matrix = StringMatrix::<3, 3, 2, bool>::new();

    matrix.render(false, |renderer| {
        renderer.region(-1, -1, 10, 10, |renderer| {
            for y in -1..=3 {
                renderer.hline(-5, 10, y, true);
            }
        });
    });

    assert_eq!(
        matrix.build_string(&SIMPLE_CONFIG),
        "● ● ● \r\n● ● ● \r\n● ● ● \r\n"
    );
}

#[test]
fn nested_region_is_clipped_to_parent() {
    let mut matrix = StringMatrix::<3, 3, 3, bool>::new();

    matrix.render(false, |renderer| {
        renderer.region(1, 1, 3, 3, |renderer| {
            renderer.region(0, 0, 2, 3, |renderer| {
                for y in 0..3 {
                    renderer.hline(0, 2, y, true);
                }
            });
        });
    });

    assert_eq!(
        matrix.build_string(&SIMPLE_CONFIG),
        "◯ ◯ ◯ \r\n◯ ● ◯ \r\n◯ ● ◯ \r\n"
    );
}

#[test]
fn region_stack_overflow_keeps_parent_region() {
    let mut matrix = StringMatrix::<3, 3, 2, bool>::new();
    let mut called = false;

    matrix.render(false, |renderer| {
        renderer.region(1, 1, 2, 2, |renderer| {
            renderer.region(0, 0, 3, 3, |_| called = true);
            renderer.hline(0, 2, 1, true);
        });
    });

    assert!(!called);
    assert_eq!(
        matrix.build_string(&SIMPLE_CONFIG),
        "◯ ◯ ◯ \r\n◯ ● ◯ \r\n◯ ◯ ◯ \r\n"
    );
}

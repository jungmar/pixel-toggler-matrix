pub struct StringBuilderConfig<'a> {
    pub(crate) on: &'a str,
    pub(crate) off: &'a str,
}

pub const PRETTY_CONFIG: StringBuilderConfig<'static> = StringBuilderConfig {
    on: "\u{001b}[31m● ",
    off: "\u{001b}[90m◯ ",
};

pub const SIMPLE_CONFIG: StringBuilderConfig<'static> = StringBuilderConfig {
    on: "● ",
    off: "◯ ",
};

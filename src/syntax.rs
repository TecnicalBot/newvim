// syntax.rs
use once_cell::sync::Lazy;
use ratatui::style::{Color, Style};
use tree_sitter::{Query, QueryCursor};

pub struct Highlight {
    pub start: usize,
    pub end: usize,
    pub style: Style,
}

// ---------- Static language & query ----------

static RUST_LANGUAGE: Lazy<tree_sitter::Language> = Lazy::new(tree_sitter_rust::language);

static RUST_QUERY: Lazy<Query> = Lazy::new(|| {
    Query::new(
        &RUST_LANGUAGE,
        r#"
        ;; Comments
        (line_comment) @comment
        (block_comment) @comment

        ;; Strings
        (string_literal) @string
        (char_literal) @string

        ;; Numbers
        (integer_literal) @number
        (float_literal) @number

        ;; Types
        (type_identifier) @type
        (primitive_type) @type

        ;; Keywords
        (use_declaration "use" @keyword)
        (function_item "fn" @keyword)
        (let_declaration "let" @keyword)
        (struct_item "struct" @keyword)
        (enum_item "enum" @keyword)
        (impl_item "impl" @keyword)
        (match_expression "match" @keyword)
        (if_expression "if" @keyword)
        (else_clause "else" @keyword)
        (while_expression "while" @keyword)
        (for_expression "for" @keyword)
        (return_expression "return" @keyword)
        "#,
    )
    .expect("Invalid Tree-sitter Rust highlight query")
});

// ---------- Style mapping ----------

fn style_for(name: &str) -> Style {
    match name {
        "comment" => Style::default().fg(Color::DarkGray),
        "string" => Style::default().fg(Color::Green),
        "number" => Style::default().fg(Color::Cyan),
        "type" => Style::default().fg(Color::Yellow),
        "keyword" => Style::default().fg(Color::Blue),
        _ => Style::default(),
    }
}

// ---------- Highlight extraction ----------

pub fn highlights(tree: &tree_sitter::Tree, source: &str) -> Vec<Highlight> {
    let mut cursor = QueryCursor::new();
    let root = tree.root_node();
    let mut result = Vec::new();

    for m in cursor.matches(&RUST_QUERY, root, source.as_bytes()) {
        for cap in m.captures {
            let node = cap.node;
            let name = &RUST_QUERY.capture_names()[cap.index as usize];

            result.push(Highlight {
                start: node.start_byte(),
                end: node.end_byte(),
                style: style_for(name),
            });
        }
    }

    result
}

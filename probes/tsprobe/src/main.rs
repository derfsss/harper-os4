//! Calls tree-sitter's C API one step at a time and prints after each step,
//! to show which call fails on a new platform. Each line is flushed.

use std::io::Write;

fn say(text: &str) {
    println!("{text}");
    std::io::stdout().flush().ok();
}

fn main() {
    let source = "/* A comment. */\nint main(void) { return 0; } // end\n";

    say("1 parser new");
    let mut parser = tree_sitter::Parser::new();
    say("2 set_language");
    parser
        .set_language(&tree_sitter_c::LANGUAGE.into())
        .expect("set_language");
    say("3 parse");
    let tree = parser.parse(source, None).expect("parse");
    say("4 root_node");
    let root = tree.root_node();
    say(&format!("5 root kind={} bytes={:?}", root.kind(), root.byte_range()));
    say(&format!("6 root start={:?} end={:?}", root.start_position(), root.end_position()));
    say(&format!("7 child_count={}", root.child_count()));
    say("8 walk");
    let mut cursor = tree.walk();
    say("9 goto_first_child");
    let mut more = cursor.goto_first_child();
    while more {
        let node = cursor.node();
        say(&format!(
            "10 node kind={} bytes={:?} children={}",
            node.kind(),
            node.byte_range(),
            node.child_count()
        ));
        more = cursor.goto_next_sibling();
    }
    say("11 goto_parent");
    cursor.goto_parent();
    say(&format!("12 sexp={}", root.to_sexp()));
    say("done");
}

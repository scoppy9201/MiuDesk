//! Xuất danh sách nhân vật cho trang web, để trang luôn khớp với app.
//! `cargo run -q -p miu-render --example roster > website/src/data/roster.json`

fn quote(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            _ => out.push(c),
        }
    }
    out.push('"');
    out
}

fn main() {
    let roster = miu_render::Appearance::roster();
    println!("[");
    for (i, c) in roster.iter().enumerate() {
        let comma = if i + 1 < roster.len() { "," } else { "" };
        println!(
            "    {{ \"name\": {}, \"species\": {}, \"group\": {}, \"note\": {} }}{comma}",
            quote(c.name),
            quote(c.look.species.name()),
            quote(c.group.name()),
            quote(c.note),
        );
    }
    println!("]");
}

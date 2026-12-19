use std::fs;
fn main() -> std::io::Result<()> {
    let mut art = String::new();
    for i in 0..48 {
        let opacity = 0.2 + (i % 8) as f32 / 10.0;
        art.push_str(&format!(r#"<g transform="rotate({})"><path fill="currentColor" opacity="{opacity}" d="M0 -35 L0 -182 L18 -96 Z"/></g>"#, i as f32 * 7.5));
    }
    fs::create_dir_all("dist")?;
    fs::write("dist/index.html", include_str!("../index.html").replace("<!--print-->", &art))
}

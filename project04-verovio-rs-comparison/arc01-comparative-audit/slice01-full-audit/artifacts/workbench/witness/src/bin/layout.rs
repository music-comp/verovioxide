use verovio::Toolkit;
const S:&str="@start:s\n@clef:G-2\n@keysig:xF\n@key:\n@timesig:4/4\n@data:'4G/4A/4B/4c\n@end:s\n";
fn dimensions(svg:&str)->String { svg.lines().find(|l| l.contains("<svg")).unwrap_or("").chars().take(300).collect() }
fn main() {
 let mut a=Toolkit::from_data(S).unwrap();
 let before=a.render_to_svg(1).unwrap();
 a.redo_layout_with_options(r#"{"pageWidth":1000}"#);
 let after=a.render_to_svg(1).unwrap();
 let mut b=Toolkit::from_data(S).unwrap();
 b.set_options(r#"{"pageWidth":1000}"#).unwrap();
 b.redo_layout();
 let control=b.render_to_svg(1).unwrap();
 println!("before={}\nafter={}\ncontrol={}\nidentical_before_after={} differs_control={}", dimensions(&before),dimensions(&after),dimensions(&control),before==after,after!=control);
 assert_ne!(dimensions(&after), dimensions(&control));
}

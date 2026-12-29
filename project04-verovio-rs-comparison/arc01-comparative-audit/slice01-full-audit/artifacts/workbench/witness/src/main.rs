use verovio::Toolkit;
fn main() {
    let mut tk=Toolkit::from_data(include_str!("../timing.mei")).unwrap();
    println!("version={} unknown_option={:?}",tk.version(),tk.set_options(r#"{"notARealOption":true}"#));
    println!("missing_time={:?}",tk.time_for_element("missing"));
}

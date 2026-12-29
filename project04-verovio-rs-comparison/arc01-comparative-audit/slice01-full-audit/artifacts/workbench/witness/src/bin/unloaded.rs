fn main() {
 let mut t=verovio::Toolkit::new();
 println!("notated={:?}",t.notated_id_for_element("missing"));
 println!("expansion={:?}",t.expansion_ids_for_element("missing"));
}

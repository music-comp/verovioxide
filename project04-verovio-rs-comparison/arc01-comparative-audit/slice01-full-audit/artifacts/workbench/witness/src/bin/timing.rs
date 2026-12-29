use verovio::Toolkit;
const MEI:&str=include_str!("../../timing.mei");
fn main() {
 for expand_never in [false,true] {
  for pre_timemap in [false,true] {
   let mut tk=Toolkit::new();
   if expand_never { tk.set_options(r#"{"expandNever":true}"#).unwrap(); }
   tk.load_data(MEI).unwrap();
   if pre_timemap { tk.render_to_timemap().unwrap(); }
   let before:Vec<_>=(1..=4).map(|i|tk.times_for_element(&format!("n{i}")).unwrap().unwrap()).collect();
   let tm=tk.timemap().unwrap();
   let expected=[("n1",60,0.),("n2",62,500.),("n3",64,1000.),("n4",65,1500.)];
   for (id,pitch,ms) in expected {
    let ev=tm.iter().find(|ev|ev.on.iter().any(|s|s==id)).unwrap();
    assert_eq!(ev.tstamp,ms);
    let off=tm.iter().find(|ev|ev.off.iter().any(|s|s==id)).unwrap();
    assert_eq!(off.tstamp,ms+500.);
    assert_eq!(tk.midi_values_for_element(id).unwrap().unwrap().pitch,pitch);
   }
   let after:Vec<_>=(1..=4).map(|i|tk.times_for_element(&format!("n{i}")).unwrap().unwrap()).collect();
   println!("expandNever={expand_never} pre_timemap={pre_timemap} before={before:?} after={after:?}");
   if expand_never {
    for (i,t) in after.iter().enumerate() {
     assert_eq!(t.tstamp_on,vec![i as f64*500.]);
     assert_eq!(t.tstamp_off,vec![(i+1) as f64*500.]);
     assert_eq!(t.qfrac_duration,vec![[1,1]]);
    }
   }
  }
 }
}

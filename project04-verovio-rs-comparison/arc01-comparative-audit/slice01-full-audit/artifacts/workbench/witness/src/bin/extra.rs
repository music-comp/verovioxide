use verovio::{Toolkit, lookup, TimemapEvent, midi::{self, MidiTrackPolicy}};
fn smf(t: &[u8]) -> Vec<u8> {
 let mut b=b"MThd".to_vec(); b.extend(6u32.to_be_bytes()); b.extend(0u16.to_be_bytes());
 b.extend(1u16.to_be_bytes()); b.extend(480u16.to_be_bytes());
 b.extend(b"MTrk"); b.extend((t.len() as u32).to_be_bytes()); b.extend(t); b
}
fn main() {
 let t=vec![0,0x95,60,100, 0x83,0x60,0x85,60,0, 0,0xff,0x2f,0];
 let p=MidiTrackPolicy{lyrics:Some(vec![(2.0,"late".into())]),..Default::default()};
 let out=midi::apply_track_policy(&smf(&t),&p).unwrap();
 let s=midly::Smf::parse(&out).unwrap();
 println!("late_lyric_events={:?}",s.tracks[0]);
 let events=vec![
 TimemapEvent{tstamp:0.,qstamp:0.,on:vec!["x".into()],off:vec![],tempo:None},
 TimemapEvent{tstamp:100.,qstamp:1.,on:vec![],off:vec!["x".into()],tempo:None},
 TimemapEvent{tstamp:200.,qstamp:2.,on:vec!["x".into()],off:vec![],tempo:None},
 TimemapEvent{tstamp:300.,qstamp:3.,on:vec![],off:vec!["x".into()],tempo:None}];
 println!("repeated_id_duration={:?}",lookup::note_duration(&events,"x"));
 let mut tk=Toolkit::from_data("@start:s\n@clef:G-2\n@keysig:xF\n@key:\n@timesig:4/4\n@data:'4G/4A/4B/4c\n@end:s\n").unwrap();
 let width=tk.option_value("pageWidth"); tk.redo_layout_with_options(r#"{"pageWidth":1000}"#);
 println!("width_before={width:?} after={:?}",tk.option_value("pageWidth"));
 println!("unknown_option={:?}",tk.set_options(r#"{"notARealOption":true}"#));
 println!("missing_time={:?} first_page={}",tk.time_for_element("missing"),tk.page_count());
 let result=std::panic::catch_unwind(|| verovio::midi::gm::midi_key_from_name("C2147483647"));
 println!("oversized_octave_panicked={}",result.is_err());
}

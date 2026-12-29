use verovio::{Toolkit, midi::{self, MidiTrackPolicy}};
const MEI: &str = r#"<mei xmlns="http://www.music-encoding.org/ns/mei" meiversion="5.0"><meiHead><fileDesc><titleStmt><title>Audit scale</title></titleStmt><pubStmt/></fileDesc></meiHead><music><body><mdiv><score><scoreDef meter.count="4" meter.unit="4"><staffGrp><staffDef n="1" lines="5" clef.shape="G" clef.line="2"/></staffGrp></scoreDef><section><measure n="1" xml:id="m1"><staff n="1"><layer n="1"><note xml:id="n1" pname="c" oct="4" dur="4"/><note xml:id="n2" pname="d" oct="4" dur="4"/><note xml:id="n3" pname="e" oct="4" dur="2"/></layer></staff></measure></section></score></mdiv></body></music></mei>"#;
fn smf(tracks: &[Vec<u8>]) -> Vec<u8> {
 let mut b=b"MThd".to_vec(); b.extend(6u32.to_be_bytes());
 b.extend((if tracks.len()>1 {1u16} else {0u16}).to_be_bytes());
 b.extend((tracks.len() as u16).to_be_bytes()); b.extend(480u16.to_be_bytes());
 for t in tracks {b.extend(b"MTrk");b.extend((t.len() as u32).to_be_bytes());b.extend(t);}
 b
}
fn main() {
 let mut tk=Toolkit::from_data(MEI).expect("known MEI");
 println!("version={} pages={}",tk.version(),tk.page_count());
 println!("unknown_option={:?}",tk.set_options(r#"{"notARealOption":true}"#));
 println!("missing_time={:?} missing_midi={:?}",tk.time_for_element("missing"),tk.midi_values_for_element("missing"));
 println!("times_n1={:?} times_n2={:?}",tk.times_for_element("n1"),tk.times_for_element("n2"));
 println!("timemap={}",tk.render_to_timemap().unwrap());
 let before=tk.option_value("pageWidth");
 tk.redo_layout_with_options(r#"{"pageWidth":1000}"#);
 println!("redo_pagewidth_before={before:?} after={:?}",tk.option_value("pageWidth"));
 let t=vec![0,0x95,60,100, 0x83,0x60,0x85,60,0, 0,0xff,0x2f,0];
 let b=smf(&[t.clone()]);
 let out=midi::apply_track_policy(&b,&MidiTrackPolicy::with_programs(&[(0,40)])).unwrap();
 let parsed=midly::Smf::parse(&out).unwrap();
 println!("program_override_track0={:?}",parsed.tracks[0]);
 let mut tracks=vec![vec![0,0xff,0x2f,0]]; for _ in 0..33 {tracks.push(t.clone());}
 let out=midi::apply_track_policy(&smf(&tracks),&MidiTrackPolicy::with_solo(&[1])).unwrap();
 let parsed=midly::Smf::parse(&out).unwrap();
 for i in [1usize,31,32,33] {println!("solo_track{i}={:?}",parsed.tracks[i][0]);}
 let svg=r#"<svg xmlns="http://www.w3.org/2000/svg" width="96" height="96"><rect width="96" height="96" fill="red"/></svg>"#;
 std::fs::write("single.pdf",verovio::raster::svg_to_pdf(svg).unwrap()).unwrap();
 std::fs::write("multi.pdf",verovio::raster::svgs_to_pdf(&[svg.to_string()]).unwrap()).unwrap();
 let png=verovio::raster::svg_to_png(svg,0.0); println!("png_zero={:?}",png.as_ref().map(|v| &v[..24]));
 let p=verovio::audio::Pcm { sample_rate: 44100,left:vec![-1.0,0.0,1.0],right:vec![1.0,0.5,-0.5] };
 println!("wav={:?}",verovio::audio::pcm_to_wav(&p));
 println!("bad_sf2={:?}",verovio::audio::render_pcm(&b,b"not an SF2",44100).err());
}

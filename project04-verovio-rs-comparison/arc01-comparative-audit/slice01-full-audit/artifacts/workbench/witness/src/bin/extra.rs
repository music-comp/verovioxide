use midly::{MetaMessage, MidiMessage, Smf, TrackEventKind};
use verovio::{lookup, TimemapEvent, midi::{self, MidiTrackPolicy}};
use verovio_audit_witness::parallel_smf;

fn main() {
    let bytes = parallel_smf(5, 2);
    let parsed = Smf::parse(&bytes).unwrap();
    assert_eq!(parsed.tracks.len(), 3);
    let out = midi::apply_track_policy(&bytes, &MidiTrackPolicy::with_programs(&[(1,40)])).unwrap();
    let result = Smf::parse(&out).unwrap();
    let mut note = None;
    let mut program = None;
    for e in &result.tracks[1] {
        match e.kind {
            TrackEventKind::Midi {channel, message: MidiMessage::NoteOn{key,vel}} if vel.as_int()>0 =>
                note=Some((channel.as_int(),key.as_int(),vel.as_int())),
            TrackEventKind::Midi {channel, message: MidiMessage::ProgramChange{program:p}} =>
                program=Some((channel.as_int(),p.as_int())),
            _ => {}
        }
    }
    println!("format1_note={note:?} program={program:?} expected_program_channel=5");
    assert_eq!(note,Some((5,60,100)));
    assert_eq!(program,Some((0,40)));
    let policy = MidiTrackPolicy { lyrics: Some(vec![(1.0,"at".into()),(2.0,"after".into())]), ..Default::default() };
    let out = midi::apply_track_policy(&bytes,&policy).unwrap();
    let result = Smf::parse(&out).unwrap();
    let mut tick=0;
    let mut observed=Vec::new();
    for e in &result.tracks[0] {
        tick += e.delta.as_int();
        match e.kind {
            TrackEventKind::Meta(MetaMessage::EndOfTrack) => observed.push((tick,"end".to_string())),
            TrackEventKind::Meta(MetaMessage::Lyric(s)) => observed.push((tick,String::from_utf8(s.to_vec()).unwrap())),
            _ => {}
        }
    }
    println!("meta_tail={observed:?} expected=[(480,at),(960,after),(960,end)]");
    assert_eq!(observed, vec![(480,"end".into()),(480,"at".into()),(960,"after".into())]);
    let bytes=parallel_smf(0,33);
    let out=midi::apply_track_policy(&bytes,&MidiTrackPolicy::with_solo(&[1])).unwrap();
    let result=Smf::parse(&out).unwrap();
    let velocity=|idx:usize| result.tracks[idx].iter().find_map(|e| match e.kind {
        TrackEventKind::Midi{message:MidiMessage::NoteOn{vel,..},..}=>Some(vel.as_int()),_=>None
    });
    println!("solo velocities track1={:?} track2={:?} track32={:?} track33={:?}",velocity(1),velocity(2),velocity(32),velocity(33));
    assert_eq!([velocity(1),velocity(2),velocity(32),velocity(33)],[Some(100),Some(0),Some(100),Some(100)]);
    let events=vec![
        TimemapEvent{tstamp:0.,qstamp:0.,on:vec!["x".into()],off:vec![],tempo:None},
        TimemapEvent{tstamp:100.,qstamp:1.,on:vec![],off:vec!["x".into()],tempo:None},
        TimemapEvent{tstamp:200.,qstamp:2.,on:vec!["x".into()],off:vec![],tempo:None},
        TimemapEvent{tstamp:300.,qstamp:3.,on:vec![],off:vec!["x".into()],tempo:None}];
    let duration=lookup::note_duration(&events,"x");
    println!("first_lifespan={duration:?}");
    assert_eq!(duration,Some((0.,100.)));
    let overflow=std::panic::catch_unwind(|| midi::gm::midi_key_from_name("C2147483647"));
    println!("oversized_octave_panicked={}",overflow.is_err());
    assert!(overflow.is_err());
}

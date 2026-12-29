use midly::{num::{u4,u7}, Format, Header, Smf, Timing, TrackEvent, TrackEventKind, MetaMessage, MidiMessage};

pub fn parallel_smf(ch: u8, note_tracks: usize) -> Vec<u8> {
    let mut smf = Smf::new(Header::new(Format::Parallel, Timing::Metrical(480.into())));
    smf.tracks.push(vec![TrackEvent { delta: 480.into(), kind: TrackEventKind::Meta(MetaMessage::EndOfTrack) }]);
    for _ in 0..note_tracks {
        smf.tracks.push(vec![
            TrackEvent { delta: 0.into(), kind: TrackEventKind::Midi { channel: u4::from(ch), message: MidiMessage::NoteOn { key: u7::from(60), vel: u7::from(100) } } },
            TrackEvent { delta: 480.into(), kind: TrackEventKind::Midi { channel: u4::from(ch), message: MidiMessage::NoteOff { key: u7::from(60), vel: u7::from(0) } } },
            TrackEvent { delta: 0.into(), kind: TrackEventKind::Meta(MetaMessage::EndOfTrack) },
        ]);
    }
    let mut bytes = Vec::new();
    smf.write_std(&mut bytes).unwrap();
    bytes
}

#[derive(Eq, PartialEq, Hash, Debug)]
pub(crate) enum AudioNotification {
    Bell,
    Ding,
    RoundDone,
    GetReady,
}
impl AudioNotification {
    pub fn audio_data(&self) -> &'static [u8] {
        match self {
            AudioNotification::Bell => include_bytes!("../assets/sound/bell.wav"),
            AudioNotification::Ding => include_bytes!("../assets/sound/ding.wav"),
            AudioNotification::RoundDone => include_bytes!("../assets/sound/round_done.wav"),
            AudioNotification::GetReady => include_bytes!("../assets/sound/get_ready.wav"),
        }
    }
}

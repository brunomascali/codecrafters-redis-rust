#[derive(Debug)]
pub enum Event {
    PING,
    QUIT,
}

impl TryFrom<&[u8]> for Event {
    type Error = String;

    fn try_from(_value: &[u8]) -> Result<Self, Self::Error> {
        Ok(Event::PING)
    }
}

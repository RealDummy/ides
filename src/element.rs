use crate::{SimErr, Time};

#[derive(PartialEq, Clone, Debug)]
pub struct Event {
    pub msg: Message,
    pub time: Time
}

impl Eq for Event {}
impl Ord for Event {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.time.total_cmp(&other.time)
    }
}
impl PartialOrd for Event {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(PartialEq, Eq, Clone, Debug)]
pub struct Message {
    pub content: String
}


pub trait ModelElement {
    fn recv_message(&mut self, msg: &Message);
    fn next_event_at(&self, now: Time) -> Option<Time>;
    fn fast_forward(&mut self, until: Time) -> Vec<Event>;
}

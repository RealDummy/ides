use crate::element::{Event, Message, ModelElement};
use crate::Time;

pub trait Queue {
    fn enqueue(&mut self, data: &Message);
    fn dequeue(&mut self) -> Option<Message>;
}

pub struct BoundedFifoQueue {
    items: Vec<Message>,
    capacity: usize,
}
impl BoundedFifoQueue {
    pub fn new(capacity: usize) -> Self {
        Self { items: [].into(), capacity }
    }
}
impl Queue for BoundedFifoQueue {
    fn dequeue(&mut self) -> Option<Message> {
        self.items.pop()
    }
    fn enqueue(&mut self, data: &Message) {
        if self.items.len() == self.capacity {
            return;
        }
        self.items.push(data.clone());
    }
}
pub struct Processor<T: Queue> {
    queue: T,
    active_message: Option<Event>,
    last_time: Time,
    completion_distribution: fn() -> f64,
}

impl<T: Queue> Processor<T> {
    pub fn new(queue: T, pdf: fn()->f64) -> Self {
        Self {
            queue,
            completion_distribution: pdf,
            last_time: 0.0,
            active_message: None
        }
    }
    fn pop_message(&mut self) {
        self.active_message = match self.queue.dequeue() {
            Some(msg) => Some(Event {
                msg,
                time: (self.completion_distribution)(),
            }),
            None => None
        };
    }
}

impl<T: Queue> ModelElement for Processor<T> {
    fn recv_message(&mut self, msg: &Message) {
        self.queue.enqueue(msg);
        match self.active_message {
            Some(_) => (),
            None => {self.pop_message();}
        }
        
    }
    fn fast_forward(&mut self, until: Time) -> Vec<crate::element::Event> {
        let prev_time = self.last_time;
        self.last_time = until;
        match &mut self.active_message {
            None => vec![], 
            Some(t) => {
                assert!(t.time >= until);
                if t.time.eq(&until) {
                    let finish_event = Event {
                        time: until,
                        msg: t.msg.clone()
                    };
                    self.pop_message();
                    vec![finish_event]
                } else {
                    t.time -= until - prev_time;
                    vec![]
                }
            }
        }
    }
    fn next_event_at(&self, now: Time) -> Option<Time> {
        self.active_message.as_ref().map(|m| m.time)
    }
}
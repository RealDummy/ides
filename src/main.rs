use std::{collections::BinaryHeap};

mod element;
mod processor;
mod generator;

use element::{ModelElement, Event};
use processor::{Processor, Queue};

use crate::processor::BoundedFifoQueue;

pub type Time = f64;
pub type SimErr = ();



pub struct Rng {}



struct Simulator {
    elements: Vec<Box<dyn ModelElement>>,
    time: Time,
    future_events: BinaryHeap<Event>,
}
impl Simulator {
    pub fn new() -> Self {
        Self { elements: [].into(), time: 0.0, future_events: [].into() }
    }
    pub fn add_element(&mut self, element: impl ModelElement + 'static) -> &mut Self {
        self.elements.push(
            Box::new(element)
        );
        self
    }
    pub fn now(&self) -> Time {
        self.time
    }
    pub fn step(&mut self) -> Result<(), SimErr> {
        let next_event = self.elements.iter().filter_map(|e| {
            e.next_event_at(self.now())
        }).reduce(Time::min).ok_or( () )?;
    
        let future_events_iter = self.elements.iter_mut().flat_map(|e| e.fast_forward(next_event).into_iter());
        self.future_events.extend(future_events_iter);
        Ok(())
    }
}
fn main() {
    let mut s = Simulator::new();
    s.add_element(Processor::new(BoundedFifoQueue::new(10), || 1.0));
    loop {
        s.step().unwrap();
    }
}

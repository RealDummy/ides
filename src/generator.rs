use crate::{Time, element::ModelElement};

pub struct Generator {
    pdf: fn() -> f64,
    next_gen: f64
}
impl Generator {
    pub fn new(pdf: fn() -> f64) -> Self {
        Self { pdf, next_gen: pdf() }
    }
}


impl ModelElement for Generator {
    fn next_event_at(&self, now: Time) -> Option<crate::Time> {
        Some(now + self.next_gen)
    }
    fn fast_forward(&mut self, until: crate::Time) -> Vec<crate::element::Event> {
        
    }
}
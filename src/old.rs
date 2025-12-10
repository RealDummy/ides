use sim::input_modeling::{BooleanRandomVariable, ContinuousRandomVariable, IndexRandomVariable, dyn_rng};
use sim::models::stopwatch::Metric as StopwatchMetric;
use sim::models::{
    Batcher, ExclusiveGateway, Gate, Generator, LoadBalancer, Model, ParallelGateway, Processor,
    StochasticGate, Stopwatch, Storage,
};
use sim::output_analysis::{IndependentSample, SteadyStateOutput};
use sim::simulator::{Connector, Message, Simulation};
use sim::utils::errors::SimulationError;

fn epsilon() -> f64 {
    0.1
}

fn get_message_number(message: &str) -> Option<&str> {
    message.split_whitespace().last()
}
fn main() -> Result<(), SimulationError>{
    let models = [
        Model::new(
            String::from("normal_clients"),
            Box::new(Generator::new(
                ContinuousRandomVariable::Exp { lambda: 0.8 },
                None,
                String::from("job"),
                false,
                None,
            )),
        ),
        Model::new(
            String::from("spike_clients"),
            Box::new(Generator::new(
                ContinuousRandomVariable::Exp { lambda: 3.0 },
                None,
                String::from("job_spike"),
                false,
                None,
            )),
        ),
        Model::new(
            String::from("trigger"),
            Box::new(Gate::new(
                String::from("job_port"),
                String::from("activate_spike"),
                String::from("deactivate_spike"),
                String::from("job"),
                false,
            )),
        ),
        Model::new(
            String::from("processor-01"),
            Box::new(Processor::new(
                ContinuousRandomVariable::Exp { lambda: 1.0 },
                Some(14),
                String::from("job"),
                String::from("processed"),
                false,
                None,
            )),
        ),
        Model::new(
            String::from("storage-01"),
            Box::new(Storage::new(
                String::from("store"),
                String::from("read"),
                String::from("stored"),
                true,
            )),
        ),
    ];
    let connectors = [
        Connector::new(
            String::from("connector-01"),
            String::from("clients"),
            String::from("processor-01"),
            String::from("job"),
            String::from("job"),
        ),
        Connector::new(
            String::from("connector-02"),
            String::from("processor-01"),
            String::from("storage-01"),
            String::from("processed"),
            String::from("store"),
        ),
        Connector::new(
            String::from("connector-03"),
            String::from("spike_clients"),
            String::from("trigger"),
            String::from("job_spike"),
            String::from("job_spike"),
        ),
        Connector::new(
            String::from("connector-04"),
            String::from("processor-1"),
            String::from("trigger"),
            String::from("job_spike"),
            String::from("job"),
        ),

    ];
    // A Poisson generator (mean of 0.5) arrival pattern (exponential interarrival with mean 2)
    // A processor with exponential processing time, mean processing time 3.0, and queue capacity 14
    // A stage for processed job collection
    let mut simulation = Simulation::post(models.to_vec(), connectors.to_vec());
    simulation.step_until(until)
    simulation.inject_input(Message::new("me".into(), "me".into(), "spike".into(), "activate_spike".into(), simulation.get_global_time(), "".into()));
    // Sample size will be reduced during output analysis - initialization bias reduction through deletion
    let message_records: Vec<Message> = simulation.step_n(200)?;
    println!("{:?}",simulation.get_records("processor-01"));
    println!("{message_records:?}");
    let departures: Vec<(&f64, &str)> = message_records
        .iter()
        .filter(|message_record| message_record.target_id() == "storage-01")
        .map(|message_record| (message_record.time(), message_record.content()))
        .collect();
    let arrivals: Vec<(&f64, &str)> = message_records
        .iter()
        .filter(|message_record| message_record.target_id() == "processor-01")
        .map(|message_record| (message_record.time(), message_record.content()))
        .collect();
    // Response Times
    let response_times: Vec<f64> = departures
        .iter()
        .map(|departure| -> Result<f64, SimulationError> {
            Ok(departure.0
                - arrivals
                    .iter()
                    .find(|arrival| {
                        get_message_number(&arrival.1) == get_message_number(&departure.1)
                    })
                    .ok_or(SimulationError::DroppedMessageError)?
                    .0)
        })
        .collect::<Result<Vec<f64>, SimulationError>>()?;
    // Response times are not independent
    // Varying queue size leads to auto-correlation
    // To combat this, use steady state output analysis with deletion+batching
    Ok(())
}

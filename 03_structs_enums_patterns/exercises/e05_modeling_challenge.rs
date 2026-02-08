// Exercise 05: ML Pipeline Modeling Challenge
//
// This is your capstone exercise combining structs, enums, and pattern matching
// to model a real ML training pipeline—relevant to your background!
//
// Scenario: You're building a system to track ML model training.
// You need to model:
// 1. A Dataset struct (name, size_mb, num_samples)
// 2. A ModelConfig struct (learning_rate, batch_size, num_epochs)
// 3. A TrainingStatus enum tracking the training lifecycle
// 4. A Pipeline struct that orchestrates everything
//
// Your goal: Build a type-safe training pipeline that prevents invalid states

// TODO 1: Define a Dataset struct
#[derive(Debug, Clone)]
struct Dataset {
    // TODO: Add fields
    // - name: String
    // - size_mb: u32
    // - num_samples: u32
}

impl Dataset {
    fn new(name: &str, size_mb: u32, num_samples: u32) -> Dataset {
        todo!()
    }

    fn describe(&self) -> String {
        todo!()
    }
}

// TODO 2: Define a ModelConfig struct
#[derive(Debug, Clone)]
struct ModelConfig {
    // TODO: Add fields
    // - name: String
    // - learning_rate: f32
    // - batch_size: u32
    // - num_epochs: u32
}

impl ModelConfig {
    fn new(name: &str, learning_rate: f32, batch_size: u32, num_epochs: u32) -> ModelConfig {
        todo!()
    }

    fn describe(&self) -> String {
        todo!()
    }
}

// TODO 3: Define a TrainingMetrics struct
#[derive(Debug, Clone)]
struct TrainingMetrics {
    // TODO: Add fields
    // - epoch: u32
    // - loss: f32
    // - accuracy: f32
    // - batches_processed: u32
}

// TODO 4: Define a TrainingStatus enum with rich variants
// This is the KEY part—the status enum drives your entire system
//
// Variants:
// - NotStarted
// - InProgress { current_metrics: TrainingMetrics, elapsed_secs: u32 }
// - Completed { final_metrics: TrainingMetrics, model_path: String, total_time_secs: u32 }
// - Failed { error: String, last_metrics: Option<TrainingMetrics> }

enum TrainingStatus {
    // TODO: Add variants here
}

impl TrainingStatus {
    // Display the status nicely
    fn display(&self) -> String {
        match self {
            // TODO: Match each variant
            // Examples:
            // NotStarted -> "Not started"
            // InProgress { current_metrics, elapsed_secs } ->
            //   "Epoch 15/100 | Loss: 0.32 | Acc: 87.5% | Time: 245s"
            // Completed { final_metrics, model_path, total_time_secs } ->
            //   "Complete! Final Acc: 92.1% | Model: ./models/best.bin | Time: 3600s"
            // Failed { error, last_metrics } ->
            //   "Failed: Out of memory | Last Epoch: 45/100"
            _ => String::from("Unknown status"),
        }
    }

    fn is_complete(&self) -> bool {
        todo!()
    }

    fn is_failed(&self) -> bool {
        todo!()
    }

    fn is_in_progress(&self) -> bool {
        todo!()
    }

    fn progress_percentage(&self) -> Option<f32> {
        // TODO: Return progress % if InProgress
        // (epoch / num_epochs) * 100
        todo!()
    }

    // Simulate training: advance to next state
    // This could be random or predictable for testing
    fn next_step(self, total_epochs: u32) -> TrainingStatus {
        todo!()
    }
}

// TODO 5: Define a Pipeline struct that holds everything
#[derive(Debug)]
struct Pipeline {
    // TODO: Add fields
    // - dataset: Dataset
    // - config: ModelConfig
    // - status: TrainingStatus
}

impl Pipeline {
    fn new(dataset: Dataset, config: ModelConfig) -> Pipeline {
        todo!()
    }

    fn start_training(&mut self) {
        // TODO: Transition from NotStarted to InProgress
        // Set epoch 1, loss to a high value (1.0), accuracy to 0
        todo!()
    }

    fn step(&mut self) {
        // TODO: Advance training by one step
        // - If NotStarted, start training
        // - If InProgress, move to next epoch (simulate loss/accuracy change)
        // - If Completed/Failed, do nothing
        todo!()
    }

    fn fail(&mut self, error: &str) {
        // TODO: Transition status to Failed with the given error message
        todo!()
    }

    fn complete(&mut self, model_path: &str) {
        // TODO: Transition from InProgress to Completed
        // Extract final metrics and calculate total_time
        todo!()
    }

    fn report(&self) {
        println!("\n=== Pipeline Report ===");
        println!("Dataset: {}", self.dataset.describe());
        println!("Config: {}", self.config.describe());
        println!("Status: {}", self.status.display());
    }
}

fn main() {
    println!("=== ML Pipeline Modeling Challenge ===\n");

    // Create dataset and config
    let dataset = Dataset::new("MNIST", 100, 60000);
    let config = ModelConfig::new("CNN", 0.001, 32, 100);

    println!("Dataset: {}", dataset.describe());
    println!("Config: {}", config.describe());

    // Create pipeline
    let mut pipeline = Pipeline::new(dataset, config);
    pipeline.report();

    // Simulate training loop
    println!("\n=== Starting Training ===");
    pipeline.start_training();
    pipeline.report();

    // Train for 10 steps
    for _ in 0..10 {
        pipeline.step();
    }
    pipeline.report();

    // Simulate more training
    for _ in 0..40 {
        pipeline.step();
    }
    pipeline.report();

    // Complete training
    println!("\n=== Completing Training ===");
    pipeline.complete("./models/best.bin");
    pipeline.report();

    // Try the failed scenario
    println!("\n\n=== Failure Scenario ===");
    let dataset2 = Dataset::new("ImageNet", 5000, 1000000);
    let config2 = ModelConfig::new("ResNet50", 0.01, 128, 50);
    let mut pipeline2 = Pipeline::new(dataset2, config2);

    pipeline2.start_training();
    pipeline2.report();

    for _ in 0..15 {
        pipeline2.step();
    }
    pipeline2.report();

    // Simulate failure
    pipeline2.fail("CUDA out of memory");
    pipeline2.report();

    // Pattern matching on status
    println!("\n=== Status Analysis ===");
    match &pipeline.status {
        TrainingStatus::Completed { .. } => println!("Pipeline completed successfully!"),
        TrainingStatus::Failed { error, .. } => println!("Pipeline failed: {}", error),
        TrainingStatus::InProgress { .. } => println!("Pipeline still training..."),
        TrainingStatus::NotStarted => println!("Pipeline not started"),
    }

    match &pipeline2.status {
        TrainingStatus::Failed { error, last_metrics } => {
            println!("Error: {}", error);
            if let Some(metrics) = last_metrics {
                println!("Last epoch reached: {}", metrics.epoch);
            }
        }
        _ => {}
    }
}

// Bonus Challenges (optional):
// 1. Add a Result<TrainingStatus, String> return type to Pipeline methods
//    to enforce error handling at compilation time
// 2. Add a metric history: Vec<TrainingMetrics> to Pipeline
//    and calculate moving averages, best epoch, etc.
// 3. Implement a state machine validation:
//    - Can only go from NotStarted -> InProgress
//    - Can only go from InProgress -> Completed or Failed
// 4. Add a Config enum to support different model types:
//    enum ModelType { CNN { layers: u32 }, RNN { ... }, Transformer { ... } }
// 5. Implement checkpointing: save Pipeline to file and restore from file
//    (This requires serde serialization—beyond this module, but great practice!)

// Solution 05: ML Pipeline Modeling Challenge
//
// A complete, real-world-inspired system for tracking ML training pipelines.
// Demonstrates integration of structs, enums, pattern matching, and impl blocks.

#[derive(Debug, Clone)]
struct Dataset {
    name: String,
    size_mb: u32,
    num_samples: u32,
}

impl Dataset {
    fn new(name: &str, size_mb: u32, num_samples: u32) -> Dataset {
        Dataset {
            name: String::from(name),
            size_mb,
            num_samples,
        }
    }

    fn describe(&self) -> String {
        format!(
            "{} ({} MB, {} samples)",
            self.name, self.size_mb, self.num_samples
        )
    }
}

#[derive(Debug, Clone)]
struct ModelConfig {
    name: String,
    learning_rate: f32,
    batch_size: u32,
    num_epochs: u32,
}

impl ModelConfig {
    fn new(name: &str, learning_rate: f32, batch_size: u32, num_epochs: u32) -> ModelConfig {
        ModelConfig {
            name: String::from(name),
            learning_rate,
            batch_size,
            num_epochs,
        }
    }

    fn describe(&self) -> String {
        format!(
            "{} (lr={}, batch_size={}, epochs={})",
            self.name, self.learning_rate, self.batch_size, self.num_epochs
        )
    }
}

#[derive(Debug, Clone)]
struct TrainingMetrics {
    epoch: u32,
    loss: f32,
    accuracy: f32,
    batches_processed: u32,
}

enum TrainingStatus {
    NotStarted,
    InProgress {
        current_metrics: TrainingMetrics,
        elapsed_secs: u32,
    },
    Completed {
        final_metrics: TrainingMetrics,
        model_path: String,
        total_time_secs: u32,
    },
    Failed {
        error: String,
        last_metrics: Option<TrainingMetrics>,
    },
}

impl TrainingStatus {
    fn display(&self) -> String {
        match self {
            TrainingStatus::NotStarted => String::from("Not started"),
            TrainingStatus::InProgress {
                current_metrics,
                elapsed_secs,
            } => {
                format!(
                    "Epoch {} | Loss: {:.4} | Acc: {:.1}% | Time: {}s",
                    current_metrics.epoch,
                    current_metrics.loss,
                    current_metrics.accuracy * 100.0,
                    elapsed_secs
                )
            }
            TrainingStatus::Completed {
                final_metrics,
                model_path,
                total_time_secs,
            } => {
                format!(
                    "Complete! Final Acc: {:.1}% | Model: {} | Time: {}s",
                    final_metrics.accuracy * 100.0,
                    model_path,
                    total_time_secs
                )
            }
            TrainingStatus::Failed {
                error,
                last_metrics,
            } => {
                match last_metrics {
                    Some(metrics) => {
                        format!(
                            "Failed: {} | Last Epoch: {}",
                            error, metrics.epoch
                        )
                    }
                    None => format!("Failed: {}", error),
                }
            }
        }
    }

    fn is_complete(&self) -> bool {
        matches!(self, TrainingStatus::Completed { .. })
    }

    fn is_failed(&self) -> bool {
        matches!(self, TrainingStatus::Failed { .. })
    }

    fn is_in_progress(&self) -> bool {
        matches!(self, TrainingStatus::InProgress { .. })
    }

    fn progress_percentage(&self) -> Option<f32> {
        match self {
            TrainingStatus::InProgress {
                current_metrics, ..
            } => Some((current_metrics.epoch as f32 / 100.0) * 100.0), // Assuming 100 epochs max
            _ => None,
        }
    }

    fn next_step(self, total_epochs: u32) -> TrainingStatus {
        match self {
            TrainingStatus::NotStarted => TrainingStatus::InProgress {
                current_metrics: TrainingMetrics {
                    epoch: 1,
                    loss: 2.3,
                    accuracy: 0.1,
                    batches_processed: 0,
                },
                elapsed_secs: 10,
            },
            TrainingStatus::InProgress {
                mut current_metrics,
                elapsed_secs,
            } => {
                current_metrics.epoch += 1;
                current_metrics.loss *= 0.95; // Simulate loss decay
                current_metrics.accuracy += 0.005; // Simulate accuracy improvement

                if current_metrics.epoch >= total_epochs {
                    // Automatically complete when reaching total epochs
                    TrainingStatus::Completed {
                        final_metrics: current_metrics,
                        model_path: String::from("./models/best.bin"),
                        total_time_secs: elapsed_secs + 10,
                    }
                } else {
                    TrainingStatus::InProgress {
                        current_metrics,
                        elapsed_secs: elapsed_secs + 10,
                    }
                }
            }
            other => other, // Completed and Failed don't advance
        }
    }
}

#[derive(Debug)]
struct Pipeline {
    dataset: Dataset,
    config: ModelConfig,
    status: TrainingStatus,
}

impl Pipeline {
    fn new(dataset: Dataset, config: ModelConfig) -> Pipeline {
        Pipeline {
            dataset,
            config,
            status: TrainingStatus::NotStarted,
        }
    }

    fn start_training(&mut self) {
        self.status = match &self.status {
            TrainingStatus::NotStarted => TrainingStatus::InProgress {
                current_metrics: TrainingMetrics {
                    epoch: 1,
                    loss: 2.3,
                    accuracy: 0.1,
                    batches_processed: 0,
                },
                elapsed_secs: 0,
            },
            _ => return, // Already started or completed
        };
    }

    fn step(&mut self) {
        let new_status = std::mem::replace(&mut self.status, TrainingStatus::NotStarted);
        self.status = new_status.next_step(self.config.num_epochs);
    }

    fn fail(&mut self, error: &str) {
        self.status = match std::mem::replace(&mut self.status, TrainingStatus::NotStarted) {
            TrainingStatus::InProgress {
                current_metrics, ..
            } => TrainingStatus::Failed {
                error: String::from(error),
                last_metrics: Some(current_metrics),
            },
            TrainingStatus::NotStarted => TrainingStatus::Failed {
                error: String::from(error),
                last_metrics: None,
            },
            other => other,
        };
    }

    fn complete(&mut self, model_path: &str) {
        if let TrainingStatus::InProgress {
            current_metrics,
            elapsed_secs,
        } = std::mem::replace(&mut self.status, TrainingStatus::NotStarted)
        {
            self.status = TrainingStatus::Completed {
                final_metrics: current_metrics,
                model_path: String::from(model_path),
                total_time_secs: elapsed_secs,
            };
        }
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

    let dataset = Dataset::new("MNIST", 100, 60000);
    let config = ModelConfig::new("CNN", 0.001, 32, 100);

    println!("Dataset: {}", dataset.describe());
    println!("Config: {}", config.describe());

    let mut pipeline = Pipeline::new(dataset, config);
    pipeline.report();

    println!("\n=== Starting Training ===");
    pipeline.start_training();
    pipeline.report();

    for _ in 0..10 {
        pipeline.step();
    }
    pipeline.report();

    for _ in 0..40 {
        pipeline.step();
    }
    pipeline.report();

    println!("\n=== Completing Training ===");
    pipeline.complete("./models/best.bin");
    pipeline.report();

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

    pipeline2.fail("CUDA out of memory");
    pipeline2.report();

    println!("\n=== Status Analysis ===");
    match &pipeline.status {
        TrainingStatus::Completed { .. } => println!("Pipeline completed successfully!"),
        TrainingStatus::Failed { error, .. } => println!("Pipeline failed: {}", error),
        TrainingStatus::InProgress { .. } => println!("Pipeline still training..."),
        TrainingStatus::NotStarted => println!("Pipeline not started"),
    }

    match &pipeline2.status {
        TrainingStatus::Failed {
            error,
            last_metrics,
        } => {
            println!("Error: {}", error);
            if let Some(metrics) = last_metrics {
                println!("Last epoch reached: {}", metrics.epoch);
            }
        }
        _ => {}
    }
}

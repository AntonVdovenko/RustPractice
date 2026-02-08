// Exercise 03: Module Organization
// ==================================
// Learn Rust's module system by organizing code with proper visibility,
// nesting, and re-exports. You'll encounter visibility errors to fix.
//
// TODO:
// 1. Declare and organize modules
// 2. Understand pub, pub(crate), pub(super) visibility
// 3. Create nested module hierarchies
// 4. Use pub use for re-exports
// 5. Fix visibility errors
//
// Run with: rustc e03_modules.rs && ./e03_modules
// Or: cargo run (in a Cargo project)

// ========== Module Structure ==========
// This exercise simulates a machine learning library structure:
//
// ml_lib (crate root)
// ├── models (public)
// │   ├── linear_regression (public module)
// │   └── decision_tree (public module)
// ├── preprocessing (public)
// │   ├── scaling (public)
// │   └── encoding (public)
// ├── metrics (public)
// │   ├── classification (public)
// │   └── regression (public)
// └── utils (private)
//     └── helpers (private)

pub mod models {
    // TODO: Declare linear_regression as a public module
    pub mod linear_regression {
        // TODO: Make this public so users can create it
        struct Model {
            weights: Vec<f64>,
        }

        impl Model {
            // TODO: Make this public
            fn new() -> Self {
                Model {
                    weights: vec![],
                }
            }

            // TODO: Make this public
            fn fit(&mut self, _x: &[f64], _y: &[f64]) {
                println!("Fitting linear regression...");
            }

            // TODO: Make this public
            fn predict(&self, x: &[f64]) -> f64 {
                x.iter().sum()
            }
        }

        // TODO: Write a test for this module
        #[cfg(test)]
        mod tests {
            use super::*;

            #[test]
            fn test_create_model() {
                // TODO: Uncomment when Model and new() are public
                // let model = Model::new();
            }
        }
    }

    // TODO: Declare decision_tree as a public module
    pub mod decision_tree {
        pub struct Tree {
            depth: usize,
        }

        impl Tree {
            pub fn new(depth: usize) -> Self {
                Tree { depth }
            }

            pub fn predict(&self, _features: &[f64]) -> f64 {
                0.0
            }
        }
    }
}

pub mod preprocessing {
    // TODO: Declare scaling as a public module
    pub mod scaling {
        /// Scales values to [0, 1] range
        pub fn min_max_scale(data: &[f64]) -> Vec<f64> {
            if data.is_empty() {
                return vec![];
            }

            let min = data.iter().cloned().fold(f64::INFINITY, f64::min);
            let max = data.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
            let range = max - min;

            if range == 0.0 {
                return vec![0.0; data.len()];
            }

            data.iter().map(|&x| (x - min) / range).collect()
        }

        /// Centers data around zero with unit variance
        pub fn standardize(data: &[f64]) -> Vec<f64> {
            if data.is_empty() {
                return vec![];
            }

            let mean = data.iter().sum::<f64>() / data.len() as f64;
            let variance = data
                .iter()
                .map(|&x| (x - mean).powi(2))
                .sum::<f64>()
                / data.len() as f64;
            let std = variance.sqrt();

            if std == 0.0 {
                return vec![0.0; data.len()];
            }

            data.iter().map(|&x| (x - mean) / std).collect()
        }

        // Private helper function
        fn validate_data(data: &[f64]) -> bool {
            !data.is_empty()
        }

        // TODO: Write tests for scaling functions
        #[cfg(test)]
        mod tests {
            use super::*;

            // TODO: test_min_max_scale_basic
            // TODO: test_min_max_scale_empty
            // TODO: test_standardize_basic
        }
    }

    // TODO: Declare encoding as a public module
    pub mod encoding {
        /// Simple label encoding: converts unique strings to integers
        pub fn label_encode(labels: &[&str]) -> Vec<usize> {
            let mut encoded = Vec::new();
            let mut mapping: Vec<&str> = Vec::new();

            for &label in labels {
                if let Some(idx) = mapping.iter().position(|&x| x == label) {
                    encoded.push(idx);
                } else {
                    mapping.push(label);
                    encoded.push(mapping.len() - 1);
                }
            }

            encoded
        }
    }
}

pub mod metrics {
    // TODO: Declare classification as a public module
    pub mod classification {
        /// Accuracy: (TP + TN) / (TP + TN + FP + FN)
        pub fn accuracy(tp: u32, tn: u32, fp: u32, fn_: u32) -> f64 {
            (tp + tn) as f64 / (tp + tn + fp + fn_) as f64
        }

        /// Precision: TP / (TP + FP)
        pub fn precision(tp: u32, fp: u32) -> Result<f64, String> {
            if tp + fp == 0 {
                return Err("No positive predictions".to_string());
            }
            Ok(tp as f64 / (tp + fp) as f64)
        }

        /// Recall: TP / (TP + FN)
        pub fn recall(tp: u32, fn_: u32) -> Result<f64, String> {
            if tp + fn_ == 0 {
                return Err("No positive samples".to_string());
            }
            Ok(tp as f64 / (tp + fn_) as f64)
        }
    }

    // TODO: Declare regression as a public module
    pub mod regression {
        /// Mean Squared Error
        pub fn mse(predictions: &[f64], targets: &[f64]) -> f64 {
            assert_eq!(
                predictions.len(),
                targets.len(),
                "Predictions and targets must have same length"
            );
            if predictions.is_empty() {
                return 0.0;
            }

            predictions
                .iter()
                .zip(targets)
                .map(|(p, t)| (p - t).powi(2))
                .sum::<f64>()
                / predictions.len() as f64
        }

        /// Root Mean Squared Error
        pub fn rmse(predictions: &[f64], targets: &[f64]) -> f64 {
            mse(predictions, targets).sqrt()
        }
    }
}

// TODO: Create a private utils module (don't expose publicly)
mod utils {
    // TODO: Create a private helpers submodule
    mod helpers {
        // TODO: Create a private utility function that others can use
        pub(super) fn validate_numeric(data: &[f64]) -> bool {
            data.iter().all(|x| x.is_finite())
        }
    }
}

// ========== Re-exports for convenient public API ==========
// TODO: Uncomment and add re-exports to make the public API more convenient
// Users should be able to write: use ml_lib::MinMaxScale; instead of
// use ml_lib::preprocessing::scaling::min_max_scale;

// Example pattern:
// pub use preprocessing::scaling::min_max_scale;
// pub use preprocessing::encoding::label_encode;
// pub use metrics::classification::accuracy;

fn main() {
    // Test the module hierarchy

    // TODO: Try using items from different modules
    // This should work:
    let data = vec![1.0, 2.0, 3.0, 4.0, 5.0];

    // TODO: Uncomment when linear_regression::Model is public
    // let model = models::linear_regression::Model::new();

    // TODO: Uncomment when scaling functions are accessible
    // let scaled = preprocessing::scaling::min_max_scale(&data);

    // This should work:
    let labels = vec!["cat", "dog", "cat", "bird", "dog"];
    let encoded = preprocessing::encoding::label_encode(&labels);
    println!("Encoded labels: {:?}", encoded);

    // This should work:
    let acc = metrics::classification::accuracy(90, 5, 3, 2);
    println!("Accuracy: {:.2}%", acc * 100.0);

    // This should work:
    let predictions = vec![1.0, 2.0, 3.0];
    let targets = vec![1.1, 2.1, 2.9];
    let error = metrics::regression::mse(&predictions, &targets);
    println!("MSE: {:.4}", error);

    println!("\nModule exercise complete!");
}

// Solution 03: Module Organization
// Complete implementation with proper visibility and module structure

pub mod models {
    pub mod linear_regression {
        pub struct Model {
            weights: Vec<f64>,
        }

        impl Model {
            pub fn new() -> Self {
                Model {
                    weights: vec![],
                }
            }

            pub fn fit(&mut self, _x: &[f64], _y: &[f64]) {
                println!("Fitting linear regression...");
            }

            pub fn predict(&self, x: &[f64]) -> f64 {
                x.iter().sum()
            }
        }

        #[cfg(test)]
        mod tests {
            use super::*;

            #[test]
            fn test_create_model() {
                let model = Model::new();
                assert_eq!(model.predict(&[1.0, 2.0]), 3.0);
            }

            #[test]
            fn test_predict_empty() {
                let model = Model::new();
                assert_eq!(model.predict(&[]), 0.0);
            }
        }
    }

    pub mod decision_tree {
        pub struct Tree {
            depth: usize,
        }

        impl Tree {
            pub fn new(depth: usize) -> Self {
                Tree { depth }
            }

            pub fn predict(&self, _features: &[f64]) -> f64 {
                self.depth as f64
            }
        }
    }
}

pub mod preprocessing {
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

        #[cfg(test)]
        mod tests {
            use super::*;

            #[test]
            fn test_min_max_scale_basic() {
                let data = vec![1.0, 2.0, 3.0, 4.0, 5.0];
                let scaled = min_max_scale(&data);

                assert_eq!(scaled[0], 0.0);
                assert_eq!(scaled[4], 1.0);

                for &x in &scaled {
                    assert!(x >= 0.0 && x <= 1.0);
                }
            }

            #[test]
            fn test_min_max_scale_empty() {
                assert_eq!(min_max_scale(&[]), vec![]);
            }

            #[test]
            fn test_standardize_basic() {
                let data = vec![1.0, 2.0, 3.0, 4.0, 5.0];
                let standardized = standardize(&data);

                let mean = standardized.iter().sum::<f64>() / standardized.len() as f64;
                assert!(mean.abs() < 0.0001);
            }

            #[test]
            fn test_standardize_unit_variance() {
                let data = vec![1.0, 2.0, 3.0];
                let std = standardize(&data);

                let mean = std.iter().sum::<f64>() / std.len() as f64;
                let variance = std.iter()
                    .map(|&x| (x - mean).powi(2))
                    .sum::<f64>() / std.len() as f64;

                assert!((variance - 1.0).abs() < 0.0001);
            }
        }
    }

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

        #[cfg(test)]
        mod tests {
            use super::*;

            #[test]
            fn test_label_encode_basic() {
                let labels = vec!["cat", "dog", "cat"];
                let encoded = label_encode(&labels);
                assert_eq!(encoded, vec![0, 1, 0]);
            }

            #[test]
            fn test_label_encode_all_same() {
                let labels = vec!["cat", "cat", "cat"];
                let encoded = label_encode(&labels);
                assert_eq!(encoded, vec![0, 0, 0]);
            }

            #[test]
            fn test_label_encode_all_different() {
                let labels = vec!["cat", "dog", "bird"];
                let encoded = label_encode(&labels);
                assert_eq!(encoded, vec![0, 1, 2]);
            }
        }
    }
}

pub mod metrics {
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

        #[cfg(test)]
        mod tests {
            use super::*;

            #[test]
            fn test_accuracy() {
                assert_eq!(accuracy(50, 50, 0, 0), 1.0);
                assert!((accuracy(45, 45, 5, 5) - 0.9).abs() < 0.001);
            }

            #[test]
            fn test_precision_success() {
                let prec = precision(8, 2).unwrap();
                assert!((prec - 0.8).abs() < 0.001);
            }

            #[test]
            fn test_precision_error() {
                assert!(precision(0, 0).is_err());
            }

            #[test]
            fn test_recall_success() {
                let rec = recall(9, 1).unwrap();
                assert!((rec - 0.9).abs() < 0.001);
            }

            #[test]
            fn test_recall_error() {
                assert!(recall(0, 0).is_err());
            }
        }
    }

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

        #[cfg(test)]
        mod tests {
            use super::*;

            #[test]
            fn test_mse_perfect() {
                let mse_val = mse(&[1.0, 2.0, 3.0], &[1.0, 2.0, 3.0]);
                assert_eq!(mse_val, 0.0);
            }

            #[test]
            fn test_rmse() {
                let rmse_val = rmse(&[1.0, 2.0], &[1.0, 2.0]);
                assert_eq!(rmse_val, 0.0);
            }
        }
    }
}

mod utils {
    mod helpers {
        pub(super) fn validate_numeric(data: &[f64]) -> bool {
            data.iter().all(|x| x.is_finite())
        }
    }

    #[cfg(test)]
    mod tests {
        use super::helpers::*;

        #[test]
        fn test_validate_numeric() {
            assert!(validate_numeric(&[1.0, 2.0, 3.0]));
            assert!(!validate_numeric(&[1.0, f64::NAN, 3.0]));
        }
    }
}

// ========== Re-exports for convenient public API ==========
pub use preprocessing::scaling::min_max_scale;
pub use preprocessing::scaling::standardize;
pub use preprocessing::encoding::label_encode;
pub use metrics::classification::{accuracy, precision, recall};
pub use metrics::regression::{mse, rmse};

fn main() {
    println!("ML Library - Solution 03");
    println!("========================\n");

    // Models example
    let mut model = models::linear_regression::Model::new();
    model.fit(&[1.0, 2.0, 3.0], &[2.0, 4.0, 6.0]);
    println!("Linear regression prediction: {}", model.predict(&[1.0, 1.0]));

    // Preprocessing example
    let data = vec![1.0, 2.0, 3.0, 4.0, 5.0];
    let scaled = min_max_scale(&data);
    println!("Scaled data: {:?}", scaled);

    let labels = vec!["cat", "dog", "cat", "bird"];
    let encoded = label_encode(&labels);
    println!("Encoded labels: {:?}", encoded);

    // Metrics example
    let acc = accuracy(90, 5, 3, 2);
    println!("Accuracy: {:.2}%", acc * 100.0);

    let predictions = vec![1.0, 2.0, 3.0];
    let targets = vec![1.1, 2.1, 2.9];
    let error = mse(&predictions, &targets);
    println!("MSE: {:.4}", error);

    println!("\nRun tests with: rustc s03_modules.rs && ./s03_modules");
}

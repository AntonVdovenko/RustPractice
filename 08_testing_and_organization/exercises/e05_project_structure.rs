// Exercise 05: Complete Project Structure
// =========================================
// A comprehensive example of a well-organized Rust project structure
// with multiple modules, tests, and documentation.
//
// This simulates a real ML metrics library with:
// - Module organization (metrics, data, utils)
// - Comprehensive tests using different patterns
// - Public API with documentation
// - Private implementation details
//
// Run with: rustc --test e05_project_structure.rs && ./e05_project_structure
// Or: cargo test --lib (in a Cargo project)

// ========== Module: metrics::classification ==========

pub mod metrics {
    pub mod classification {
        /// Computes accuracy from a confusion matrix.
        ///
        /// # Arguments
        /// * `tp` - True Positives
        /// * `tn` - True Negatives
        /// * `fp` - False Positives
        /// * `fn_` - False Negatives
        ///
        /// # Examples
        /// ```
        /// use metrics::classification::accuracy;
        /// assert_eq!(accuracy(50, 50, 0, 0), 1.0);
        /// ```
        pub fn accuracy(tp: u32, tn: u32, fp: u32, fn_: u32) -> f64 {
            let total = (tp + tn + fp + fn_) as f64;
            if total == 0.0 {
                return 0.0;
            }
            (tp + tn) as f64 / total
        }

        /// Computes precision.
        ///
        /// # Errors
        /// Returns error if no positive predictions were made.
        pub fn precision(tp: u32, fp: u32) -> Result<f64, String> {
            if tp + fp == 0 {
                return Err("No positive predictions".to_string());
            }
            Ok(tp as f64 / (tp + fp) as f64)
        }

        /// Computes recall.
        ///
        /// # Errors
        /// Returns error if no positive samples exist.
        pub fn recall(tp: u32, fn_: u32) -> Result<f64, String> {
            if tp + fn_ == 0 {
                return Err("No positive samples".to_string());
            }
            Ok(tp as f64 / (tp + fn_) as f64)
        }

        /// Computes F1 score from precision and recall.
        ///
        /// # Panics
        /// Panics if both precision and recall are zero.
        pub fn f1_score(precision: f64, recall: f64) -> f64 {
            let sum = precision + recall;
            if sum == 0.0 {
                panic!("Cannot compute F1 when precision + recall == 0");
            }
            2.0 * (precision * recall) / sum
        }

        // ========== Tests for classification ==========
        #[cfg(test)]
        mod tests {
            use super::*;

            #[test]
            fn test_accuracy_perfect() {
                assert_eq!(accuracy(50, 50, 0, 0), 1.0);
            }

            #[test]
            fn test_accuracy_random() {
                let acc = accuracy(25, 25, 25, 25);
                assert!((acc - 0.5).abs() < 0.001);
            }

            #[test]
            fn test_accuracy_empty() {
                assert_eq!(accuracy(0, 0, 0, 0), 0.0);
            }

            #[test]
            fn test_precision_success() {
                let prec = precision(8, 2).unwrap();
                assert!((prec - 0.8).abs() < 0.001);
            }

            #[test]
            fn test_precision_no_predictions() {
                assert!(precision(0, 0).is_err());
            }

            #[test]
            fn test_precision_all_correct() {
                assert_eq!(precision(10, 0), Ok(1.0));
            }

            #[test]
            fn test_recall_success() {
                let rec = recall(9, 1).unwrap();
                assert!((rec - 0.9).abs() < 0.001);
            }

            #[test]
            fn test_recall_no_samples() {
                assert!(recall(0, 0).is_err());
            }

            #[test]
            fn test_f1_score_balanced() {
                let f1 = f1_score(0.9, 0.9);
                assert!((f1 - 0.9).abs() < 0.001);
            }

            #[test]
            fn test_f1_score_unbalanced() {
                let f1 = f1_score(0.8, 0.6);
                assert!((f1 - 0.6857).abs() < 0.001);
            }

            #[test]
            #[should_panic(expected = "Cannot compute F1")]
            fn test_f1_score_zero_panic() {
                f1_score(0.0, 0.0);
            }
        }
    }

    pub mod regression {
        /// Computes Mean Squared Error.
        pub fn mse(predictions: &[f64], targets: &[f64]) -> f64 {
            assert_eq!(
                predictions.len(),
                targets.len(),
                "Length mismatch"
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

        /// Computes Root Mean Squared Error.
        pub fn rmse(predictions: &[f64], targets: &[f64]) -> f64 {
            mse(predictions, targets).sqrt()
        }

        /// Computes Mean Absolute Error.
        pub fn mae(predictions: &[f64], targets: &[f64]) -> f64 {
            assert_eq!(predictions.len(), targets.len(), "Length mismatch");
            if predictions.is_empty() {
                return 0.0;
            }
            predictions
                .iter()
                .zip(targets)
                .map(|(p, t)| (p - t).abs())
                .sum::<f64>()
                / predictions.len() as f64
        }

        /// Computes R-squared (coefficient of determination).
        pub fn r_squared(targets: &[f64], predictions: &[f64]) -> f64 {
            assert_eq!(targets.len(), predictions.len(), "Length mismatch");
            if targets.is_empty() {
                return 0.0;
            }

            let mean = targets.iter().sum::<f64>() / targets.len() as f64;
            let ss_tot: f64 = targets.iter().map(|y| (y - mean).powi(2)).sum();
            let ss_res: f64 = targets
                .iter()
                .zip(predictions)
                .map(|(y, yp)| (y - yp).powi(2))
                .sum();

            if ss_tot == 0.0 {
                return 1.0;
            }

            1.0 - (ss_res / ss_tot)
        }

        // ========== Tests for regression ==========
        #[cfg(test)]
        mod tests {
            use super::*;

            fn test_data() -> (Vec<f64>, Vec<f64>) {
                (
                    vec![1.0, 2.0, 3.0, 4.0, 5.0],
                    vec![1.1, 2.2, 2.9, 4.1, 4.9],
                )
            }

            #[test]
            fn test_mse_perfect() {
                let pred = vec![1.0, 2.0, 3.0];
                let target = vec![1.0, 2.0, 3.0];
                assert_eq!(mse(&pred, &target), 0.0);
            }

            #[test]
            fn test_mse_with_error() {
                let pred = vec![1.0, 2.0];
                let target = vec![1.0, 3.0];
                assert_eq!(mse(&pred, &target), 0.5);
            }

            #[test]
            fn test_mse_empty() {
                assert_eq!(mse(&[], &[]), 0.0);
            }

            #[test]
            fn test_rmse_relationship() {
                let (pred, target) = test_data();
                let mse_val = mse(&pred, &target);
                let rmse_val = rmse(&pred, &target);
                assert!((rmse_val.powi(2) - mse_val).abs() < 0.0001);
            }

            #[test]
            fn test_mae_simple() {
                let pred = vec![1.0, 3.0, 5.0];
                let target = vec![2.0, 3.0, 4.0];
                let error = mae(&pred, &target);
                assert!((error - 2.0 / 3.0).abs() < 0.0001);
            }

            #[test]
            fn test_r_squared_perfect() {
                let target = vec![1.0, 2.0, 3.0];
                let pred = vec![1.0, 2.0, 3.0];
                assert_eq!(r_squared(&target, &pred), 1.0);
            }

            #[test]
            fn test_r_squared_constant_prediction() {
                let target = vec![1.0, 2.0, 3.0];
                let pred = vec![2.0, 2.0, 2.0];
                let r2 = r_squared(&target, &pred);
                assert!(r2 < 1.0 && r2 >= 0.0);
            }

            #[test]
            fn test_r_squared_constant_target() {
                let target = vec![5.0, 5.0, 5.0];
                let pred = vec![1.0, 2.0, 3.0];
                assert_eq!(r_squared(&target, &pred), 1.0);
            }

            #[test]
            #[should_panic(expected = "Length mismatch")]
            fn test_mse_length_mismatch_panic() {
                let _ = mse(&[1.0], &[1.0, 2.0]);
            }

            #[test]
            fn test_regression_workflow() -> Result<(), String> {
                let (pred, target) = test_data();
                let mse_val = mse(&pred, &target);
                let rmse_val = rmse(&pred, &target);
                let mae_val = mae(&pred, &target);
                let r2_val = r_squared(&target, &pred);

                assert!(mse_val > 0.0);
                assert!(rmse_val > 0.0);
                assert!(mae_val > 0.0);
                assert!(r2_val > 0.9);
                assert!(r2_val <= 1.0);

                Ok(())
            }
        }
    }
}

// ========== Module: data ==========

pub mod data {
    /// Normalizes data to [0, 1] range using min-max scaling.
    pub fn normalize(data: &[f64]) -> Vec<f64> {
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

    /// Standardizes data to zero mean and unit variance.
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
        fn test_normalize_range() {
            let data = vec![1.0, 2.0, 3.0, 4.0, 5.0];
            let norm = normalize(&data);

            assert_eq!(norm[0], 0.0);
            assert_eq!(norm[4], 1.0);

            for &x in &norm {
                assert!(x >= 0.0 && x <= 1.0);
            }
        }

        #[test]
        fn test_normalize_empty() {
            assert_eq!(normalize(&[]), vec![]);
        }

        #[test]
        fn test_normalize_constant() {
            let data = vec![5.0, 5.0, 5.0];
            let norm = normalize(&data);
            assert_eq!(norm, vec![0.0, 0.0, 0.0]);
        }

        #[test]
        fn test_standardize_zero_mean() {
            let data = vec![1.0, 2.0, 3.0, 4.0, 5.0];
            let std = standardize(&data);

            let mean = std.iter().sum::<f64>() / std.len() as f64;
            assert!(mean.abs() < 0.0001);
        }

        #[test]
        fn test_standardize_unit_variance() {
            let data = vec![1.0, 2.0, 3.0, 4.0, 5.0];
            let std = standardize(&data);

            let mean = std.iter().sum::<f64>() / std.len() as f64;
            let variance = std
                .iter()
                .map(|&x| (x - mean).powi(2))
                .sum::<f64>()
                / std.len() as f64;

            assert!((variance - 1.0).abs() < 0.0001);
        }
    }
}

// ========== Module: utils (private) ==========

mod utils {
    /// Validates that all values are finite.
    pub(crate) fn validate_finite(data: &[f64]) -> bool {
        data.iter().all(|&x| x.is_finite())
    }

    /// Computes mean of a slice.
    pub(crate) fn mean(data: &[f64]) -> f64 {
        if data.is_empty() {
            return 0.0;
        }
        data.iter().sum::<f64>() / data.len() as f64
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn test_validate_finite() {
            assert!(validate_finite(&[1.0, 2.0, 3.0]));
            assert!(!validate_finite(&[1.0, f64::NAN, 3.0]));
            assert!(!validate_finite(&[1.0, f64::INFINITY, 3.0]));
        }

        #[test]
        fn test_mean() {
            assert_eq!(mean(&[1.0, 2.0, 3.0]), 2.0);
            assert_eq!(mean(&[10.0]), 10.0);
            assert_eq!(mean(&[]), 0.0);
        }
    }
}

// ========== Re-exports for convenient API ==========

pub use metrics::classification::{accuracy, precision, recall, f1_score};
pub use metrics::regression::{mse, rmse, mae, r_squared};
pub use data::{normalize, standardize};

// ========== Main ==========

fn main() {
    println!("ML Metrics Library - Complete Example");
    println!("=====================================\n");

    // Classification example
    println!("Classification Metrics:");
    let tp = 85;
    let tn = 10;
    let fp = 3;
    let fn_ = 2;

    let acc = accuracy(tp, tn, fp, fn_);
    println!("  Accuracy: {:.2}%", acc * 100.0);

    if let (Ok(prec), Ok(rec)) = (precision(tp, fp), recall(tp, fn_)) {
        let f1 = f1_score(prec, rec);
        println!("  Precision: {:.2}%", prec * 100.0);
        println!("  Recall: {:.2}%", rec * 100.0);
        println!("  F1 Score: {:.2}%", f1 * 100.0);
    }

    // Regression example
    println!("\nRegression Metrics:");
    let predictions = vec![1.0, 2.0, 3.0, 4.0, 5.0];
    let targets = vec![1.1, 2.2, 2.9, 4.1, 4.9];

    let mse_val = mse(&predictions, &targets);
    let rmse_val = rmse(&predictions, &targets);
    let mae_val = mae(&predictions, &targets);
    let r2_val = r_squared(&targets, &predictions);

    println!("  MSE:  {:.4}", mse_val);
    println!("  RMSE: {:.4}", rmse_val);
    println!("  MAE:  {:.4}", mae_val);
    println!("  R²:   {:.4}", r2_val);

    // Data preprocessing example
    println!("\nData Preprocessing:");
    let original = vec![1.0, 5.0, 10.0, 15.0, 20.0];
    let normalized = normalize(&original);
    let standardized = standardize(&original);

    println!("  Original: {:?}", original);
    println!("  Normalized: {:?}", normalized.iter().map(|x| format!("{:.2}", x)).collect::<Vec<_>>());
    println!("  Standardized: {:?}", standardized.iter().map(|x| format!("{:.2}", x)).collect::<Vec<_>>());

    println!("\nAll tests can be run with: cargo test --lib");
}

// ========== Integration Test Example ==========
// (In a real project, this would be in tests/integration_test.rs)

#[cfg(test)]
mod integration_tests {
    use super::*;

    #[test]
    fn test_full_ml_pipeline() -> Result<(), Box<dyn std::error::Error>> {
        // Simulate a complete ML workflow
        let predictions = vec![0.8, 0.2, 0.9, 0.1, 0.7];
        let targets = vec![1.0, 0.0, 1.0, 0.0, 1.0];

        // Convert to binary predictions
        let binary_pred: Vec<u32> = predictions.iter().map(|&p| if p > 0.5 { 1 } else { 0 }).collect();
        let binary_targets: Vec<u32> = targets.iter().map(|&t| if t > 0.5 { 1 } else { 0 }).collect();

        // Count TP, TN, FP, FN
        let (tp, tn, fp, fn_) = binary_pred
            .iter()
            .zip(&binary_targets)
            .fold((0, 0, 0, 0), |(tp, tn, fp, fn_), (pred, target)| {
                match (pred, target) {
                    (1, 1) => (tp + 1, tn, fp, fn_),
                    (0, 0) => (tp, tn + 1, fp, fn_),
                    (1, 0) => (tp, tn, fp + 1, fn_),
                    (0, 1) => (tp, tn, fp, fn_ + 1),
                    _ => (tp, tn, fp, fn_),
                }
            });

        let acc = accuracy(tp, tn, fp, fn_);
        assert!(acc > 0.8);

        Ok(())
    }

    #[test]
    fn test_preprocessing_and_evaluation() -> Result<(), Box<dyn std::error::Error>> {
        let data = vec![10.0, 20.0, 30.0, 40.0, 50.0];
        let normalized = normalize(&data);
        let predictions = vec![0.0, 0.25, 0.5, 0.75, 1.0];

        let error = mse(&normalized, &predictions);
        assert!(error < 0.01);

        Ok(())
    }
}

// Solution 04: Documentation and Doc Tests
// Complete with comprehensive doc comments and examples

//! # ML Metrics Library
//!
//! A simple library for computing machine learning evaluation metrics.
//!
//! This module provides functions for classification and regression metrics,
//! with comprehensive documentation and examples.
//!
//! # Examples
//!
//! ```
//! let acc = ml_metrics::classify::accuracy(90, 5, 3, 2);
//! assert!((acc - 0.9368) < 0.001);
//! ```

pub mod classify {
    /// Computes accuracy from a confusion matrix.
    ///
    /// Accuracy = (TP + TN) / (TP + TN + FP + FN)
    ///
    /// # Arguments
    ///
    /// * `tp` - True Positives (correctly predicted positive)
    /// * `tn` - True Negatives (correctly predicted negative)
    /// * `fp` - False Positives (incorrectly predicted positive)
    /// * `fn_` - False Negatives (incorrectly predicted negative)
    ///
    /// # Returns
    ///
    /// The accuracy as a value between 0.0 and 1.0
    ///
    /// # Examples
    ///
    /// ```
    /// use ml_metrics::classify::accuracy;
    ///
    /// // Perfect predictions
    /// let acc = accuracy(50, 50, 0, 0);
    /// assert_eq!(acc, 1.0);
    ///
    /// // 90% accurate
    /// let acc = accuracy(45, 45, 5, 5);
    /// assert!((acc - 0.9) < 0.001);
    /// ```
    pub fn accuracy(tp: u32, tn: u32, fp: u32, fn_: u32) -> f64 {
        (tp + tn) as f64 / (tp + tn + fp + fn_) as f64
    }

    /// Computes precision (positive predictive value).
    ///
    /// Precision = TP / (TP + FP)
    /// Answers: "Of the items we predicted positive, how many were actually positive?"
    ///
    /// # Arguments
    ///
    /// * `tp` - True Positives
    /// * `fp` - False Positives
    ///
    /// # Returns
    ///
    /// `Ok(precision)` if tp + fp > 0, otherwise `Err`
    ///
    /// # Errors
    ///
    /// Returns an error if there are no positive predictions (tp + fp == 0)
    ///
    /// # Examples
    ///
    /// ```
    /// use ml_metrics::classify::precision;
    ///
    /// // 80% precision: 8 correct out of 10 predicted positive
    /// let prec = precision(8, 2).unwrap();
    /// assert!((prec - 0.8) < 0.001);
    ///
    /// // Error when no predictions made
    /// assert!(precision(0, 0).is_err());
    /// ```
    pub fn precision(tp: u32, fp: u32) -> Result<f64, String> {
        if tp + fp == 0 {
            Err("No positive predictions were made".to_string())
        } else {
            Ok(tp as f64 / (tp + fp) as f64)
        }
    }

    /// Computes recall (sensitivity, true positive rate).
    ///
    /// Recall = TP / (TP + FN)
    /// Answers: "Of the actual positive items, how many did we predict correctly?"
    ///
    /// # Arguments
    ///
    /// * `tp` - True Positives
    /// * `fn_` - False Negatives
    ///
    /// # Returns
    ///
    /// `Ok(recall)` if tp + fn_ > 0, otherwise `Err`
    ///
    /// # Errors
    ///
    /// Returns an error if there are no actual positive samples (tp + fn_ == 0)
    ///
    /// # Examples
    ///
    /// ```
    /// use ml_metrics::classify::recall;
    ///
    /// // 90% recall: caught 9 out of 10 actual positives
    /// let rec = recall(9, 1).unwrap();
    /// assert!((rec - 0.9) < 0.001);
    ///
    /// // Error when no positive samples exist
    /// assert!(recall(0, 0).is_err());
    /// ```
    pub fn recall(tp: u32, fn_: u32) -> Result<f64, String> {
        if tp + fn_ == 0 {
            Err("No positive samples exist".to_string())
        } else {
            Ok(tp as f64 / (tp + fn_) as f64)
        }
    }

    /// Computes the F1 score (harmonic mean of precision and recall).
    ///
    /// F1 = 2 * (Precision * Recall) / (Precision + Recall)
    ///
    /// Useful when you need a single metric balancing precision and recall.
    ///
    /// # Arguments
    ///
    /// * `precision` - Precision value (0.0 to 1.0)
    /// * `recall` - Recall value (0.0 to 1.0)
    ///
    /// # Returns
    ///
    /// The F1 score
    ///
    /// # Panics
    ///
    /// Panics if precision + recall == 0.0
    ///
    /// # Examples
    ///
    /// ```
    /// use ml_metrics::classify::f1_score;
    ///
    /// // Balanced precision and recall
    /// let f1 = f1_score(0.9, 0.9);
    /// assert!((f1 - 0.9) < 0.001);
    ///
    /// // When precision and recall differ
    /// let f1 = f1_score(0.8, 0.6);
    /// assert!((f1 - 0.6857) < 0.001);
    /// ```
    pub fn f1_score(precision: f64, recall: f64) -> f64 {
        if precision + recall == 0.0 {
            panic!("Cannot compute F1 score when precision + recall == 0");
        }
        2.0 * (precision * recall) / (precision + recall)
    }

    /// Computes precision, recall, and F1 score together.
    ///
    /// Convenience function to compute all three metrics at once from a confusion matrix.
    ///
    /// # Examples
    ///
    /// ```
    /// use ml_metrics::classify::detailed_metrics;
    ///
    /// let (prec, rec, f1) = detailed_metrics(80, 20).unwrap();
    /// assert!((prec - 0.8) < 0.001);
    /// assert!((rec - 0.8) < 0.001);
    /// assert!((f1 - 0.8) < 0.001);
    /// ```
    pub fn detailed_metrics(tp: u32, fp_and_fn: u32) -> Result<(f64, f64, f64), String> {
        let fp = fp_and_fn / 2;
        let fn_ = fp_and_fn - fp;

        let prec = precision(tp, fp)?;
        let rec = recall(tp, fn_)?;
        let f1 = f1_score(prec, rec);

        Ok((prec, rec, f1))
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn test_accuracy_perfect() {
            assert_eq!(accuracy(50, 50, 0, 0), 1.0);
        }

        #[test]
        fn test_accuracy_fifty_percent() {
            assert!((accuracy(50, 0, 50, 0) - 0.5).abs() < 0.001);
        }

        #[test]
        fn test_precision_ok() {
            let prec = precision(8, 2).unwrap();
            assert!((prec - 0.8).abs() < 0.001);
        }

        #[test]
        fn test_precision_err() {
            assert!(precision(0, 0).is_err());
        }

        #[test]
        fn test_recall_ok() {
            let rec = recall(9, 1).unwrap();
            assert!((rec - 0.9).abs() < 0.001);
        }

        #[test]
        fn test_recall_err() {
            assert!(recall(0, 0).is_err());
        }

        #[test]
        fn test_f1_score_balanced() {
            let f1 = f1_score(0.8, 0.8);
            assert!((f1 - 0.8).abs() < 0.001);
        }

        #[test]
        #[should_panic]
        fn test_f1_score_zero_panic() {
            f1_score(0.0, 0.0);
        }
    }
}

pub mod regress {
    /// Computes mean squared error.
    ///
    /// MSE = (1/n) * Σ(y_pred - y_true)²
    ///
    /// # Arguments
    ///
    /// * `predictions` - Predicted values
    /// * `targets` - Ground truth values
    ///
    /// # Returns
    ///
    /// Mean squared error (always >= 0)
    ///
    /// # Panics
    ///
    /// Panics if predictions and targets have different lengths
    ///
    /// # Examples
    ///
    /// ```
    /// use ml_metrics::regress::mse;
    ///
    /// // Perfect predictions
    /// let error = mse(&[1.0, 2.0, 3.0], &[1.0, 2.0, 3.0]);
    /// assert_eq!(error, 0.0);
    ///
    /// // With some error
    /// let error = mse(&[1.0, 2.0, 3.0], &[1.1, 2.1, 2.9]);
    /// assert!((error - 0.0067) < 0.001);
    /// ```
    pub fn mse(predictions: &[f64], targets: &[f64]) -> f64 {
        assert_eq!(
            predictions.len(),
            targets.len(),
            "Predictions and targets must have the same length"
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

    /// Computes root mean squared error.
    ///
    /// RMSE = √MSE
    ///
    /// Has the same units as the targets, making it more interpretable than MSE.
    ///
    /// # Examples
    ///
    /// ```
    /// use ml_metrics::regress::rmse;
    ///
    /// let error = rmse(&[1.0, 2.0], &[1.1, 2.2]);
    /// assert!((error - 0.1414) < 0.001);
    /// ```
    pub fn rmse(predictions: &[f64], targets: &[f64]) -> f64 {
        mse(predictions, targets).sqrt()
    }

    /// Computes mean absolute error.
    ///
    /// MAE = (1/n) * Σ|y_pred - y_true|
    ///
    /// More robust to outliers than MSE.
    ///
    /// # Examples
    ///
    /// ```
    /// use ml_metrics::regress::mae;
    ///
    /// let error = mae(&[1.0, 2.0, 3.0], &[1.2, 1.8, 3.5]);
    /// assert!((error - 0.2) < 0.001);
    /// ```
    pub fn mae(predictions: &[f64], targets: &[f64]) -> f64 {
        assert_eq!(
            predictions.len(),
            targets.len(),
            "Predictions and targets must have the same length"
        );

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
    ///
    /// R² = 1 - (SS_res / SS_tot)
    /// where SS_res = Σ(y_true - y_pred)² and SS_tot = Σ(y_true - mean(y_true))²
    ///
    /// R² ranges from 0 to 1 (can be negative for very bad models).
    /// Interpretation: R² = 0.9 means the model explains 90% of variance.
    ///
    /// # Examples
    ///
    /// ```
    /// use ml_metrics::regress::r_squared;
    ///
    /// // Perfect model
    /// let r2 = r_squared(&[1.0, 2.0, 3.0], &[1.0, 2.0, 3.0]);
    /// assert_eq!(r2, 1.0);
    ///
    /// // Good model
    /// let r2 = r_squared(&[1.0, 2.0, 3.0], &[1.1, 2.1, 2.9]);
    /// assert!(r2 > 0.9);
    /// ```
    pub fn r_squared(targets: &[f64], predictions: &[f64]) -> f64 {
        assert_eq!(
            targets.len(),
            predictions.len(),
            "Targets and predictions must have the same length"
        );

        if targets.is_empty() {
            return 0.0;
        }

        let mean_target = targets.iter().sum::<f64>() / targets.len() as f64;
        let ss_tot: f64 = targets.iter().map(|y| (y - mean_target).powi(2)).sum();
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

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn test_mse_perfect() {
            assert_eq!(mse(&[1.0, 2.0, 3.0], &[1.0, 2.0, 3.0]), 0.0);
        }

        #[test]
        fn test_mse_simple() {
            let error = mse(&[1.0, 3.0], &[2.0, 2.0]);
            assert!((error - 1.0).abs() < 0.001);
        }

        #[test]
        fn test_rmse_relationship() {
            let pred = vec![1.0, 2.0, 3.0];
            let target = vec![1.1, 2.1, 2.9];
            let mse_val = mse(&pred, &target);
            let rmse_val = rmse(&pred, &target);
            assert!((rmse_val.powi(2) - mse_val).abs() < 0.0001);
        }

        #[test]
        fn test_mae_simple() {
            let error = mae(&[1.0, 3.0, 5.0], &[2.0, 3.0, 4.0]);
            assert!((error - 2.0 / 3.0).abs() < 0.0001);
        }

        #[test]
        fn test_r_squared_perfect() {
            assert_eq!(r_squared(&[1.0, 2.0, 3.0], &[1.0, 2.0, 3.0]), 1.0);
        }

        #[test]
        fn test_r_squared_constant_target() {
            let r2 = r_squared(&[5.0, 5.0, 5.0], &[1.0, 2.0, 3.0]);
            assert_eq!(r2, 1.0);
        }
    }
}

fn main() {
    println!("ML Metrics Library - Solution 04");
    println!("=================================\n");

    // Classification example
    let tp = 85;
    let tn = 10;
    let fp = 3;
    let fn_ = 2;

    let acc = classify::accuracy(tp, tn, fp, fn_);
    println!("Classification Metrics:");
    println!("  Accuracy: {:.2}%", acc * 100.0);

    if let Ok(prec) = classify::precision(tp, fp) {
        if let Ok(rec) = classify::recall(tp, fn_) {
            let f1 = classify::f1_score(prec, rec);
            println!("  Precision: {:.2}%", prec * 100.0);
            println!("  Recall: {:.2}%", rec * 100.0);
            println!("  F1 Score: {:.2}%", f1 * 100.0);
        }
    }

    // Regression example
    let predictions = vec![1.0, 2.0, 3.0, 4.0, 5.0];
    let targets = vec![1.1, 2.2, 2.9, 4.1, 4.9];

    let mse = regress::mse(&predictions, &targets);
    let rmse = regress::rmse(&predictions, &targets);
    let mae = regress::mae(&predictions, &targets);
    let r2 = regress::r_squared(&targets, &predictions);

    println!("\nRegression Metrics:");
    println!("  MSE: {:.4}", mse);
    println!("  RMSE: {:.4}", rmse);
    println!("  MAE: {:.4}", mae);
    println!("  R²: {:.4}", r2);

    println!("\nRun doc tests with: rustc --test s04_documentation.rs && ./s04_documentation");
}

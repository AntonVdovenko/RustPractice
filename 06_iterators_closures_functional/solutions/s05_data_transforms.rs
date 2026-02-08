// Solution 05: Data Transforms - Real-World ML Pipeline

use std::collections::HashMap;

#[derive(Debug, Clone)]
struct ExperimentResult {
    id: usize,
    model_name: String,
    model_type: String,
    accuracy: f64,
    precision: f64,
    recall: f64,
    f1_score: f64,
    loss: f64,
    training_time_sec: f64,
    epoch: usize,
    batch_size: usize,
}

impl ExperimentResult {
    fn new(
        id: usize,
        model_name: String,
        model_type: String,
        accuracy: f64,
        precision: f64,
        recall: f64,
        f1_score: f64,
        loss: f64,
        training_time_sec: f64,
        epoch: usize,
        batch_size: usize,
    ) -> Self {
        ExperimentResult {
            id,
            model_name,
            model_type,
            accuracy,
            precision,
            recall,
            f1_score,
            loss,
            training_time_sec,
            epoch,
            batch_size,
        }
    }
}

fn exercise_1_filter_by_accuracy() {
    let results = vec![
        ExperimentResult::new(1, "CNN-1".into(), "CNN".into(), 0.92, 0.90, 0.94, 0.92, 0.15, 120.5, 10, 32),
        ExperimentResult::new(2, "CNN-2".into(), "CNN".into(), 0.88, 0.85, 0.90, 0.87, 0.22, 125.0, 10, 32),
        ExperimentResult::new(3, "RNN-1".into(), "RNN".into(), 0.89, 0.87, 0.91, 0.89, 0.18, 140.0, 10, 16),
        ExperimentResult::new(4, "RNN-2".into(), "RNN".into(), 0.85, 0.83, 0.87, 0.85, 0.25, 135.0, 10, 16),
        ExperimentResult::new(5, "Transformer-1".into(), "Transformer".into(), 0.95, 0.94, 0.96, 0.95, 0.10, 200.0, 10, 64),
    ];

    let good_results: Vec<_> = results
        .iter()
        .filter(|r| r.accuracy >= 0.90)
        .cloned()
        .collect();

    assert_eq!(good_results.len(), 2);
    assert!(good_results.iter().all(|r| r.accuracy >= 0.90));

    let model_names: Vec<String> = results
        .iter()
        .filter(|r| r.accuracy >= 0.90)
        .map(|r| r.model_name.clone())
        .collect();

    assert_eq!(model_names, vec!["CNN-1", "Transformer-1"]);

    println!("✓ Exercise 1: Filter by accuracy threshold");
}

fn exercise_2_group_and_aggregate() {
    let results = vec![
        ExperimentResult::new(1, "CNN-1".into(), "CNN".into(), 0.92, 0.90, 0.94, 0.92, 0.15, 120.5, 10, 32),
        ExperimentResult::new(2, "CNN-2".into(), "CNN".into(), 0.88, 0.85, 0.90, 0.87, 0.22, 125.0, 10, 32),
        ExperimentResult::new(3, "CNN-3".into(), "CNN".into(), 0.90, 0.88, 0.92, 0.90, 0.18, 118.0, 10, 32),
        ExperimentResult::new(4, "RNN-1".into(), "RNN".into(), 0.89, 0.87, 0.91, 0.89, 0.18, 140.0, 10, 16),
        ExperimentResult::new(5, "RNN-2".into(), "RNN".into(), 0.85, 0.83, 0.87, 0.85, 0.25, 135.0, 10, 16),
        ExperimentResult::new(6, "Transformer-1".into(), "Transformer".into(), 0.95, 0.94, 0.96, 0.95, 0.10, 200.0, 10, 64),
    ];

    let mut by_model_type: HashMap<String, Vec<&ExperimentResult>> = HashMap::new();
    for result in &results {
        by_model_type
            .entry(result.model_type.clone())
            .or_insert_with(Vec::new)
            .push(result);
    }

    let mut avg_accuracy: Vec<(String, f64)> = by_model_type
        .iter()
        .map(|(model_type, experiments)| {
            let avg = experiments.iter().map(|r| r.accuracy).sum::<f64>() / experiments.len() as f64;
            (model_type.clone(), avg)
        })
        .collect();

    avg_accuracy.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());

    assert_eq!(avg_accuracy[0].0, "Transformer");
    assert!((avg_accuracy[0].1 - 0.95).abs() < 0.01);

    assert_eq!(avg_accuracy[1].0, "CNN");
    assert!((avg_accuracy[1].1 - 0.90).abs() < 0.01);

    println!("✓ Exercise 2: Group by model type and aggregate");
}

fn exercise_3_compute_statistics() {
    let results = vec![
        ExperimentResult::new(1, "Model-1".into(), "CNN".into(), 0.92, 0.90, 0.94, 0.92, 0.15, 120.5, 10, 32),
        ExperimentResult::new(2, "Model-2".into(), "CNN".into(), 0.88, 0.85, 0.90, 0.87, 0.22, 125.0, 10, 32),
        ExperimentResult::new(3, "Model-3".into(), "CNN".into(), 0.90, 0.88, 0.92, 0.90, 0.18, 118.0, 10, 32),
        ExperimentResult::new(4, "Model-4".into(), "CNN".into(), 0.91, 0.89, 0.93, 0.91, 0.16, 122.0, 10, 32),
    ];

    let accuracies: Vec<f64> = results.iter().map(|r| r.accuracy).collect();

    let min_acc = accuracies.iter().cloned().fold(f64::INFINITY, f64::min);
    let max_acc = accuracies.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let avg_acc = accuracies.iter().sum::<f64>() / accuracies.len() as f64;

    assert_eq!(min_acc, 0.88);
    assert_eq!(max_acc, 0.92);
    assert!((avg_acc - 0.9025).abs() < 0.0001);

    let variance = accuracies
        .iter()
        .map(|&x| (x - avg_acc).powi(2))
        .sum::<f64>()
        / accuracies.len() as f64;

    assert!(variance > 0.0);

    let best_f1 = results
        .iter()
        .max_by(|a, b| a.f1_score.partial_cmp(&b.f1_score).unwrap());

    assert_eq!(best_f1.map(|r| &r.model_name), Some(&"Model-1".to_string()));

    println!("✓ Exercise 3: Compute statistics");
}

fn exercise_4_complex_pipeline() {
    let results = vec![
        ExperimentResult::new(1, "CNN-1".into(), "CNN".into(), 0.92, 0.90, 0.94, 0.92, 0.15, 120.5, 10, 32),
        ExperimentResult::new(2, "CNN-2".into(), "CNN".into(), 0.88, 0.85, 0.90, 0.87, 0.22, 125.0, 10, 32),
        ExperimentResult::new(3, "RNN-1".into(), "RNN".into(), 0.89, 0.87, 0.91, 0.89, 0.18, 140.0, 10, 16),
        ExperimentResult::new(4, "RNN-2".into(), "RNN".into(), 0.85, 0.83, 0.87, 0.85, 0.25, 135.0, 10, 16),
        ExperimentResult::new(5, "Transformer-1".into(), "Transformer".into(), 0.95, 0.94, 0.96, 0.95, 0.10, 200.0, 10, 64),
    ];

    let pipeline_result: Vec<(String, f64, f64)> = results
        .iter()
        .filter(|r| r.accuracy >= 0.88)
        .map(|r| (r.model_name.clone(), r.accuracy, r.loss))
        .filter(|(_, _, loss)| *loss < 0.20)
        .collect();

    assert_eq!(pipeline_result.len(), 3);
    assert!(pipeline_result.iter().all(|(_, _, loss)| *loss < 0.20));

    println!("✓ Exercise 4: Complex pipeline");
}

fn exercise_5_sort_and_rank() {
    let results = vec![
        ExperimentResult::new(1, "CNN-1".into(), "CNN".into(), 0.92, 0.90, 0.94, 0.92, 0.15, 120.5, 10, 32),
        ExperimentResult::new(2, "CNN-2".into(), "CNN".into(), 0.88, 0.85, 0.90, 0.87, 0.22, 125.0, 10, 32),
        ExperimentResult::new(3, "RNN-1".into(), "RNN".into(), 0.89, 0.87, 0.91, 0.89, 0.18, 140.0, 10, 16),
        ExperimentResult::new(4, "Transformer-1".into(), "Transformer".into(), 0.95, 0.94, 0.96, 0.95, 0.10, 200.0, 10, 64),
        ExperimentResult::new(5, "RNN-2".into(), "RNN".into(), 0.85, 0.83, 0.87, 0.85, 0.25, 135.0, 10, 16),
    ];

    let mut top_results = results.clone();
    top_results.sort_by(|a, b| b.accuracy.partial_cmp(&a.accuracy).unwrap());

    let top_3: Vec<_> = top_results.iter().take(3).collect();

    assert_eq!(top_3[0].model_name, "Transformer-1");
    assert_eq!(top_3[1].model_name, "CNN-1");
    assert_eq!(top_3[2].model_name, "RNN-1");

    let ranked: Vec<String> = top_3
        .iter()
        .enumerate()
        .map(|(rank, r)| format!("#{}: {} (acc={:.3})", rank + 1, r.model_name, r.accuracy))
        .collect();

    assert_eq!(ranked[0], "#1: Transformer-1 (acc=0.950)");
    assert_eq!(ranked[1], "#2: CNN-1 (acc=0.920)");

    println!("✓ Exercise 5: Sort and rank");
}

fn exercise_6_metric_filtering() {
    let results = vec![
        ExperimentResult::new(1, "CNN-1".into(), "CNN".into(), 0.92, 0.90, 0.94, 0.92, 0.15, 120.5, 10, 32),
        ExperimentResult::new(2, "CNN-2".into(), "CNN".into(), 0.88, 0.85, 0.90, 0.87, 0.22, 125.0, 10, 32),
        ExperimentResult::new(3, "RNN-1".into(), "RNN".into(), 0.89, 0.87, 0.91, 0.89, 0.18, 140.0, 10, 16),
        ExperimentResult::new(4, "Transformer-1".into(), "Transformer".into(), 0.95, 0.94, 0.96, 0.95, 0.10, 200.0, 10, 64),
    ];

    let high_quality: Vec<_> = results
        .iter()
        .filter(|r| r.precision > 0.88 && r.recall > 0.92)
        .map(|r| r.model_name.clone())
        .collect();

    assert_eq!(high_quality.len(), 2);

    let mut f1_ranked: Vec<_> = results
        .iter()
        .filter(|r| r.f1_score >= 0.90)
        .map(|r| (r.model_name.clone(), r.f1_score))
        .collect();

    f1_ranked.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());

    assert_eq!(f1_ranked[0].0, "Transformer-1");
    assert_eq!(f1_ranked[1].0, "CNN-1");

    println!("✓ Exercise 6: Metric-specific filtering");
}

fn exercise_7_per_type_summary() {
    let results = vec![
        ExperimentResult::new(1, "CNN-1".into(), "CNN".into(), 0.92, 0.90, 0.94, 0.92, 0.15, 120.5, 10, 32),
        ExperimentResult::new(2, "CNN-2".into(), "CNN".into(), 0.88, 0.85, 0.90, 0.87, 0.22, 125.0, 10, 32),
        ExperimentResult::new(3, "CNN-3".into(), "CNN".into(), 0.90, 0.88, 0.92, 0.90, 0.18, 118.0, 10, 32),
        ExperimentResult::new(4, "RNN-1".into(), "RNN".into(), 0.89, 0.87, 0.91, 0.89, 0.18, 140.0, 10, 16),
        ExperimentResult::new(5, "RNN-2".into(), "RNN".into(), 0.85, 0.83, 0.87, 0.85, 0.25, 135.0, 10, 16),
    ];

    let mut by_type: HashMap<String, Vec<&ExperimentResult>> = HashMap::new();
    for r in &results {
        by_type
            .entry(r.model_type.clone())
            .or_insert_with(Vec::new)
            .push(r);
    }

    let mut summaries: Vec<(String, f64, f64, usize)> = by_type
        .iter()
        .map(|(model_type, experiments)| {
            let avg_acc = experiments.iter().map(|r| r.accuracy).sum::<f64>() / experiments.len() as f64;
            let avg_loss = experiments.iter().map(|r| r.loss).sum::<f64>() / experiments.len() as f64;
            let count = experiments.len();
            (model_type.clone(), avg_acc, avg_loss, count)
        })
        .collect();

    summaries.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());

    assert_eq!(summaries[0].0, "CNN");
    assert!(summaries[0].1 > 0.89 && summaries[0].1 < 0.91);

    println!("✓ Exercise 7: Per-model-type summary");
}

fn exercise_8_outlier_detection() {
    let results = vec![
        ExperimentResult::new(1, "Model-1".into(), "CNN".into(), 0.92, 0.90, 0.94, 0.92, 0.15, 120.5, 10, 32),
        ExperimentResult::new(2, "Model-2".into(), "CNN".into(), 0.88, 0.85, 0.90, 0.87, 0.22, 125.0, 10, 32),
        ExperimentResult::new(3, "Model-3".into(), "CNN".into(), 0.45, 0.40, 0.50, 0.45, 0.85, 118.0, 10, 32),
        ExperimentResult::new(4, "Model-4".into(), "CNN".into(), 0.91, 0.89, 0.93, 0.91, 0.16, 122.0, 10, 32),
    ];

    let accuracies: Vec<f64> = results.iter().map(|r| r.accuracy).collect();
    let mean = accuracies.iter().sum::<f64>() / accuracies.len() as f64;
    let threshold = mean - 0.10;

    let outliers: Vec<_> = results
        .iter()
        .filter(|r| r.accuracy < threshold)
        .map(|r| r.model_name.clone())
        .collect();

    assert_eq!(outliers.len(), 1);
    assert_eq!(outliers[0], "Model-3");

    println!("✓ Exercise 8: Outlier detection");
}

fn exercise_9_efficiency_ranking() {
    let results = vec![
        ExperimentResult::new(1, "CNN-1".into(), "CNN".into(), 0.92, 0.90, 0.94, 0.92, 0.15, 120.5, 10, 32),
        ExperimentResult::new(2, "CNN-2".into(), "CNN".into(), 0.88, 0.85, 0.90, 0.87, 0.22, 125.0, 10, 32),
        ExperimentResult::new(3, "RNN-1".into(), "RNN".into(), 0.89, 0.87, 0.91, 0.89, 0.18, 140.0, 10, 16),
        ExperimentResult::new(4, "Transformer-1".into(), "Transformer".into(), 0.95, 0.94, 0.96, 0.95, 0.10, 200.0, 10, 64),
    ];

    let mut efficiency_scores: Vec<(String, f64)> = results
        .iter()
        .map(|r| {
            let efficiency = r.accuracy / r.training_time_sec;
            (r.model_name.clone(), efficiency)
        })
        .collect();

    efficiency_scores.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());

    assert_eq!(efficiency_scores[0].0, "CNN-1");
    assert_eq!(efficiency_scores[3].0, "Transformer-1");

    println!("✓ Exercise 9: Efficiency ranking");
}

fn exercise_10_complete_workflow() {
    let results = vec![
        ExperimentResult::new(1, "CNN-1".into(), "CNN".into(), 0.92, 0.90, 0.94, 0.92, 0.15, 120.5, 10, 32),
        ExperimentResult::new(2, "CNN-2".into(), "CNN".into(), 0.88, 0.85, 0.90, 0.87, 0.22, 125.0, 10, 32),
        ExperimentResult::new(3, "CNN-3".into(), "CNN".into(), 0.90, 0.88, 0.92, 0.90, 0.18, 118.0, 10, 32),
        ExperimentResult::new(4, "RNN-1".into(), "RNN".into(), 0.89, 0.87, 0.91, 0.89, 0.18, 140.0, 10, 16),
        ExperimentResult::new(5, "RNN-2".into(), "RNN".into(), 0.85, 0.83, 0.87, 0.85, 0.25, 135.0, 10, 16),
        ExperimentResult::new(6, "Transformer-1".into(), "Transformer".into(), 0.95, 0.94, 0.96, 0.95, 0.10, 200.0, 10, 64),
    ];

    println!("\n--- Complete ML Workflow ---");

    let good_experiments: Vec<_> = results
        .iter()
        .filter(|r| r.accuracy >= 0.88)
        .cloned()
        .collect();

    println!("Good experiments (accuracy >= 0.88): {}", good_experiments.len());

    let mut by_type: HashMap<String, Vec<_>> = HashMap::new();
    for r in &good_experiments {
        by_type
            .entry(r.model_type.clone())
            .or_insert_with(Vec::new)
            .push(r);
    }

    let mut type_stats = Vec::new();
    for (model_type, experiments) in &by_type {
        let count = experiments.len();
        let avg_acc = experiments.iter().map(|r| r.accuracy).sum::<f64>() / count as f64;
        let avg_loss = experiments.iter().map(|r| r.loss).sum::<f64>() / count as f64;
        type_stats.push((model_type.clone(), count, avg_acc, avg_loss));
    }

    type_stats.sort_by(|a, b| b.2.partial_cmp(&a.2).unwrap());

    println!("\nPer-type statistics:");
    for (model_type, count, avg_acc, avg_loss) in &type_stats {
        println!(
            "  {}: {} experiments, avg_acc={:.3}, avg_loss={:.3}",
            model_type, count, avg_acc, avg_loss
        );
    }

    let top_model = good_experiments
        .iter()
        .max_by(|a, b| a.accuracy.partial_cmp(&b.accuracy).unwrap())
        .unwrap();

    println!("\nTop performer: {} (accuracy={:.3})", top_model.model_name, top_model.accuracy);

    let mut deployment_candidates: Vec<_> = good_experiments
        .iter()
        .map(|r| {
            let efficiency = r.accuracy / r.training_time_sec;
            (r.model_name.clone(), r.accuracy, r.training_time_sec, efficiency)
        })
        .collect();

    deployment_candidates.sort_by(|a, b| b.3.partial_cmp(&a.3).unwrap());

    println!("\nTop deployment candidates (by efficiency):");
    for (i, (name, acc, time, eff)) in deployment_candidates.iter().take(2).enumerate() {
        println!(
            "  {}. {} (acc={:.3}, time={:.1}s, efficiency={:.4})",
            i + 1,
            name,
            acc,
            time,
            eff
        );
    }

    println!("✓ Exercise 10: Complete ML workflow");
}

fn main() {
    println!("=== Data Transforms Solutions - Real-World ML Pipeline ===\n");

    exercise_1_filter_by_accuracy();
    exercise_2_group_and_aggregate();
    exercise_3_compute_statistics();
    exercise_4_complex_pipeline();
    exercise_5_sort_and_rank();
    exercise_6_metric_filtering();
    exercise_7_per_type_summary();
    exercise_8_outlier_detection();
    exercise_9_efficiency_ranking();
    exercise_10_complete_workflow();

    println!("\n✓ All data transform solutions completed!");
}

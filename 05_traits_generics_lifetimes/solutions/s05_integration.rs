/// Solution 05: Integration - Traits, Generics & Lifetimes
///
/// Complete solution for a ModelRegistry system combining all three concepts.
/// This demonstrates real-world Rust patterns for managing different types.

use std::fmt;

// ============================================================================
// Trait Definition
// ============================================================================

trait Model {
    fn train(&mut self);
    fn predict(&self, input: &[f64]) -> f64;
    fn accuracy(&self) -> f64;
    fn model_type(&self) -> &str;
    fn save(&self) -> String;
}

// ============================================================================
// Model Implementations
// ============================================================================

#[derive(Clone)]
struct NeuralNetwork {
    name: String,
    layers: u32,
    accuracy_score: f64,
}

impl Model for NeuralNetwork {
    fn train(&mut self) {
        self.accuracy_score = (self.accuracy_score + 0.02).min(1.0);
        println!("Training {}: accuracy now {:.2}%", self.name, self.accuracy_score * 100.0);
    }

    fn predict(&self, _input: &[f64]) -> f64 {
        0.5  // Dummy prediction
    }

    fn accuracy(&self) -> f64 {
        self.accuracy_score
    }

    fn model_type(&self) -> &str {
        "Neural Network"
    }

    fn save(&self) -> String {
        format!("NN[{}:{} layers]", self.name, self.layers)
    }
}

impl fmt::Display for NeuralNetwork {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "NeuralNetwork '{}': {} layers, accuracy {:.2}%",
            self.name,
            self.layers,
            self.accuracy_score * 100.0
        )
    }
}

#[derive(Clone)]
struct DecisionTree {
    name: String,
    depth: u32,
    accuracy_score: f64,
}

impl Model for DecisionTree {
    fn train(&mut self) {
        self.accuracy_score = (self.accuracy_score + 0.01).min(1.0);
        println!("Training {}: accuracy now {:.2}%", self.name, self.accuracy_score * 100.0);
    }

    fn predict(&self, _input: &[f64]) -> f64 {
        0.3  // Dummy prediction
    }

    fn accuracy(&self) -> f64 {
        self.accuracy_score
    }

    fn model_type(&self) -> &str {
        "Decision Tree"
    }

    fn save(&self) -> String {
        format!("DT[{}:depth={}]", self.name, self.depth)
    }
}

impl fmt::Display for DecisionTree {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "DecisionTree '{}': depth {}, accuracy {:.2}%",
            self.name,
            self.depth,
            self.accuracy_score * 100.0
        )
    }
}

#[derive(Clone)]
struct LinearRegression {
    name: String,
    coefficients: Vec<f64>,
    accuracy_score: f64,
}

impl Model for LinearRegression {
    fn train(&mut self) {
        self.accuracy_score = (self.accuracy_score + 0.015).min(1.0);
        println!("Training {}: accuracy now {:.2}%", self.name, self.accuracy_score * 100.0);
    }

    fn predict(&self, input: &[f64]) -> f64 {
        self.coefficients
            .iter()
            .zip(input.iter())
            .map(|(c, x)| c * x)
            .sum()
    }

    fn accuracy(&self) -> f64 {
        self.accuracy_score
    }

    fn model_type(&self) -> &str {
        "Linear Regression"
    }

    fn save(&self) -> String {
        format!("LR[{}:{} coeffs]", self.name, self.coefficients.len())
    }
}

impl fmt::Display for LinearRegression {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "LinearRegression '{}': {} coefficients, accuracy {:.2}%",
            self.name,
            self.coefficients.len(),
            self.accuracy_score * 100.0
        )
    }
}

// ============================================================================
// Generic Container
// ============================================================================

struct Container<T> {
    items: Vec<T>,
    name: String,
}

impl<T> Container<T> {
    fn new(name: &str) -> Self {
        Container {
            items: Vec::new(),
            name: name.to_string(),
        }
    }

    fn add(&mut self, item: T) {
        self.items.push(item);
    }

    fn get(&self, index: usize) -> Option<&T> {
        self.items.get(index)
    }

    fn len(&self) -> usize {
        self.items.len()
    }

    fn iter(&self) -> impl Iterator<Item = &T> {
        self.items.iter()
    }
}

impl<T: Clone> Container<T> {
    fn duplicate_at(&self, index: usize) -> Option<T> {
        self.items.get(index).cloned()
    }
}

impl<T: Model> Container<T> {
    fn best_model(&self) -> Option<&T> {
        self.items.iter().max_by(|a, b| {
            a.accuracy()
                .partial_cmp(&b.accuracy())
                .unwrap_or(std::cmp::Ordering::Equal)
        })
    }

    fn train_all(&mut self) {
        for model in &mut self.items {
            model.train();
        }
    }
}

// ============================================================================
// ModelRegistry with Trait Objects
// ============================================================================

struct ModelRegistry {
    models: Vec<Box<dyn Model>>,
    name: String,
}

impl ModelRegistry {
    fn new(name: &str) -> Self {
        ModelRegistry {
            models: Vec::new(),
            name: name.to_string(),
        }
    }

    fn register(&mut self, model: Box<dyn Model>) {
        self.models.push(model);
    }

    fn count(&self) -> usize {
        self.models.len()
    }

    fn list_models(&self) -> Vec<&str> {
        self.models.iter().map(|m| m.model_type()).collect()
    }

    fn best_accuracy(&self) -> Option<f64> {
        self.models
            .iter()
            .map(|m| m.accuracy())
            .max_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal))
    }

    fn find_model_by_type(&self, model_type: &str) -> Option<&dyn Model> {
        self.models
            .iter()
            .find(|m| m.model_type() == model_type)
            .map(|b| b.as_ref())
    }

    fn train_all(&mut self) {
        for model in &mut self.models {
            model.train();
        }
    }

    fn save_all(&self) -> Vec<String> {
        self.models.iter().map(|m| m.save()).collect()
    }
}

// ============================================================================
// Helper Functions with Lifetimes
// ============================================================================

fn find_model_by_type<'a>(registry: &'a ModelRegistry, model_type: &str) -> Option<&'a dyn Model> {
    registry.find_model_by_type(model_type)
}

struct Statistics<'a> {
    registry: &'a ModelRegistry,
}

impl<'a> Statistics<'a> {
    fn new(registry: &'a ModelRegistry) -> Self {
        Statistics { registry }
    }

    fn average_accuracy(&self) -> f64 {
        if self.registry.count() == 0 {
            return 0.0;
        }
        let total: f64 = self.registry.models.iter().map(|m| m.accuracy()).sum();
        total / self.registry.count() as f64
    }

    fn best_model(&self) -> Option<&dyn Model> {
        self.registry.models.iter().max_by(|a, b| {
            a.accuracy()
                .partial_cmp(&b.accuracy())
                .unwrap_or(std::cmp::Ordering::Equal)
        }).map(|b| b.as_ref())
    }

    fn report(&self) {
        println!("Registry: {}", self.registry.name);
        println!("  Models: {}", self.registry.count());
        println!("  Average accuracy: {:.2}%", self.average_accuracy() * 100.0);
        if let Some(best) = self.best_model() {
            println!("  Best: {} ({:.2}%)", best.model_type(), best.accuracy() * 100.0);
        }
    }
}

fn main() {
    println!("=== Model Registry System ===\n");

    println!("--- Creating Individual Models ---");
    let nn = NeuralNetwork {
        name: "ResNet50".to_string(),
        layers: 50,
        accuracy_score: 0.95,
    };

    let dt = DecisionTree {
        name: "RandomForest".to_string(),
        depth: 10,
        accuracy_score: 0.92,
    };

    let lr = LinearRegression {
        name: "LinearModel".to_string(),
        coefficients: vec![0.5, 0.3, 0.2],
        accuracy_score: 0.85,
    };

    println!("{}", nn);
    println!("{}", dt);
    println!("{}", lr);

    println!("\n--- Container with Generics ---");
    let mut neural_nets: Container<NeuralNetwork> = Container::new("Neural Networks");
    neural_nets.add(nn.clone());
    neural_nets.add(NeuralNetwork {
        name: "VGG16".to_string(),
        layers: 16,
        accuracy_score: 0.93,
    });

    println!("Container has {} models", neural_nets.len());
    println!(
        "Best model: {:?}",
        neural_nets.best_model().map(|m| &m.name)
    );

    println!("\n--- Model Registry with Trait Objects ---");
    let mut registry = ModelRegistry::new("Production Models");

    registry.register(Box::new(nn));
    registry.register(Box::new(dt));
    registry.register(Box::new(lr));
    registry.register(Box::new(NeuralNetwork {
        name: "MobileNet".to_string(),
        layers: 28,
        accuracy_score: 0.89,
    }));

    println!("Registered {} models:", registry.count());
    for model_type in registry.list_models() {
        println!("  - {}", model_type);
    }

    println!(
        "\nBest accuracy: {:.2}%",
        registry.best_accuracy().unwrap_or(0.0) * 100.0
    );

    println!("\n--- Training All Models ---");
    registry.train_all();

    println!("\n--- Finding Model by Type ---");
    if let Some(model) = find_model_by_type(&registry, "Neural Network") {
        println!("Found model type: {}", model.model_type());
    }

    println!("\n--- Statistics ---");
    let stats = Statistics::new(&registry);
    stats.report();

    println!("\n--- Saved Models ---");
    let saved = registry.save_all();
    for save_str in saved {
        println!("  {}", save_str);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_neural_network_model() {
        let mut nn = NeuralNetwork {
            name: "Test".to_string(),
            layers: 5,
            accuracy_score: 0.9,
        };
        assert_eq!(nn.model_type(), "Neural Network");
        assert_eq!(nn.accuracy(), 0.9);

        nn.train();
        assert!(nn.accuracy() > 0.9);
    }

    #[test]
    fn test_decision_tree_model() {
        let dt = DecisionTree {
            name: "Test".to_string(),
            depth: 5,
            accuracy_score: 0.85,
        };
        assert_eq!(dt.model_type(), "Decision Tree");
        assert_eq!(dt.accuracy(), 0.85);
    }

    #[test]
    fn test_linear_regression_predict() {
        let lr = LinearRegression {
            name: "Test".to_string(),
            coefficients: vec![2.0, 3.0],
            accuracy_score: 0.8,
        };
        let input = vec![1.0, 2.0];
        let prediction = lr.predict(&input);
        assert!((prediction - 8.0).abs() < 0.01);  // 2*1 + 3*2 = 8
    }

    #[test]
    fn test_container_basic() {
        let mut container: Container<NeuralNetwork> = Container::new("Test");
        assert_eq!(container.len(), 0);

        container.add(NeuralNetwork {
            name: "NN1".to_string(),
            layers: 5,
            accuracy_score: 0.9,
        });

        assert_eq!(container.len(), 1);
        assert!(container.get(0).is_some());
    }

    #[test]
    fn test_container_best_model() {
        let mut container: Container<NeuralNetwork> = Container::new("Test");
        container.add(NeuralNetwork {
            name: "NN1".to_string(),
            layers: 5,
            accuracy_score: 0.8,
        });
        container.add(NeuralNetwork {
            name: "NN2".to_string(),
            layers: 10,
            accuracy_score: 0.95,
        });

        let best = container.best_model().unwrap();
        assert!((best.accuracy() - 0.95).abs() < 0.01);
    }

    #[test]
    fn test_registry_basic() {
        let mut registry = ModelRegistry::new("Test");
        assert_eq!(registry.count(), 0);

        registry.register(Box::new(NeuralNetwork {
            name: "NN".to_string(),
            layers: 5,
            accuracy_score: 0.9,
        }));

        assert_eq!(registry.count(), 1);
    }

    #[test]
    fn test_registry_mixed_types() {
        let mut registry = ModelRegistry::new("Test");

        registry.register(Box::new(NeuralNetwork {
            name: "NN".to_string(),
            layers: 5,
            accuracy_score: 0.9,
        }));
        registry.register(Box::new(DecisionTree {
            name: "DT".to_string(),
            depth: 5,
            accuracy_score: 0.85,
        }));

        assert_eq!(registry.count(), 2);
        assert!((registry.best_accuracy().unwrap() - 0.9).abs() < 0.01);
    }

    #[test]
    fn test_registry_find_by_type() {
        let mut registry = ModelRegistry::new("Test");
        registry.register(Box::new(NeuralNetwork {
            name: "NN".to_string(),
            layers: 5,
            accuracy_score: 0.9,
        }));
        registry.register(Box::new(DecisionTree {
            name: "DT".to_string(),
            depth: 5,
            accuracy_score: 0.85,
        }));

        assert!(registry.find_model_by_type("Neural Network").is_some());
        assert!(registry.find_model_by_type("Decision Tree").is_some());
        assert!(registry.find_model_by_type("Unknown").is_none());
    }

    #[test]
    fn test_statistics() {
        let mut registry = ModelRegistry::new("Test");
        registry.register(Box::new(NeuralNetwork {
            name: "NN".to_string(),
            layers: 5,
            accuracy_score: 0.9,
        }));
        registry.register(Box::new(DecisionTree {
            name: "DT".to_string(),
            depth: 5,
            accuracy_score: 0.8,
        }));

        let stats = Statistics::new(&registry);
        let avg = stats.average_accuracy();
        assert!((avg - 0.85).abs() < 0.01);
    }

    #[test]
    fn test_display_formatting() {
        let nn = NeuralNetwork {
            name: "Test".to_string(),
            layers: 5,
            accuracy_score: 0.9,
        };
        let display_str = format!("{}", nn);
        assert!(display_str.contains("Test"));
        assert!(display_str.contains("Neural Network"));
    }
}

/// Exercise 05: Integration - Combining Traits, Generics & Lifetimes
///
/// In this capstone exercise, you'll build a real-world system that combines
/// traits, generics, and lifetimes. You'll create a ModelRegistry that can
/// store and manage different types of ML models.
///
/// This mimics what you might do in an ML framework where you have:
/// - Different model types (Neural Networks, Decision Trees, etc.)
/// - Different model configurations
/// - A registry to manage all models
///
/// Tasks:
/// 1. Create a Model trait with common methods
/// 2. Create multiple model structs (NeuralNetwork, DecisionTree, LinearRegression)
/// 3. Create a generic Container<T> struct with trait bounds
/// 4. Create a ModelRegistry that uses trait objects
/// 5. Implement complex methods with lifetimes
///
/// Run with: rustc e05_integration.rs && ./e05_integration

use std::fmt;

// TODO: Create a Model trait
//   Methods:
//   - fn train(&mut self);
//   - fn predict(&self, input: &[f64]) -> f64;
//   - fn accuracy(&self) -> f64;
//   - fn model_type(&self) -> &str;
//   - fn save(&self) -> String;  (return a string representation)

// TODO: Create a NeuralNetwork struct
//   Fields:
//   - name: String
//   - layers: u32
//   - accuracy_score: f64

// TODO: Create a DecisionTree struct
//   Fields:
//   - name: String
//   - depth: u32
//   - accuracy_score: f64

// TODO: Create a LinearRegression struct
//   Fields:
//   - name: String
//   - coefficients: Vec<f64>
//   - accuracy_score: f64

// TODO: Implement Model trait for all three types

// TODO: Implement Display trait for all types

// TODO: Create a generic Container<T> struct
//   Fields:
//   - items: Vec<T>
//   - name: String
//
//   Methods:
//   - fn new(name: &str) -> Self
//   - fn add(&mut self, item: T)
//   - fn get(&self, index: usize) -> Option<&T>
//   - fn len(&self) -> usize
//   - fn iter(&self) -> impl Iterator<Item = &T>
//
//   For T that implements Clone:
//   - fn duplicate_at(&self, index: usize) -> Option<T>
//
//   For T that implements Model:
//   - fn best_model(&self) -> Option<&T>
//   - fn train_all(&mut self)

// TODO: Create a ModelRegistry
//   This uses trait objects to store different model types
//   Fields:
//   - models: Vec<Box<dyn Model>>
//   - name: String
//
//   Methods:
//   - fn new(name: &str) -> Self
//   - fn register(&mut self, model: Box<dyn Model>)
//   - fn count(&self) -> usize
//   - fn list_models(&self) -> Vec<&str>
//   - fn best_accuracy(&self) -> Option<f64>
//   - fn find_model_by_type(&self, model_type: &str) -> Option<&dyn Model>
//   - fn train_all(&mut self)

// TODO: Create a function with lifetimes
//   fn find_model<'a>(registry: &'a ModelRegistry, name: &str) -> Option<&'a dyn Model>
//   - Searches through models to find one with a specific type
//   - Returns a reference that lives as long as the registry

// BONUS: Create a Statistics struct that:
//   - Holds summary stats about models in a registry
//   - Methods to compute average accuracy, find best/worst models
//   - Takes a reference to a ModelRegistry (uses lifetimes)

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
    println!("Best model: {:?}", neural_nets.best_model().map(|m| &m.name));

    println!("\n--- Model Registry with Trait Objects ---");
    let mut registry = ModelRegistry::new("Production Models");

    // Add different types of models!
    registry.register(Box::new(nn));
    registry.register(Box::new(dt));
    registry.register(Box::new(lr));
    registry.register(Box::new(NeuralNetwork {
        name: "MobileNet".to_string(),
        layers: 28,
        accuracy_score: 0.89,
    }));

    println!("\nRegistered {} models:", registry.count());
    for model_type in registry.list_models() {
        println!("  - {}", model_type);
    }

    println!("\nBest accuracy: {:.2}%", registry.best_accuracy().unwrap_or(0.0) * 100.0);

    println!("\n--- Training All Models ---");
    registry.train_all();

    println!("\n--- Finding Model by Type ---");
    if let Some(model) = find_model_by_type(&registry, "Neural Network") {
        println!("Found model: {}", model.model_type());
    }
}

// Helper function with lifetime
fn find_model_by_type<'a>(registry: &'a ModelRegistry, model_type: &str) -> Option<&'a dyn Model> {
    registry.find_model_by_type(model_type)
}

// Run tests with: rustc --test e05_integration.rs && ./e05_integration
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_neural_network_model() {
        let nn = NeuralNetwork {
            name: "Test".to_string(),
            layers: 5,
            accuracy_score: 0.9,
        };
        assert_eq!(nn.model_type(), "Neural Network");
        assert_eq!(nn.accuracy(), 0.9);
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
        assert_eq!(best.accuracy(), 0.95);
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
        assert_eq!(registry.best_accuracy(), Some(0.9));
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

// ============================================================================
// TODO: Implement everything below
// ============================================================================

// Trait Definition
trait Model {
    fn train(&mut self);
    fn predict(&self, input: &[f64]) -> f64;
    fn accuracy(&self) -> f64;
    fn model_type(&self) -> &str;
    fn save(&self) -> String;
}

// Model Implementations
#[derive(Clone)]
struct NeuralNetwork {
    name: String,
    layers: u32,
    accuracy_score: f64,
}

#[derive(Clone)]
struct DecisionTree {
    name: String,
    depth: u32,
    accuracy_score: f64,
}

#[derive(Clone)]
struct LinearRegression {
    name: String,
    coefficients: Vec<f64>,
    accuracy_score: f64,
}

// Container Implementation
struct Container<T> {
    items: Vec<T>,
    name: String,
}

// ModelRegistry Implementation
struct ModelRegistry {
    models: Vec<Box<dyn Model>>,
    name: String,
}

// TODO: Implement all the methods for these structs and traits!
// Start with the trait implementations, then the Container and Registry.

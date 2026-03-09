use std::collections::HashMap;

/// Manages output chaining between pipeline steps.
pub struct OutputChain {
    outputs: HashMap<String, String>,
}

impl OutputChain {
    pub fn new() -> Self {
        OutputChain {
            outputs: HashMap::new(),
        }
    }

    pub fn store(&mut self, step_id: &str, output: &str) {
        self.outputs.insert(step_id.to_string(), output.to_string());
    }

    pub fn get(&self, step_id: &str) -> Option<&str> {
        self.outputs.get(step_id).map(|s| s.as_str())
    }

    pub fn all(&self) -> &HashMap<String, String> {
        &self.outputs
    }
}

impl Default for OutputChain {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_store_and_retrieve() {
        let mut chain = OutputChain::new();
        chain.store("step-1", "hello world");
        assert_eq!(chain.get("step-1"), Some("hello world"));
    }

    #[test]
    fn test_retrieve_missing_key() {
        let chain = OutputChain::new();
        assert_eq!(chain.get("nonexistent"), None);
    }

    #[test]
    fn test_overwrite_value() {
        let mut chain = OutputChain::new();
        chain.store("step-1", "first");
        chain.store("step-1", "second");
        assert_eq!(chain.get("step-1"), Some("second"));
    }

    #[test]
    fn test_multiple_keys() {
        let mut chain = OutputChain::new();
        chain.store("step-1", "output-1");
        chain.store("step-2", "output-2");
        chain.store("step-3", "output-3");
        assert_eq!(chain.get("step-1"), Some("output-1"));
        assert_eq!(chain.get("step-2"), Some("output-2"));
        assert_eq!(chain.get("step-3"), Some("output-3"));
    }

    #[test]
    fn test_all_returns_complete_map() {
        let mut chain = OutputChain::new();
        chain.store("a", "1");
        chain.store("b", "2");
        let all = chain.all();
        assert_eq!(all.len(), 2);
        assert_eq!(all.get("a").map(|s| s.as_str()), Some("1"));
        assert_eq!(all.get("b").map(|s| s.as_str()), Some("2"));
    }

    #[test]
    fn test_default() {
        let chain = OutputChain::default();
        assert_eq!(chain.get("anything"), None);
        assert!(chain.all().is_empty());
    }

    #[test]
    fn test_empty_output() {
        let mut chain = OutputChain::new();
        chain.store("step-1", "");
        assert_eq!(chain.get("step-1"), Some(""));
    }
}

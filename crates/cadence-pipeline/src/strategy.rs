use cadence_models::FailureStrategy;

/// Resolved action to take when a step fails.
pub enum StrategyAction {
    /// Stop the pipeline immediately; mark remaining steps as skipped.
    StopPipeline,
    /// Skip the failed step and continue with the next.
    SkipStep,
    /// Retry the step up to `max_attempts` times before giving up.
    RetryStep { max_attempts: u32 },
}

/// Map a `FailureStrategy` to the concrete action the executor should take.
pub fn resolve_strategy(strategy: &FailureStrategy) -> StrategyAction {
    match strategy {
        FailureStrategy::Stop => StrategyAction::StopPipeline,
        FailureStrategy::Skip => StrategyAction::SkipStep,
        FailureStrategy::Retry => StrategyAction::RetryStep { max_attempts: 3 },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_resolve_stop() {
        let action = resolve_strategy(&FailureStrategy::Stop);
        assert!(matches!(action, StrategyAction::StopPipeline));
    }

    #[test]
    fn test_resolve_skip() {
        let action = resolve_strategy(&FailureStrategy::Skip);
        assert!(matches!(action, StrategyAction::SkipStep));
    }

    #[test]
    fn test_resolve_retry() {
        let action = resolve_strategy(&FailureStrategy::Retry);
        match action {
            StrategyAction::RetryStep { max_attempts } => {
                assert_eq!(max_attempts, 3);
            }
            _ => panic!("Expected RetryStep"),
        }
    }
}

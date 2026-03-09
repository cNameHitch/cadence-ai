use crate::chain::OutputChain;

/// Substitute `{step-id.output}` variables in a prompt template.
///
/// All known step outputs from the chain are replaced. Unresolved variables
/// (those matching the `{xxx.output}` pattern but not present in the chain)
/// are left as-is with a warning logged.
pub fn substitute(template: &str, chain: &OutputChain) -> String {
    let mut result = template.to_string();

    // Replace all known step outputs
    for (step_id, output) in chain.all() {
        let pattern = format!("{{{}.output}}", step_id);
        result = result.replace(&pattern, output);
    }

    // Warn about any remaining unresolved variables
    let mut remaining = result.as_str();
    while let Some(start) = remaining.find('{') {
        if let Some(end) = remaining[start..].find('}') {
            let var = &remaining[start + 1..start + end];
            if var.ends_with(".output") {
                tracing::warn!("Unresolved template variable: {{{}}}", var);
            }
            remaining = &remaining[start + end + 1..];
        } else {
            break;
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_substitute_known_variable() {
        let mut chain = OutputChain::new();
        chain.store("fetch", "some data");
        let result = substitute("Process: {fetch.output}", &chain);
        assert_eq!(result, "Process: some data");
    }

    #[test]
    fn test_substitute_multiple_variables() {
        let mut chain = OutputChain::new();
        chain.store("step1", "alpha");
        chain.store("step2", "beta");
        let result = substitute("{step1.output} and {step2.output}", &chain);
        assert_eq!(result, "alpha and beta");
    }

    #[test]
    fn test_substitute_unknown_variable_left_as_is() {
        let chain = OutputChain::new();
        let result = substitute("Value: {unknown.output}", &chain);
        assert_eq!(result, "Value: {unknown.output}");
    }

    #[test]
    fn test_substitute_mixed_known_and_unknown() {
        let mut chain = OutputChain::new();
        chain.store("known", "resolved");
        let result = substitute("{known.output} {missing.output}", &chain);
        assert_eq!(result, "resolved {missing.output}");
    }

    #[test]
    fn test_substitute_no_variables() {
        let chain = OutputChain::new();
        let result = substitute("plain text with no variables", &chain);
        assert_eq!(result, "plain text with no variables");
    }

    #[test]
    fn test_substitute_non_output_braces_ignored() {
        let chain = OutputChain::new();
        let result = substitute("some {json} data {here}", &chain);
        assert_eq!(result, "some {json} data {here}");
    }

    #[test]
    fn test_substitute_same_variable_multiple_times() {
        let mut chain = OutputChain::new();
        chain.store("data", "value");
        let result = substitute("{data.output} then {data.output}", &chain);
        assert_eq!(result, "value then value");
    }

    #[test]
    fn test_substitute_empty_output() {
        let mut chain = OutputChain::new();
        chain.store("empty", "");
        let result = substitute("before{empty.output}after", &chain);
        assert_eq!(result, "beforeafter");
    }

    #[test]
    fn test_substitute_with_hyphenated_step_id() {
        let mut chain = OutputChain::new();
        chain.store("my-step", "result");
        let result = substitute("Got: {my-step.output}", &chain);
        assert_eq!(result, "Got: result");
    }

    #[test]
    fn test_substitute_with_underscore_step_id() {
        let mut chain = OutputChain::new();
        chain.store("my_step", "result");
        let result = substitute("Got: {my_step.output}", &chain);
        assert_eq!(result, "Got: result");
    }
}

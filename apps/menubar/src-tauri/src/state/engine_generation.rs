#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct EngineGeneration(u64);

#[derive(Debug)]
pub(super) struct EngineGenerationTracker {
    current: EngineGeneration,
}

impl EngineGenerationTracker {
    pub(super) const fn new() -> Self {
        Self {
            current: EngineGeneration(0),
        }
    }

    pub(super) fn advance(&mut self) -> EngineGeneration {
        self.current = EngineGeneration(self.current.0.wrapping_add(1));
        self.current
    }

    pub(super) const fn is_current(&self, generation: EngineGeneration) -> bool {
        self.current.0 == generation.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn advance_returns_new_current_generation() {
        // Given
        let mut tracker = EngineGenerationTracker::new();

        // When
        let first = tracker.advance();
        let second = tracker.advance();

        // Then
        assert!(tracker.is_current(second));
        assert!(!tracker.is_current(first));
    }
}

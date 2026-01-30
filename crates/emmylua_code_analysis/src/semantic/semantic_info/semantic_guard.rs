#[derive(Debug, Copy, Clone)]
pub struct SemanticDeclGuard {
    level: i32,
}

impl SemanticDeclGuard {
    pub fn new(level: i32) -> Self {
        Self { level }
    }

    pub fn next_level(&self) -> Option<Self> {
        if self.level < 0 {
            return None;
        }

        Some(Self {
            level: self.level - 1,
        })
    }

    pub fn reached_limit(&self) -> bool {
        self.level < 0
    }
}

impl Default for SemanticDeclGuard {
    fn default() -> Self {
        Self::new(12)
    }
}

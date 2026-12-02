/// What a port carries
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PortKind {
    Gray,
    Color,
    /// Either; outputs of this kind follow the main input
    Any,
    Value,
}

impl PortKind {
    /// Whether an output of `self` natively feeds an input of `target`.
    pub fn connects_to(self, target: Self) -> bool {
        match (self, target) {
            (Self::Value, Self::Value) => true,
            (Self::Value, _) | (_, Self::Value) => false,
            (Self::Any, _) | (_, Self::Any) => true,
            (a, b) => a == b,
        }
    }
}

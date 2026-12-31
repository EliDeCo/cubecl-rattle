// use derive_more::Display;

/// An operator used in the intermediate representation
// #[derive(Debug, Clone, Copy, PartialEq, Eq, Display)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
// #[display(rename_all = "lowercase")]
pub enum Operator {
    // Arithmetic
    /// Add (+) operator
    Add,
    /// Sub (-) operator
    Sub,
    /// Mul (*) operator
    Mul,
    /// Div (/) operator
    Div,
    /// Rem (%) operator
    Rem,

    // Arithmetic Assign
    /// Add assign (+=) operator
    AddAssign,
    /// Sub assign (-=) operator
    SubAssign,
    /// Mul assign (*=) operator
    MulAssign,
    /// Div assign (/=) operator
    DivAssign,
    /// Rem assign (%=) operator
    RemAssign,

    // Comparison
    /// Equals (==) operator
    Eq,
    /// Not equal (!=) operator
    Ne,
    /// Less than (<) operator
    Lt,
    /// Less than equals (<=) operator
    Le,
    /// Greater than equal (>=) operator
    Ge,
    /// Greater than (>) operator
    Gt,

    // Boolean
    /// And (&&) operator
    And,
    /// Or (||) operator
    Or,
    /// Bitwise XOR (^) operator
    BitXor,
    /// Bitwise And (&) operator
    BitAnd,
    /// Bitwise Or (|) operator
    BitOr,

    // Boolean assign
    /// Bitwise xor assign (^=) operator
    BitXorAssign,
    /// Bitwise and assign (&=) operator
    BitAndAssign,
    /// Bitwise or assign (|=) operator
    BitOrAssign,

    /// Shift left (<<) operator
    Shl,
    /// Shift right (>>) operator
    Shr,
    /// Shift left assign (<<=) operator
    ShlAssign,
    /// Shift right assign (>>= operator)
    ShrAssign,

    // Unary
    /// Dereference operator (*)
    Deref,
    /// Not operator (!)
    Not,
    /// Negation unary operator (-)
    Neg,

    // Extra
    // #[display("as_deref")]
    AsDeref,
    // #[display("as_deref_mut")]
    AsDerefMut,
}

impl std::fmt::Display for Operator {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Operator::Add => f.write_str("add"),
            Operator::Sub => f.write_str("sub"),
            Operator::Mul => f.write_str("mul"),
            Operator::Div => f.write_str("div"),
            Operator::Rem => f.write_str("rem"),
            Operator::AddAssign => f.write_str("addassign"),
            Operator::SubAssign => f.write_str("subassign"),
            Operator::MulAssign => f.write_str("mulassign"),
            Operator::DivAssign => f.write_str("divassign"),
            Operator::RemAssign => f.write_str("remassign"),
            Operator::Eq => f.write_str("eq"),
            Operator::Ne => f.write_str("ne"),
            Operator::Lt => f.write_str("lt"),
            Operator::Le => f.write_str("le"),
            Operator::Ge => f.write_str("ge"),
            Operator::Gt => f.write_str("gt"),
            Operator::And => f.write_str("and"),
            Operator::Or => f.write_str("or"),
            Operator::BitXor => f.write_str("bitxor"),
            Operator::BitAnd => f.write_str("bitand"),
            Operator::BitOr => f.write_str("bitor"),
            Operator::BitXorAssign => f.write_str("bitxorassign"),
            Operator::BitAndAssign => f.write_str("bitandassign"),
            Operator::BitOrAssign => f.write_str("bitorassign"),
            Operator::Shl => f.write_str("shl"),
            Operator::Shr => f.write_str("shr"),
            Operator::ShlAssign => f.write_str("shlassign"),
            Operator::ShrAssign => f.write_str("shrassign"),
            Operator::Deref => f.write_str("deref"),
            Operator::Not => f.write_str("not"),
            Operator::Neg => f.write_str("neg"),
            Operator::AsDeref => f.write_str("as_deref"),
            Operator::AsDerefMut => f.write_str("as_deref_mut"),
        }
    }
}

impl Operator {
    /// Whether this is an assign op, aka whether the output is the same as the
    /// left hand side
    pub fn is_assign(&self) -> bool {
        matches!(
            self,
            Operator::AddAssign
                | Operator::SubAssign
                | Operator::MulAssign
                | Operator::DivAssign
                | Operator::RemAssign
                | Operator::BitXorAssign
                | Operator::BitAndAssign
                | Operator::BitOrAssign
                | Operator::ShlAssign
                | Operator::ShrAssign
        )
    }

    /// Whether this is a comparison op, which insert a hidden reference
    pub fn is_cmp(&self) -> bool {
        matches!(
            self,
            Operator::Eq | Operator::Ne | Operator::Lt | Operator::Le | Operator::Gt | Operator::Ge
        )
    }

    /// Get the expanded op name for this operation
    pub fn op_name(&self) -> String {
        if self.is_assign() {
            let name = self.to_string();
            format!("{}_assign", &name[..name.len() - 6])
        } else {
            self.to_string()
        }
    }
}

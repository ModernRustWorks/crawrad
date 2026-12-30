/// A value a statement carries as a parameter.
///
/// Dates, decimals and identifiers travel as text, in the form SQL writes them; the
/// statement says to the database what the text is.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    /// A whole number.
    Integer(i64),
    /// A floating point number.
    Real(f64),
    /// A text.
    Text(String),
    /// True or false.
    Bool(bool),
    /// Raw bytes.
    Bytes(Vec<u8>),
}

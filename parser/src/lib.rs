//!
//! ```rust
//! let source = " <lua source code> ";
//!
//! let block = match lua_parser::parse_str(&source) {
//!     Ok(block) => block,
//!     Err(err) => {
//!         println!("{}", err);
//!         return;
//!     }
//! };
//!
//! println!("AST:\n{:#?}", block);
//! ```

mod error;
mod expression;
mod parser_expanded;
mod statement;
use parser_expanded as parser;
mod spannedstring;

// re-exports
pub use spannedstring::SpannedString;

pub use lua_tokenizer::FloatType;
pub use lua_tokenizer::IntOrFloat;
pub use lua_tokenizer::IntType;
pub use lua_tokenizer::Span;
pub use lua_tokenizer::Token;

pub use error::InvalidToken;
pub use error::ParseError;
pub use error::TokenizeError;

pub use expression::ExprBinary;
pub use expression::ExprBinaryData;
pub use expression::ExprBool;
pub use expression::ExprFunction;
pub use expression::ExprFunctionCall;
pub use expression::ExprIdent;
pub use expression::ExprNil;
pub use expression::ExprNumeric;
pub use expression::ExprString;
pub use expression::ExprTable;
pub use expression::ExprTableIndex;
pub use expression::ExprUnary;
pub use expression::ExprUnaryData;
pub use expression::ExprVariadic;
pub use expression::Expression;
pub use expression::FunctionCallArguments;
pub use expression::ParameterList;
pub use expression::TableField;
pub use expression::TableFieldKeyValue;
pub use expression::TableFieldNameValue;
pub use expression::TableFieldValue;

pub use statement::AttName;
pub use statement::Attrib;
pub use statement::Block;
pub use statement::FunctionName;
pub use statement::ReturnStatement;
pub use statement::Statement;
pub use statement::StmtAssignment;
pub use statement::StmtBreak;
pub use statement::StmtDo;
pub use statement::StmtElseIf;
pub use statement::StmtFor;
pub use statement::StmtForGeneric;
pub use statement::StmtFunctionCall;
pub use statement::StmtFunctionDefinition;
pub use statement::StmtFunctionDefinitionLocal;
pub use statement::StmtGoto;
pub use statement::StmtIf;
pub use statement::StmtLabel;
pub use statement::StmtLocalDeclaration;
pub use statement::StmtNone;
pub use statement::StmtRepeat;
pub use statement::StmtWhile;

pub use lua_tokenizer::Tokenizer;

pub use parser::ChunkOrExpressionsContext as Context;
pub use parser::Parser;

/// for interpreter to handle both chunk and expression
#[derive(Debug, Clone)]
pub enum ChunkOrExpressions {
    Chunk(Block),
    Expressions(Vec<Expression>),
}

/// parse lua source code to AST
pub fn parse_str(source: &str) -> Result<Block, ParseError> {
    parse_bytes(source.as_bytes())
}

/// parse lua source code to AST
pub fn parse_bytes(source: &[u8]) -> Result<Block, ParseError> {
    let mut context = Context::new(());
    for token in Tokenizer::from_bytes(source) {
        let token = token.map_err(ParseError::TokenizeError)?;
        if let Err(err) = context.feed(token) {
            return Err(parse_error(err, context.expected_token_str()));
        }
    }

    let expected = context.expected_token_str();
    let results = context
        .accept_all()
        .map_err(|err| parse_error(err, expected))?;
    // Calls can also be expressions in the REPL. Only count complete chunks here.
    let mut blocks = results.filter_map(|(result, _)| match result {
        ChunkOrExpressions::Chunk(block) => Some(block),
        ChunkOrExpressions::Expressions(_) => None,
    });
    let block = blocks.next().ok_or(ParseError::Ambiguous)?;
    if blocks.next().is_some() {
        return Err(ParseError::Ambiguous);
    }
    Ok(block)
}

fn parse_error(
    err: parser::ParseError,
    (terms, nonterms): (
        impl Iterator<Item = &'static str>,
        impl Iterator<Item = &'static str>,
    ),
) -> ParseError {
    use rusty_lr::parser::nondeterministic::ParseErrorBranch;
    for branch in err.branch_errors {
        if let ParseErrorBranch::ReduceAction { source, .. } = branch {
            return source;
        }
    }
    ParseError::InvalidToken(InvalidToken {
        token: err.term.into_term(),
        expected: terms.collect(),
        expected_nonterm: nonterms.collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_table_constructor_with_trailing_field_separator() {
        let source = r#"
            local a = {}
            local b = { 1, 2, }
            local c = { name = "lua"; [1] = true; }
        "#;

        assert!(crate::parse_str(source).is_ok());
    }

    #[test]
    fn parses_method_names_variadic_parameters_and_mixed_fields() {
        let block =
            parse_str("function a.b:c(x, y, ...) return {x; y, [1] = 2;}, ... end").unwrap();
        let Statement::FunctionDefinition(f) = &block.statements[0] else {
            panic!()
        };
        assert_eq!(f.name.names.len(), 2);
        assert_eq!(f.name.colon.as_ref().unwrap().as_str(), "c");
        assert_eq!(f.body.parameters.names.len(), 2);
        assert!(f.body.parameters.variadic);
        let values = &f.body.block.return_statement.as_ref().unwrap().values;
        assert!(
            matches!(values.as_slice(), [Expression::Table(table), Expression::Variadic(_)]
            if table.fields.len() == 3)
        );
    }

    #[test]
    fn rejects_missing_list_items() {
        for source in [
            "return {,}",
            "return {x;;}",
            "f(x,)",
            "local x, = 1",
            "a, = 1",
            "function f(x,) end",
        ] {
            assert!(parse_str(source).is_err(), "{source}");
        }
    }

    #[test]
    fn preserves_both_repl_interpretations_of_a_call() {
        let mut ctx = Context::new(());
        for token in Tokenizer::from_bytes(b"a:b(1, 2)") {
            ctx.feed(token.unwrap()).unwrap();
        }
        let results: Vec<_> = ctx.accept_all().unwrap().map(|(value, _)| value).collect();
        assert_eq!(results.len(), 2);
        assert!(results
            .iter()
            .any(|v| matches!(v, ChunkOrExpressions::Chunk(_))));
        assert!(results
            .iter()
            .any(|v| matches!(v, ChunkOrExpressions::Expressions(_))));
    }

    #[test]
    fn reports_invalid_attributes_at_eof_and_before_an_initializer() {
        for source in ["local x <bad>", "local x <bad> = 1"] {
            assert!(
                matches!(parse_str(source), Err(ParseError::UnknownAttribute(name)) if name.as_str() == "bad")
            );
        }
    }

    #[test]
    fn keeps_power_right_associative_and_multiplication_above_addition() {
        let block = parse_str("a, b = 1 + 2 * 3, 4 ^ 5 ^ 6").unwrap();
        let Statement::Assignment(assignment) = &block.statements[0] else {
            panic!()
        };
        assert_eq!(assignment.lhs.len(), 2);
        let [Expression::Binary(ExprBinary::Add(sum)), Expression::Binary(ExprBinary::Pow(power))] =
            assignment.rhs.as_slice()
        else {
            panic!()
        };
        assert!(matches!(&*sum.rhs, Expression::Binary(ExprBinary::Mul(_))));
        assert!(matches!(
            &*power.rhs,
            Expression::Binary(ExprBinary::Pow(_))
        ));
    }
}

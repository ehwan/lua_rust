// ================================User Codes Begin================================
use crate::expression;
use crate::statement;
use crate::ChunkOrExpressions;
use crate::Expression;
use crate::ParseError as LuaParseError;
use crate::Span;
use crate::SpannedString;
use crate::Statement;
use lua_tokenizer::Token;
use lua_tokenizer::TokenType;
macro_rules! new_binary_node {
    ($variant:ident, $op:ident, $lhs:ident, $rhs:ident) => {{
        let span = $lhs.span().merge_ordered(&$rhs.span());
        let span_op = $op.span();
        let binary_data = expression::ExprBinaryData::new($lhs, $rhs, span, span_op);
        Expression::Binary(expression::ExprBinary::$variant(binary_data))
    }};
}
macro_rules! new_unary_node {
    ($variant:ident, $op:ident, $lhs:ident) => {{
        let span = $op.span().merge_ordered(&$lhs.span());
        let span_op = $op.span();
        let unary_data = expression::ExprUnaryData::new($lhs, span, span_op);
        Expression::Unary(expression::ExprUnary::$variant(unary_data))
    }};
}

// =================================User Codes End=================================
/*
====================================Grammar=====================================

# of terminal classes: 58
# of states: 224

0: ChunkOrExpressions -> Block
1: ChunkOrExpressions -> ExpList1
2: Block -> Statement* ReturnStatement?
3: Statement -> semicolon
4: Statement -> VarList equal ExpList1
5: Statement -> FunctionCall
6: Statement -> coloncolon ident coloncolon
7: Statement -> break_
8: Statement -> goto_ ident
9: Statement -> do_ Block end_
10: Statement -> while_ Exp do_ Block end_
11: Statement -> repeat_ Block until_ Exp
12: Statement -> if_ Exp then_ Block ElseIf* (else_, Block)? end_
13: Statement -> for_ ident equal Exp comma Exp (comma, Exp)? do_ Block end_
14: Statement -> for_ NameList in_ ExpList1 do_ Block end_
15: Statement -> function_ FuncName FuncBody
16: Statement -> local_ function_ ident FuncBody
17: Statement -> local_ AttNameList (equal, ExpList1)?
18: ElseIf -> elseif_ Exp then_ Block
19: ReturnStatement -> return_ ExpList0 semicolon?
20: Var -> ident
21: Var -> PrefixExp lbracket Exp rbracket
22: Var -> PrefixExp dot ident
23: PrefixExp -> Var
24: PrefixExp -> FunctionCall
25: PrefixExp -> lparen Exp rparen
26: FunctionCall -> PrefixExp Args
27: FunctionCall -> PrefixExp colon ident Args
28: Args -> lparen ExpList0 rparen
29: Args -> TableConstructor
30: Args -> string_literal
31: VarList -> VarList comma Var
32: VarList -> Var
33: ExpList1 -> ExpList1 comma Exp
34: ExpList1 -> Exp
35: ExpList0 -> ExpList1
36: ExpList0 ->
37: NameList -> NameList comma ident
38: NameList -> ident
39: AttName -> ident Attrib
40: AttNameList -> AttNameList comma AttName
41: AttNameList -> AttName
42: Attrib -> less ident greater
43: Attrib ->
44: Exp -> numeric_literal
45: Exp -> nil
46: Exp -> string_literal
47: Exp -> bool_
48: Exp -> dotdotdot
49: Exp -> FunctionDef
50: Exp -> PrefixExp
51: Exp -> TableConstructor
52: Exp -> not_ Exp
53: Exp -> hash Exp
54: Exp -> minus Exp
55: Exp -> plus Exp
56: Exp -> tilde Exp
57: Exp -> Exp asterisk Exp
58: Exp -> Exp slash Exp
59: Exp -> Exp slashslash Exp
60: Exp -> Exp percent Exp
61: Exp -> Exp plus Exp
62: Exp -> Exp minus Exp
63: Exp -> Exp dotdot Exp
64: Exp -> Exp lessless Exp
65: Exp -> Exp greatergreater Exp
66: Exp -> Exp ampersand Exp
67: Exp -> Exp tilde Exp
68: Exp -> Exp pipe Exp
69: Exp -> Exp less Exp
70: Exp -> Exp lessequal Exp
71: Exp -> Exp greater Exp
72: Exp -> Exp greaterequal Exp
73: Exp -> Exp tildeequal Exp
74: Exp -> Exp equalequal Exp
75: Exp -> Exp and_ Exp
76: Exp -> Exp or_ Exp
77: Exp -> Exp caret Exp
78: TableConstructor -> lbrace FieldList rbrace
79: FieldList -> FieldList1
80: FieldList -> FieldList1 comma
81: FieldList -> FieldList1 semicolon
82: FieldList ->
83: FieldList1 -> FieldList1 comma Field
84: FieldList1 -> FieldList1 semicolon Field
85: FieldList1 -> Field
86: Field -> lbracket Exp rbracket equal Exp
87: Field -> ident equal Exp
88: Field -> Exp
89: FunctionDef -> function_ FuncBody
90: FuncBody -> lparen ParList? rparen Block end_
91: FuncName1 -> FuncName1 dot ident
92: FuncName1 -> ident
93: FuncName -> FuncName1 colon ident
94: FuncName -> FuncName1
95: ParList -> NameList (comma, dotdotdot)?
96: ParList -> dotdotdot
97: Statement+ -> Statement
98: Statement+ -> Statement+ Statement
99: Statement* -> Statement+
100: Statement* ->
101: ReturnStatement? -> ReturnStatement
102: ReturnStatement? ->
103: ElseIf+ -> ElseIf
104: ElseIf+ -> ElseIf+ ElseIf
105: ElseIf* -> ElseIf+
106: ElseIf* ->
107: (else_, Block) -> else_ Block
108: (else_, Block)? -> (else_, Block)
109: (else_, Block)? ->
110: (comma, Exp) -> comma Exp
111: (comma, Exp)? -> (comma, Exp)
112: (comma, Exp)? ->
113: (equal, ExpList1) -> equal ExpList1
114: (equal, ExpList1)? -> (equal, ExpList1)
115: (equal, ExpList1)? ->
116: semicolon? -> semicolon
117: semicolon? ->
118: ParList? -> ParList
119: ParList? ->
120: (comma, dotdotdot) -> comma dotdotdot
121: (comma, dotdotdot)? -> (comma, dotdotdot)
122: (comma, dotdotdot)? ->
123: Augmented -> VirtualStart(0) ChunkOrExpressions eof

*/
// =============================Generated Codes Begin==============================
#[allow(non_camel_case_types, dead_code)]
pub type ChunkOrExpressionsContext = ::rusty_lr::parser::nondeterministic::Context<
    Parser,
    Data,
    ChunkOrExpressionsExtracter,
    u8,
    2usize,
>;
#[allow(non_camel_case_types, dead_code)]
pub type Rule = ::rusty_lr::production::Production<TerminalClasses, NonTerminals>;
#[allow(non_camel_case_types, dead_code)]
pub type Tables = ::rusty_lr::parser::table::DenseFlatTables<
    TerminalClasses,
    NonTerminals,
    ::rusty_lr::parser::table::ArrayVec<u8, 2usize>,
    u8,
>;
#[allow(non_camel_case_types, dead_code)]
pub type ParseError = ::rusty_lr::parser::nondeterministic::ParseError<
    Token,
    ::rusty_lr::DefaultLocation,
    LuaParseError,
>;
/// A enum that represents terminal classes
#[allow(non_camel_case_types, dead_code)]
#[derive(
    Clone,
    Copy,
    std::hash::Hash,
    std::cmp::PartialEq,
    std::cmp::Eq,
    std::cmp::PartialOrd,
    std::cmp::Ord,
)]
#[repr(usize)]
pub enum TerminalClasses {
    ident,
    string_literal,
    numeric_literal,
    nil,
    bool_,
    plus,
    minus,
    asterisk,
    slash,
    percent,
    caret,
    hash,
    ampersand,
    tilde,
    pipe,
    lessless,
    greatergreater,
    slashslash,
    equalequal,
    tildeequal,
    lessequal,
    greaterequal,
    less,
    greater,
    equal,
    lparen,
    rparen,
    lbrace,
    rbrace,
    lbracket,
    rbracket,
    coloncolon,
    semicolon,
    colon,
    comma,
    dot,
    dotdot,
    dotdotdot,
    and_,
    break_,
    do_,
    else_,
    elseif_,
    end_,
    for_,
    function_,
    goto_,
    if_,
    in_,
    local_,
    not_,
    or_,
    repeat_,
    return_,
    then_,
    until_,
    while_,
    __rustylr_other_terminals,
    error,
    eof,
    VirtualStart0,
}
impl TerminalClasses {
    #[inline]
    pub fn from_usize(value: usize) -> Self {
        debug_assert!(
            value < 61usize,
            "Terminal class index {} is out of bounds (max {})",
            value,
            61usize
        );
        unsafe { ::std::mem::transmute(value) }
    }
}
impl ::rusty_lr::parser::terminalclass::TerminalClass for TerminalClasses {
    type Term = Token;
    const ERROR: Self = Self::error;
    const EOF: Self = Self::eof;
    fn as_str(&self) -> &'static str {
        match self {
            TerminalClasses::ident => "ident",
            TerminalClasses::string_literal => "string_literal",
            TerminalClasses::numeric_literal => "numeric_literal",
            TerminalClasses::nil => "nil",
            TerminalClasses::bool_ => "bool_",
            TerminalClasses::plus => "plus",
            TerminalClasses::minus => "minus",
            TerminalClasses::asterisk => "asterisk",
            TerminalClasses::slash => "slash",
            TerminalClasses::percent => "percent",
            TerminalClasses::caret => "caret",
            TerminalClasses::hash => "hash",
            TerminalClasses::ampersand => "ampersand",
            TerminalClasses::tilde => "tilde",
            TerminalClasses::pipe => "pipe",
            TerminalClasses::lessless => "lessless",
            TerminalClasses::greatergreater => "greatergreater",
            TerminalClasses::slashslash => "slashslash",
            TerminalClasses::equalequal => "equalequal",
            TerminalClasses::tildeequal => "tildeequal",
            TerminalClasses::lessequal => "lessequal",
            TerminalClasses::greaterequal => "greaterequal",
            TerminalClasses::less => "less",
            TerminalClasses::greater => "greater",
            TerminalClasses::equal => "equal",
            TerminalClasses::lparen => "lparen",
            TerminalClasses::rparen => "rparen",
            TerminalClasses::lbrace => "lbrace",
            TerminalClasses::rbrace => "rbrace",
            TerminalClasses::lbracket => "lbracket",
            TerminalClasses::rbracket => "rbracket",
            TerminalClasses::coloncolon => "coloncolon",
            TerminalClasses::semicolon => "semicolon",
            TerminalClasses::colon => "colon",
            TerminalClasses::comma => "comma",
            TerminalClasses::dot => "dot",
            TerminalClasses::dotdot => "dotdot",
            TerminalClasses::dotdotdot => "dotdotdot",
            TerminalClasses::and_ => "and_",
            TerminalClasses::break_ => "break_",
            TerminalClasses::do_ => "do_",
            TerminalClasses::else_ => "else_",
            TerminalClasses::elseif_ => "elseif_",
            TerminalClasses::end_ => "end_",
            TerminalClasses::for_ => "for_",
            TerminalClasses::function_ => "function_",
            TerminalClasses::goto_ => "goto_",
            TerminalClasses::if_ => "if_",
            TerminalClasses::in_ => "in_",
            TerminalClasses::local_ => "local_",
            TerminalClasses::not_ => "not_",
            TerminalClasses::or_ => "or_",
            TerminalClasses::repeat_ => "repeat_",
            TerminalClasses::return_ => "return_",
            TerminalClasses::then_ => "then_",
            TerminalClasses::until_ => "until_",
            TerminalClasses::while_ => "while_",
            TerminalClasses::__rustylr_other_terminals => "__rustylr_other_terminals",
            TerminalClasses::error => "error",
            TerminalClasses::eof => "eof",
            TerminalClasses::VirtualStart0 => "virtual_start",
        }
    }
    fn to_usize(&self) -> usize {
        *self as usize
    }
    fn from_term(terminal: &Self::Term) -> Self {
        #[allow(unreachable_patterns, unused_variables)]
        match terminal {
            Token {
                token_type: TokenType::Ident(_),
                ..
            } => TerminalClasses::ident,
            Token {
                token_type: TokenType::String(_),
                ..
            } => TerminalClasses::string_literal,
            Token {
                token_type: TokenType::Numeric(_),
                ..
            } => TerminalClasses::numeric_literal,
            Token {
                token_type: TokenType::Nil,
                ..
            } => TerminalClasses::nil,
            Token {
                token_type: TokenType::Bool(_),
                ..
            } => TerminalClasses::bool_,
            Token {
                token_type: TokenType::Plus,
                ..
            } => TerminalClasses::plus,
            Token {
                token_type: TokenType::Minus,
                ..
            } => TerminalClasses::minus,
            Token {
                token_type: TokenType::Asterisk,
                ..
            } => TerminalClasses::asterisk,
            Token {
                token_type: TokenType::Slash,
                ..
            } => TerminalClasses::slash,
            Token {
                token_type: TokenType::Percent,
                ..
            } => TerminalClasses::percent,
            Token {
                token_type: TokenType::Caret,
                ..
            } => TerminalClasses::caret,
            Token {
                token_type: TokenType::Hash,
                ..
            } => TerminalClasses::hash,
            Token {
                token_type: TokenType::Ampersand,
                ..
            } => TerminalClasses::ampersand,
            Token {
                token_type: TokenType::Tilde,
                ..
            } => TerminalClasses::tilde,
            Token {
                token_type: TokenType::Pipe,
                ..
            } => TerminalClasses::pipe,
            Token {
                token_type: TokenType::LessLess,
                ..
            } => TerminalClasses::lessless,
            Token {
                token_type: TokenType::GreaterGreater,
                ..
            } => TerminalClasses::greatergreater,
            Token {
                token_type: TokenType::SlashSlash,
                ..
            } => TerminalClasses::slashslash,
            Token {
                token_type: TokenType::EqualEqual,
                ..
            } => TerminalClasses::equalequal,
            Token {
                token_type: TokenType::TildeEqual,
                ..
            } => TerminalClasses::tildeequal,
            Token {
                token_type: TokenType::LessEqual,
                ..
            } => TerminalClasses::lessequal,
            Token {
                token_type: TokenType::GreaterEqual,
                ..
            } => TerminalClasses::greaterequal,
            Token {
                token_type: TokenType::Less,
                ..
            } => TerminalClasses::less,
            Token {
                token_type: TokenType::Greater,
                ..
            } => TerminalClasses::greater,
            Token {
                token_type: TokenType::Equal,
                ..
            } => TerminalClasses::equal,
            Token {
                token_type: TokenType::LParen,
                ..
            } => TerminalClasses::lparen,
            Token {
                token_type: TokenType::RParen,
                ..
            } => TerminalClasses::rparen,
            Token {
                token_type: TokenType::LBrace,
                ..
            } => TerminalClasses::lbrace,
            Token {
                token_type: TokenType::RBrace,
                ..
            } => TerminalClasses::rbrace,
            Token {
                token_type: TokenType::LBracket,
                ..
            } => TerminalClasses::lbracket,
            Token {
                token_type: TokenType::RBracket,
                ..
            } => TerminalClasses::rbracket,
            Token {
                token_type: TokenType::ColonColon,
                ..
            } => TerminalClasses::coloncolon,
            Token {
                token_type: TokenType::Semicolon,
                ..
            } => TerminalClasses::semicolon,
            Token {
                token_type: TokenType::Colon,
                ..
            } => TerminalClasses::colon,
            Token {
                token_type: TokenType::Comma,
                ..
            } => TerminalClasses::comma,
            Token {
                token_type: TokenType::Dot,
                ..
            } => TerminalClasses::dot,
            Token {
                token_type: TokenType::DotDot,
                ..
            } => TerminalClasses::dotdot,
            Token {
                token_type: TokenType::DotDotDot,
                ..
            } => TerminalClasses::dotdotdot,
            Token {
                token_type: TokenType::And,
                ..
            } => TerminalClasses::and_,
            Token {
                token_type: TokenType::Break,
                ..
            } => TerminalClasses::break_,
            Token {
                token_type: TokenType::Do,
                ..
            } => TerminalClasses::do_,
            Token {
                token_type: TokenType::Else,
                ..
            } => TerminalClasses::else_,
            Token {
                token_type: TokenType::Elseif,
                ..
            } => TerminalClasses::elseif_,
            Token {
                token_type: TokenType::End,
                ..
            } => TerminalClasses::end_,
            Token {
                token_type: TokenType::For,
                ..
            } => TerminalClasses::for_,
            Token {
                token_type: TokenType::Function,
                ..
            } => TerminalClasses::function_,
            Token {
                token_type: TokenType::Goto,
                ..
            } => TerminalClasses::goto_,
            Token {
                token_type: TokenType::If,
                ..
            } => TerminalClasses::if_,
            Token {
                token_type: TokenType::In,
                ..
            } => TerminalClasses::in_,
            Token {
                token_type: TokenType::Local,
                ..
            } => TerminalClasses::local_,
            Token {
                token_type: TokenType::Not,
                ..
            } => TerminalClasses::not_,
            Token {
                token_type: TokenType::Or,
                ..
            } => TerminalClasses::or_,
            Token {
                token_type: TokenType::Repeat,
                ..
            } => TerminalClasses::repeat_,
            Token {
                token_type: TokenType::Return,
                ..
            } => TerminalClasses::return_,
            Token {
                token_type: TokenType::Then,
                ..
            } => TerminalClasses::then_,
            Token {
                token_type: TokenType::Until,
                ..
            } => TerminalClasses::until_,
            Token {
                token_type: TokenType::While,
                ..
            } => TerminalClasses::while_,
            _ => TerminalClasses::__rustylr_other_terminals,
        }
    }
    fn from_virtual_start(branch_idx: u32) -> Self {
        match branch_idx {
            0u32 => Self::VirtualStart0,
            _ => panic!("Invalid virtual start branch index: {}", branch_idx),
        }
    }
}
impl std::fmt::Display for TerminalClasses {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use rusty_lr::parser::terminalclass::TerminalClass;
        write!(f, "{}", self.as_str())
    }
}
impl std::fmt::Debug for TerminalClasses {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use rusty_lr::parser::terminalclass::TerminalClass;
        write!(f, "{}", self.as_str())
    }
}
/// An enum that represents non-terminal symbols
#[allow(non_camel_case_types, dead_code)]
#[derive(
    Clone,
    Copy,
    std::hash::Hash,
    std::cmp::PartialEq,
    std::cmp::Eq,
    std::cmp::PartialOrd,
    std::cmp::Ord,
)]
#[repr(usize)]
pub enum NonTerminals {
    ChunkOrExpressions,
    Block,
    Statement,
    ElseIf,
    ReturnStatement,
    Var,
    PrefixExp,
    FunctionCall,
    Args,
    VarList,
    ExpList1,
    ExpList0,
    NameList,
    AttName,
    AttNameList,
    Attrib,
    Exp,
    TableConstructor,
    FieldList,
    FieldList1,
    Field,
    FunctionDef,
    FuncBody,
    FuncName1,
    FuncName,
    ParList,
    _StatementPlus27,
    _StatementStar28,
    _ReturnStatementQuestion29,
    _ElseIfPlus30,
    _ElseIfStar31,
    _Group32,
    __Group32Question33,
    _Group34,
    __Group34Question35,
    _Group36,
    __Group36Question37,
    _semicolonQuestion38,
    _ParListQuestion39,
    _Group40,
    __Group40Question41,
    Augmented,
}
impl NonTerminals {
    #[inline]
    pub fn from_usize(value: usize) -> Self {
        debug_assert!(
            value < 42usize,
            "Non-terminal index {} is out of bounds (max {})",
            value,
            42usize
        );
        unsafe { ::std::mem::transmute(value) }
    }
}
impl std::fmt::Display for NonTerminals {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use rusty_lr::parser::nonterminal::NonTerminal;
        write!(f, "{}", self.as_str())
    }
}
impl std::fmt::Debug for NonTerminals {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use rusty_lr::parser::nonterminal::NonTerminal;
        write!(f, "{}", self.as_str())
    }
}
impl ::rusty_lr::parser::nonterminal::NonTerminal for NonTerminals {
    fn as_str(&self) -> &'static str {
        match self {
            NonTerminals::ChunkOrExpressions => "ChunkOrExpressions",
            NonTerminals::Block => "Block",
            NonTerminals::Statement => "Statement",
            NonTerminals::ElseIf => "ElseIf",
            NonTerminals::ReturnStatement => "ReturnStatement",
            NonTerminals::Var => "Var",
            NonTerminals::PrefixExp => "PrefixExp",
            NonTerminals::FunctionCall => "FunctionCall",
            NonTerminals::Args => "Args",
            NonTerminals::VarList => "VarList",
            NonTerminals::ExpList1 => "ExpList1",
            NonTerminals::ExpList0 => "ExpList0",
            NonTerminals::NameList => "NameList",
            NonTerminals::AttName => "AttName",
            NonTerminals::AttNameList => "AttNameList",
            NonTerminals::Attrib => "Attrib",
            NonTerminals::Exp => "Exp",
            NonTerminals::TableConstructor => "TableConstructor",
            NonTerminals::FieldList => "FieldList",
            NonTerminals::FieldList1 => "FieldList1",
            NonTerminals::Field => "Field",
            NonTerminals::FunctionDef => "FunctionDef",
            NonTerminals::FuncBody => "FuncBody",
            NonTerminals::FuncName1 => "FuncName1",
            NonTerminals::FuncName => "FuncName",
            NonTerminals::ParList => "ParList",
            NonTerminals::_StatementPlus27 => "Statement+",
            NonTerminals::_StatementStar28 => "Statement*",
            NonTerminals::_ReturnStatementQuestion29 => "ReturnStatement?",
            NonTerminals::_ElseIfPlus30 => "ElseIf+",
            NonTerminals::_ElseIfStar31 => "ElseIf*",
            NonTerminals::_Group32 => "(else_, Block)",
            NonTerminals::__Group32Question33 => "(else_, Block)?",
            NonTerminals::_Group34 => "(comma, Exp)",
            NonTerminals::__Group34Question35 => "(comma, Exp)?",
            NonTerminals::_Group36 => "(equal, ExpList1)",
            NonTerminals::__Group36Question37 => "(equal, ExpList1)?",
            NonTerminals::_semicolonQuestion38 => "semicolon?",
            NonTerminals::_ParListQuestion39 => "ParList?",
            NonTerminals::_Group40 => "(comma, dotdotdot)",
            NonTerminals::__Group40Question41 => "(comma, dotdotdot)?",
            NonTerminals::Augmented => "Augmented",
        }
    }
    fn nonterm_type(&self) -> Option<::rusty_lr::parser::nonterminal::NonTerminalType> {
        match self {
            NonTerminals::ChunkOrExpressions => None,
            NonTerminals::Block => None,
            NonTerminals::Statement => None,
            NonTerminals::ElseIf => None,
            NonTerminals::ReturnStatement => None,
            NonTerminals::Var => None,
            NonTerminals::PrefixExp => None,
            NonTerminals::FunctionCall => None,
            NonTerminals::Args => None,
            NonTerminals::VarList => None,
            NonTerminals::ExpList1 => None,
            NonTerminals::ExpList0 => None,
            NonTerminals::NameList => None,
            NonTerminals::AttName => None,
            NonTerminals::AttNameList => None,
            NonTerminals::Attrib => None,
            NonTerminals::Exp => None,
            NonTerminals::TableConstructor => None,
            NonTerminals::FieldList => None,
            NonTerminals::FieldList1 => None,
            NonTerminals::Field => None,
            NonTerminals::FunctionDef => None,
            NonTerminals::FuncBody => None,
            NonTerminals::FuncName1 => None,
            NonTerminals::FuncName => None,
            NonTerminals::ParList => None,
            NonTerminals::_StatementPlus27 => {
                Some(::rusty_lr::parser::nonterminal::NonTerminalType::PlusLeft)
            }
            NonTerminals::_StatementStar28 => {
                Some(::rusty_lr::parser::nonterminal::NonTerminalType::Star)
            }
            NonTerminals::_ReturnStatementQuestion29 => {
                Some(::rusty_lr::parser::nonterminal::NonTerminalType::Optional)
            }
            NonTerminals::_ElseIfPlus30 => {
                Some(::rusty_lr::parser::nonterminal::NonTerminalType::PlusLeft)
            }
            NonTerminals::_ElseIfStar31 => {
                Some(::rusty_lr::parser::nonterminal::NonTerminalType::Star)
            }
            NonTerminals::_Group32 => Some(::rusty_lr::parser::nonterminal::NonTerminalType::Group),
            NonTerminals::__Group32Question33 => {
                Some(::rusty_lr::parser::nonterminal::NonTerminalType::Optional)
            }
            NonTerminals::_Group34 => Some(::rusty_lr::parser::nonterminal::NonTerminalType::Group),
            NonTerminals::__Group34Question35 => {
                Some(::rusty_lr::parser::nonterminal::NonTerminalType::Optional)
            }
            NonTerminals::_Group36 => Some(::rusty_lr::parser::nonterminal::NonTerminalType::Group),
            NonTerminals::__Group36Question37 => {
                Some(::rusty_lr::parser::nonterminal::NonTerminalType::Optional)
            }
            NonTerminals::_semicolonQuestion38 => {
                Some(::rusty_lr::parser::nonterminal::NonTerminalType::Optional)
            }
            NonTerminals::_ParListQuestion39 => {
                Some(::rusty_lr::parser::nonterminal::NonTerminalType::Optional)
            }
            NonTerminals::_Group40 => Some(::rusty_lr::parser::nonterminal::NonTerminalType::Group),
            NonTerminals::__Group40Question41 => {
                Some(::rusty_lr::parser::nonterminal::NonTerminalType::Optional)
            }
            NonTerminals::Augmented => {
                Some(::rusty_lr::parser::nonterminal::NonTerminalType::Augmented)
            }
        }
    }
    fn to_usize(&self) -> usize {
        *self as usize
    }
}
/// enum for each non-terminal and terminal symbol, that actually hold data
#[rustfmt::skip]
#[allow(unused_braces, unused_parens, non_snake_case, non_camel_case_types)]
#[doc(hidden)]
#[derive(Clone)]
pub enum __RustyLRData<
    __RustyLRData0,
    __RustyLRData1,
    __RustyLRData2,
    __RustyLRData3,
    __RustyLRData4,
    __RustyLRData5,
    __RustyLRData6,
    __RustyLRData7,
    __RustyLRData8,
    __RustyLRData9,
    __RustyLRData10,
    __RustyLRData11,
    __RustyLRData12,
    __RustyLRData13,
    __RustyLRData14,
    __RustyLRData15,
    __RustyLRData16,
    __RustyLRData17,
    __RustyLRData18,
    __RustyLRData19,
    __RustyLRData20,
    __RustyLRData21,
    __RustyLRData22,
    __RustyLRData23,
    __RustyLRData24,
    __RustyLRData25,
    __RustyLRData26,
    __RustyLRData27,
> {
    __terminals(__RustyLRData0),
    __variant1(__RustyLRData1),
    __variant2(__RustyLRData2),
    __variant3(__RustyLRData3),
    __variant4(__RustyLRData4),
    __variant5(__RustyLRData5),
    __variant6(__RustyLRData6),
    __variant7(__RustyLRData7),
    __variant8(__RustyLRData8),
    __variant9(__RustyLRData9),
    __variant10(__RustyLRData10),
    __variant11(__RustyLRData11),
    __variant12(__RustyLRData12),
    __variant13(__RustyLRData13),
    __variant14(__RustyLRData14),
    __variant15(__RustyLRData15),
    __variant16(__RustyLRData16),
    __variant17(__RustyLRData17),
    __variant18(__RustyLRData18),
    __variant19(__RustyLRData19),
    __variant20(__RustyLRData20),
    __variant21(__RustyLRData21),
    __variant22(__RustyLRData22),
    __variant23(__RustyLRData23),
    __variant24(__RustyLRData24),
    __variant25(__RustyLRData25),
    __variant26(__RustyLRData26),
    __variant27(__RustyLRData27),
    Empty,
}
pub type Data = __RustyLRData<
    Token,
    ChunkOrExpressions,
    statement::Block,
    Statement,
    statement::StmtElseIf,
    statement::ReturnStatement,
    Expression,
    expression::ExprFunctionCall,
    expression::FunctionCallArguments,
    Vec<Expression>,
    Vec<SpannedString>,
    statement::AttName,
    Vec<statement::AttName>,
    Option<statement::Attrib>,
    expression::ExprTable,
    Vec<expression::TableField>,
    expression::TableField,
    expression::ExprFunction,
    statement::FunctionName,
    expression::ParameterList,
    Vec<Statement>,
    Option<statement::ReturnStatement>,
    Vec<statement::StmtElseIf>,
    Option<statement::Block>,
    Option<Expression>,
    Option<Vec<Expression>>,
    Option<Token>,
    Option<expression::ParameterList>,
>;
impl ::std::fmt::Debug for Data {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match self {
            Self::__terminals(..) => f.write_str(stringify!(__terminals)),
            Self::__variant1(..) => f.write_str(stringify!(__variant1)),
            Self::__variant2(..) => f.write_str(stringify!(__variant2)),
            Self::__variant3(..) => f.write_str(stringify!(__variant3)),
            Self::__variant4(..) => f.write_str(stringify!(__variant4)),
            Self::__variant5(..) => f.write_str(stringify!(__variant5)),
            Self::__variant6(..) => f.write_str(stringify!(__variant6)),
            Self::__variant7(..) => f.write_str(stringify!(__variant7)),
            Self::__variant8(..) => f.write_str(stringify!(__variant8)),
            Self::__variant9(..) => f.write_str(stringify!(__variant9)),
            Self::__variant10(..) => f.write_str(stringify!(__variant10)),
            Self::__variant11(..) => f.write_str(stringify!(__variant11)),
            Self::__variant12(..) => f.write_str(stringify!(__variant12)),
            Self::__variant13(..) => f.write_str(stringify!(__variant13)),
            Self::__variant14(..) => f.write_str(stringify!(__variant14)),
            Self::__variant15(..) => f.write_str(stringify!(__variant15)),
            Self::__variant16(..) => f.write_str(stringify!(__variant16)),
            Self::__variant17(..) => f.write_str(stringify!(__variant17)),
            Self::__variant18(..) => f.write_str(stringify!(__variant18)),
            Self::__variant19(..) => f.write_str(stringify!(__variant19)),
            Self::__variant20(..) => f.write_str(stringify!(__variant20)),
            Self::__variant21(..) => f.write_str(stringify!(__variant21)),
            Self::__variant22(..) => f.write_str(stringify!(__variant22)),
            Self::__variant23(..) => f.write_str(stringify!(__variant23)),
            Self::__variant24(..) => f.write_str(stringify!(__variant24)),
            Self::__variant25(..) => f.write_str(stringify!(__variant25)),
            Self::__variant26(..) => f.write_str(stringify!(__variant26)),
            Self::__variant27(..) => f.write_str(stringify!(__variant27)),
            Self::Empty => f.write_str("Empty"),
        }
    }
}
#[doc(hidden)]
#[allow(non_camel_case_types, dead_code)]
pub struct ChunkOrExpressionsExtracter;
impl ::rusty_lr::parser::semantic_value::StartExtractor<Data> for ChunkOrExpressionsExtracter {
    type StartType = ChunkOrExpressions;
    const BRANCH_INDEX: u32 = 0u32;
    fn extract(value: Data) -> Option<Self::StartType> {
        #[allow(unreachable_patterns, unused_variables)]
        match value {
            Data::__variant1(val) => Some(val),
            _ => None,
        }
    }
}
#[rustfmt::skip]
#[allow(
    unused_braces,
    unused_parens,
    unused_variables,
    non_snake_case,
    unused_mut,
    dead_code,
    unreachable_patterns
)]
impl Data {
    ///ChunkOrExpressions -> Block
    #[inline]
    fn reduce_ChunkOrExpressions_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant2(_)))
            );
        }
        __location_stack.pop();
        let mut Chunk = match __data_stack.pop().unwrap() {
            Data::__variant2(val) => val,
            _ => unreachable!(),
        };
        let __res = { ChunkOrExpressions::Chunk(Chunk) };
        if __push_data {
            __data_stack.push(Self::__variant1(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///ChunkOrExpressions -> ExpList1
    #[inline]
    fn reduce_ChunkOrExpressions_1(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant9(_)))
            );
        }
        __location_stack.pop();
        let mut ExpList1 = match __data_stack.pop().unwrap() {
            Data::__variant9(val) => val,
            _ => unreachable!(),
        };
        let __res = { ChunkOrExpressions::Expressions(ExpList1) };
        if __push_data {
            __data_stack.push(Self::__variant1(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///Block -> Statement* ReturnStatement?
    #[inline]
    fn reduce_Block_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant21(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::__variant20(_)))
            );
        }
        __location_stack.truncate(__location_stack.len() - 2);
        let mut ReturnStatement = match __data_stack.pop().unwrap() {
            Data::__variant21(val) => val,
            _ => unreachable!(),
        };
        let mut Statement = match __data_stack.pop().unwrap() {
            Data::__variant20(val) => val,
            _ => unreachable!(),
        };
        let __res = {
            let span0 = if let Some(first) = Statement.first() {
                first.span()
            } else {
                Span::new_none()
            };
            if let Some(ret) = ReturnStatement {
                let span1 = ret.span();
                let span = span0.merge_ordered(&span1);
                statement::Block::new(Statement, Some(ret), span)
            } else {
                let span1 = if let Some(last) = Statement.last() {
                    last.span()
                } else {
                    Span::new_none()
                };
                let span = span0.merge_ordered(&span1);
                statement::Block::new(Statement, None, span)
            }
        };
        if __push_data {
            __data_stack.push(Self::__variant2(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///Statement -> semicolon
    #[inline]
    fn reduce_Statement_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__terminals(_)))
            );
        }
        __location_stack.pop();
        let mut semicolon = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let __res = { Statement::None(statement::StmtNone::new(semicolon.span())) };
        if __push_data {
            __data_stack.push(Self::__variant3(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///Statement -> VarList equal ExpList1
    #[inline]
    fn reduce_Statement_1(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant9(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::__terminals(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 2usize), Some(&
                Data::__variant9(_)))
            );
        }
        __location_stack.truncate(__location_stack.len() - 3);
        let mut ExpList1 = match __data_stack.pop().unwrap() {
            Data::__variant9(val) => val,
            _ => unreachable!(),
        };
        let mut equal = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let mut VarList = match __data_stack.pop().unwrap() {
            Data::__variant9(val) => val,
            _ => unreachable!(),
        };
        let __res = {
            let span = VarList
                .first()
                .unwrap()
                .span()
                .merge_ordered(&ExpList1.last().unwrap().span());
            let span_eq = equal.span();
            Statement::Assignment(
                statement::StmtAssignment::new(VarList, ExpList1, span, span_eq),
            )
        };
        if __push_data {
            __data_stack.push(Self::__variant3(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///Statement -> FunctionCall
    #[inline]
    fn reduce_Statement_2(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant7(_)))
            );
        }
        __location_stack.pop();
        let mut FunctionCall = match __data_stack.pop().unwrap() {
            Data::__variant7(val) => val,
            _ => unreachable!(),
        };
        let __res = { Statement::FunctionCall(FunctionCall) };
        if __push_data {
            __data_stack.push(Self::__variant3(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///Statement -> coloncolon ident coloncolon
    #[inline]
    fn reduce_Statement_3(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__terminals(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::__terminals(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 2usize), Some(&
                Data::__terminals(_)))
            );
        }
        __location_stack.truncate(__location_stack.len() - 3);
        let mut c2 = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let mut ident = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let mut c1 = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let __res = {
            let span = c1.span().merge_ordered(&c2.span());
            Statement::Label(statement::StmtLabel::new(ident.into(), span))
        };
        if __push_data {
            __data_stack.push(Self::__variant3(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///Statement -> break_
    #[inline]
    fn reduce_Statement_4(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__terminals(_)))
            );
        }
        __location_stack.pop();
        let mut break_ = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let __res = { Statement::Break(statement::StmtBreak::new(break_.span())) };
        if __push_data {
            __data_stack.push(Self::__variant3(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///Statement -> goto_ ident
    #[inline]
    fn reduce_Statement_5(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__terminals(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::__terminals(_)))
            );
        }
        __location_stack.truncate(__location_stack.len() - 2);
        let mut ident = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let mut goto_ = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let __res = {
            let span = goto_.span().merge_ordered(&ident.span());
            Statement::Goto(statement::StmtGoto::new(ident.into(), span))
        };
        if __push_data {
            __data_stack.push(Self::__variant3(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///Statement -> do_ Block end_
    #[inline]
    fn reduce_Statement_6(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__terminals(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::__variant2(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 2usize), Some(&
                Data::__terminals(_)))
            );
        }
        __location_stack.truncate(__location_stack.len() - 3);
        let mut end_ = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let mut Block = match __data_stack.pop().unwrap() {
            Data::__variant2(val) => val,
            _ => unreachable!(),
        };
        let mut do_ = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let __res = {
            let span = do_.span().merge_ordered(&end_.span());
            Statement::Do(statement::StmtDo::new(Block, span))
        };
        if __push_data {
            __data_stack.push(Self::__variant3(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///Statement -> while_ Exp do_ Block end_
    #[inline]
    fn reduce_Statement_7(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__terminals(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::__variant2(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 2usize), Some(&
                Data::__terminals(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 3usize), Some(&
                Data::__variant6(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 4usize), Some(&
                Data::__terminals(_)))
            );
        }
        __location_stack.truncate(__location_stack.len() - 5);
        let mut end_ = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let mut Block = match __data_stack.pop().unwrap() {
            Data::__variant2(val) => val,
            _ => unreachable!(),
        };
        __data_stack.pop();
        let mut Exp = match __data_stack.pop().unwrap() {
            Data::__variant6(val) => val,
            _ => unreachable!(),
        };
        let mut while_ = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let __res = {
            let span = while_.span().merge_ordered(&end_.span());
            Statement::While(statement::StmtWhile::new(Exp, Block, span))
        };
        if __push_data {
            __data_stack.push(Self::__variant3(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///Statement -> repeat_ Block until_ Exp
    #[inline]
    fn reduce_Statement_8(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant6(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::Empty))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 2usize), Some(&
                Data::__variant2(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 3usize), Some(&
                Data::__terminals(_)))
            );
        }
        __location_stack.truncate(__location_stack.len() - 4);
        let mut Exp = match __data_stack.pop().unwrap() {
            Data::__variant6(val) => val,
            _ => unreachable!(),
        };
        __data_stack.pop();
        let mut Block = match __data_stack.pop().unwrap() {
            Data::__variant2(val) => val,
            _ => unreachable!(),
        };
        let mut repeat_ = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let __res = {
            let span = repeat_.span().merge_ordered(&Exp.span());
            Statement::Repeat(statement::StmtRepeat::new(Block, Exp, span))
        };
        if __push_data {
            __data_stack.push(Self::__variant3(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///Statement -> if_ Exp then_ Block ElseIf* (else_, Block)? end_
    #[inline]
    fn reduce_Statement_9(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__terminals(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::__variant23(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 2usize), Some(&
                Data::__variant22(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 3usize), Some(&
                Data::__variant2(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 4usize), Some(&
                Data::__terminals(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 5usize), Some(&
                Data::__variant6(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 6usize), Some(&
                Data::__terminals(_)))
            );
        }
        __location_stack.truncate(__location_stack.len() - 7);
        let mut end_ = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let mut else_ = match __data_stack.pop().unwrap() {
            Data::__variant23(val) => val,
            _ => unreachable!(),
        };
        let mut elseifs = match __data_stack.pop().unwrap() {
            Data::__variant22(val) => val,
            _ => unreachable!(),
        };
        let mut Block = match __data_stack.pop().unwrap() {
            Data::__variant2(val) => val,
            _ => unreachable!(),
        };
        __data_stack.pop();
        let mut Exp = match __data_stack.pop().unwrap() {
            Data::__variant6(val) => val,
            _ => unreachable!(),
        };
        let mut if_ = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let __res = {
            let span = if_.span().merge_ordered(&end_.span());
            Statement::If(statement::StmtIf::new(Exp, Block, elseifs, else_, span))
        };
        if __push_data {
            __data_stack.push(Self::__variant3(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///Statement -> for_ ident equal Exp comma Exp (comma, Exp)? do_ Block end_
    #[inline]
    fn reduce_Statement_10(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__terminals(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::__variant2(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 2usize), Some(&
                Data::__terminals(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 3usize), Some(&
                Data::__variant24(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 4usize), Some(&
                Data::__variant6(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 5usize), Some(&
                Data::Empty))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 6usize), Some(&
                Data::__variant6(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 7usize), Some(&
                Data::__terminals(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 8usize), Some(&
                Data::__terminals(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 9usize), Some(&
                Data::__terminals(_)))
            );
        }
        __location_stack.truncate(__location_stack.len() - 10);
        let mut end_ = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let mut Block = match __data_stack.pop().unwrap() {
            Data::__variant2(val) => val,
            _ => unreachable!(),
        };
        __data_stack.pop();
        let mut step = match __data_stack.pop().unwrap() {
            Data::__variant24(val) => val,
            _ => unreachable!(),
        };
        let mut end = match __data_stack.pop().unwrap() {
            Data::__variant6(val) => val,
            _ => unreachable!(),
        };
        __data_stack.pop();
        let mut start = match __data_stack.pop().unwrap() {
            Data::__variant6(val) => val,
            _ => unreachable!(),
        };
        __data_stack.pop();
        let mut ident = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let mut for_ = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let __res = {
            let span = for_.span().merge_ordered(&end_.span());
            Statement::For(
                statement::StmtFor::new(
                    ident.token_type.into_ident().unwrap(),
                    start,
                    end,
                    step
                        .unwrap_or_else(|| {
                            Expression::Numeric(
                                expression::ExprNumeric::new(1.into(), Span::new_none()),
                            )
                        }),
                    Block,
                    span,
                ),
            )
        };
        if __push_data {
            __data_stack.push(Self::__variant3(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///Statement -> for_ NameList in_ ExpList1 do_ Block end_
    #[inline]
    fn reduce_Statement_11(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__terminals(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::__variant2(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 2usize), Some(&
                Data::__terminals(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 3usize), Some(&
                Data::__variant9(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 4usize), Some(&
                Data::Empty))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 5usize), Some(&
                Data::__variant10(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 6usize), Some(&
                Data::__terminals(_)))
            );
        }
        __location_stack.truncate(__location_stack.len() - 7);
        let mut end_ = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let mut Block = match __data_stack.pop().unwrap() {
            Data::__variant2(val) => val,
            _ => unreachable!(),
        };
        __data_stack.pop();
        let mut ExpList1 = match __data_stack.pop().unwrap() {
            Data::__variant9(val) => val,
            _ => unreachable!(),
        };
        __data_stack.pop();
        let mut NameList = match __data_stack.pop().unwrap() {
            Data::__variant10(val) => val,
            _ => unreachable!(),
        };
        let mut for_ = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let __res = {
            let span = for_.span().merge_ordered(&end_.span());
            Statement::ForGeneric(
                statement::StmtForGeneric::new(NameList, ExpList1, Block, span),
            )
        };
        if __push_data {
            __data_stack.push(Self::__variant3(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///Statement -> function_ FuncName FuncBody
    #[inline]
    fn reduce_Statement_12(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant17(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::__variant18(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 2usize), Some(&
                Data::__terminals(_)))
            );
        }
        __location_stack.truncate(__location_stack.len() - 3);
        let mut FuncBody = match __data_stack.pop().unwrap() {
            Data::__variant17(val) => val,
            _ => unreachable!(),
        };
        let mut FuncName = match __data_stack.pop().unwrap() {
            Data::__variant18(val) => val,
            _ => unreachable!(),
        };
        let mut function_ = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let __res = {
            let span = function_.span().merge_ordered(&FuncBody.span());
            Statement::FunctionDefinition(
                statement::StmtFunctionDefinition::new(FuncName, FuncBody, span),
            )
        };
        if __push_data {
            __data_stack.push(Self::__variant3(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///Statement -> local_ function_ ident FuncBody
    #[inline]
    fn reduce_Statement_13(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant17(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::__terminals(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 2usize), Some(&
                Data::__terminals(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 3usize), Some(&
                Data::__terminals(_)))
            );
        }
        __location_stack.truncate(__location_stack.len() - 4);
        let mut FuncBody = match __data_stack.pop().unwrap() {
            Data::__variant17(val) => val,
            _ => unreachable!(),
        };
        let mut ident = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        __data_stack.pop();
        let mut local_ = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let __res = {
            let span = local_.span().merge_ordered(&FuncBody.span());
            Statement::FunctionDefinitionLocal(
                statement::StmtFunctionDefinitionLocal::new(ident.into(), FuncBody, span),
            )
        };
        if __push_data {
            __data_stack.push(Self::__variant3(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///Statement -> local_ AttNameList (equal, ExpList1)?
    #[inline]
    fn reduce_Statement_14(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant25(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::__variant12(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 2usize), Some(&
                Data::__terminals(_)))
            );
        }
        __location_stack.truncate(__location_stack.len() - 3);
        let mut rhs_list = match __data_stack.pop().unwrap() {
            Data::__variant25(val) => val,
            _ => unreachable!(),
        };
        let mut AttNameList = match __data_stack.pop().unwrap() {
            Data::__variant12(val) => val,
            _ => unreachable!(),
        };
        let mut local_ = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let __res = {
            let span0 = local_.span();
            if let Some(rhs) = rhs_list {
                let span = span0.merge_ordered(&rhs.last().unwrap().span());
                Statement::LocalDeclaration(
                    statement::StmtLocalDeclaration::new(AttNameList, Some(rhs), span),
                )
            } else {
                let span = AttNameList.last().unwrap().span();
                Statement::LocalDeclaration(
                    statement::StmtLocalDeclaration::new(AttNameList, None, span),
                )
            }
        };
        if __push_data {
            __data_stack.push(Self::__variant3(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///ElseIf -> elseif_ Exp then_ Block
    #[inline]
    fn reduce_ElseIf_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant2(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::__terminals(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 2usize), Some(&
                Data::__variant6(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 3usize), Some(&
                Data::__terminals(_)))
            );
        }
        __location_stack.truncate(__location_stack.len() - 4);
        let mut Block = match __data_stack.pop().unwrap() {
            Data::__variant2(val) => val,
            _ => unreachable!(),
        };
        let mut then_ = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let mut Exp = match __data_stack.pop().unwrap() {
            Data::__variant6(val) => val,
            _ => unreachable!(),
        };
        let mut elseif_ = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let __res = {
            let span = if Block.span().is_none() {
                elseif_.span().merge_ordered(&then_.span())
            } else {
                elseif_.span().merge_ordered(&Block.span())
            };
            statement::StmtElseIf::new(Exp, Block, span)
        };
        if __push_data {
            __data_stack.push(Self::__variant4(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///ReturnStatement -> return_ ExpList0 semicolon?
    #[inline]
    fn reduce_ReturnStatement_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant26(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::__variant9(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 2usize), Some(&
                Data::__terminals(_)))
            );
        }
        __location_stack.truncate(__location_stack.len() - 3);
        let mut semicolon = match __data_stack.pop().unwrap() {
            Data::__variant26(val) => val,
            _ => unreachable!(),
        };
        let mut ExpList0 = match __data_stack.pop().unwrap() {
            Data::__variant9(val) => val,
            _ => unreachable!(),
        };
        let mut return_ = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let __res = {
            let span0 = return_.span();
            let span = if let Some(last) = semicolon {
                span0.merge_ordered(&last.span())
            } else {
                if let Some(last) = ExpList0.last() {
                    span0.merge_ordered(&last.span())
                } else {
                    span0
                }
            };
            statement::ReturnStatement::new(ExpList0, span)
        };
        if __push_data {
            __data_stack.push(Self::__variant5(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///Var -> ident
    #[inline]
    fn reduce_Var_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__terminals(_)))
            );
        }
        __location_stack.pop();
        let mut ident = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let __res = { Expression::Ident(ident.into()) };
        if __push_data {
            __data_stack.push(Self::__variant6(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///Var -> PrefixExp lbracket Exp rbracket
    #[inline]
    fn reduce_Var_1(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__terminals(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::__variant6(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 2usize), Some(&
                Data::__terminals(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 3usize), Some(&
                Data::__variant6(_)))
            );
        }
        __location_stack.truncate(__location_stack.len() - 4);
        let mut rbracket = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let mut Exp = match __data_stack.pop().unwrap() {
            Data::__variant6(val) => val,
            _ => unreachable!(),
        };
        __data_stack.pop();
        let mut PrefixExp = match __data_stack.pop().unwrap() {
            Data::__variant6(val) => val,
            _ => unreachable!(),
        };
        let __res = {
            let span = PrefixExp.span().merge_ordered(&rbracket.span());
            Expression::TableIndex(expression::ExprTableIndex::new(PrefixExp, Exp, span))
        };
        if __push_data {
            __data_stack.push(Self::__variant6(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///Var -> PrefixExp dot ident
    #[inline]
    fn reduce_Var_2(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__terminals(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::Empty))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 2usize), Some(&
                Data::__variant6(_)))
            );
        }
        __location_stack.truncate(__location_stack.len() - 3);
        let mut ident = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        __data_stack.pop();
        let mut PrefixExp = match __data_stack.pop().unwrap() {
            Data::__variant6(val) => val,
            _ => unreachable!(),
        };
        let __res = {
            let span = PrefixExp.span().merge_ordered(&ident.span());
            let member = expression::ExprString::from(ident);
            Expression::TableIndex(
                expression::ExprTableIndex::new(
                    PrefixExp,
                    Expression::String(member),
                    span,
                ),
            )
        };
        if __push_data {
            __data_stack.push(Self::__variant6(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///PrefixExp -> Var
    #[inline]
    fn reduce_PrefixExp_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant6(_)))
            );
        }
        __location_stack.pop();
        let mut Var = match __data_stack.pop().unwrap() {
            Data::__variant6(val) => val,
            _ => unreachable!(),
        };
        let __res = Var;
        if __push_data {
            __data_stack.push(Self::__variant6(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///PrefixExp -> FunctionCall
    #[inline]
    fn reduce_PrefixExp_1(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant7(_)))
            );
        }
        __location_stack.pop();
        let mut FunctionCall = match __data_stack.pop().unwrap() {
            Data::__variant7(val) => val,
            _ => unreachable!(),
        };
        let __res = { Expression::FunctionCall(FunctionCall) };
        if __push_data {
            __data_stack.push(Self::__variant6(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///PrefixExp -> lparen Exp rparen
    #[inline]
    fn reduce_PrefixExp_2(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__terminals(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::__variant6(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 2usize), Some(&
                Data::__terminals(_)))
            );
        }
        __location_stack.truncate(__location_stack.len() - 3);
        __data_stack.pop();
        let mut Exp = match __data_stack.pop().unwrap() {
            Data::__variant6(val) => val,
            _ => unreachable!(),
        };
        __data_stack.pop();
        let __res = Exp;
        if __push_data {
            __data_stack.push(Self::__variant6(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///FunctionCall -> PrefixExp Args
    #[inline]
    fn reduce_FunctionCall_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant8(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::__variant6(_)))
            );
        }
        __location_stack.truncate(__location_stack.len() - 2);
        let mut Args = match __data_stack.pop().unwrap() {
            Data::__variant8(val) => val,
            _ => unreachable!(),
        };
        let mut PrefixExp = match __data_stack.pop().unwrap() {
            Data::__variant6(val) => val,
            _ => unreachable!(),
        };
        let __res = {
            let span = PrefixExp.span().merge_ordered(&Args.span());
            expression::ExprFunctionCall::new(PrefixExp, None, Args, span)
        };
        if __push_data {
            __data_stack.push(Self::__variant7(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///FunctionCall -> PrefixExp colon ident Args
    #[inline]
    fn reduce_FunctionCall_1(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant8(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::__terminals(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 2usize), Some(&
                Data::Empty))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 3usize), Some(&
                Data::__variant6(_)))
            );
        }
        __location_stack.truncate(__location_stack.len() - 4);
        let mut Args = match __data_stack.pop().unwrap() {
            Data::__variant8(val) => val,
            _ => unreachable!(),
        };
        let mut ident = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        __data_stack.pop();
        let mut PrefixExp = match __data_stack.pop().unwrap() {
            Data::__variant6(val) => val,
            _ => unreachable!(),
        };
        let __res = {
            let span = PrefixExp.span().merge_ordered(&Args.span());
            expression::ExprFunctionCall::new(PrefixExp, Some(ident.into()), Args, span)
        };
        if __push_data {
            __data_stack.push(Self::__variant7(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///Args -> lparen ExpList0 rparen
    #[inline]
    fn reduce_Args_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__terminals(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::__variant9(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 2usize), Some(&
                Data::__terminals(_)))
            );
        }
        __location_stack.truncate(__location_stack.len() - 3);
        let mut rparen = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let mut ExpList0 = match __data_stack.pop().unwrap() {
            Data::__variant9(val) => val,
            _ => unreachable!(),
        };
        let mut lparen = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let __res = {
            let span = lparen.span().merge_ordered(&rparen.span());
            expression::FunctionCallArguments::new(ExpList0, span)
        };
        if __push_data {
            __data_stack.push(Self::__variant8(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///Args -> TableConstructor
    #[inline]
    fn reduce_Args_1(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant14(_)))
            );
        }
        __location_stack.pop();
        let mut TableConstructor = match __data_stack.pop().unwrap() {
            Data::__variant14(val) => val,
            _ => unreachable!(),
        };
        let __res = {
            let span = TableConstructor.span();
            let table_expr = Expression::Table(TableConstructor);
            let exprs = vec![table_expr];
            expression::FunctionCallArguments::new(exprs, span)
        };
        if __push_data {
            __data_stack.push(Self::__variant8(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///Args -> string_literal
    #[inline]
    fn reduce_Args_2(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__terminals(_)))
            );
        }
        __location_stack.pop();
        let mut string_literal = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let __res = {
            let span = string_literal.span();
            let exprs = vec![Expression::String(string_literal.into())];
            expression::FunctionCallArguments::new(exprs, span)
        };
        if __push_data {
            __data_stack.push(Self::__variant8(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///VarList -> VarList comma Var
    #[inline]
    fn reduce_VarList_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant6(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::Empty))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 2usize), Some(&
                Data::__variant9(_)))
            );
        }
        __location_stack.truncate(__location_stack.len() - 3);
        let mut Var = match __data_stack.pop().unwrap() {
            Data::__variant6(val) => val,
            _ => unreachable!(),
        };
        __data_stack.pop();
        let mut VarList = match __data_stack.pop().unwrap() {
            Data::__variant9(val) => val,
            _ => unreachable!(),
        };
        let __res = {
            VarList.push(Var);
            VarList
        };
        if __push_data {
            __data_stack.push(Self::__variant9(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///VarList -> Var
    #[inline]
    fn reduce_VarList_1(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant6(_)))
            );
        }
        __location_stack.pop();
        let mut Var = match __data_stack.pop().unwrap() {
            Data::__variant6(val) => val,
            _ => unreachable!(),
        };
        let __res = { vec![Var] };
        if __push_data {
            __data_stack.push(Self::__variant9(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///ExpList1 -> ExpList1 comma Exp
    #[inline]
    fn reduce_ExpList1_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant6(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::Empty))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 2usize), Some(&
                Data::__variant9(_)))
            );
        }
        __location_stack.truncate(__location_stack.len() - 3);
        let mut Exp = match __data_stack.pop().unwrap() {
            Data::__variant6(val) => val,
            _ => unreachable!(),
        };
        __data_stack.pop();
        let mut ExpList1 = match __data_stack.pop().unwrap() {
            Data::__variant9(val) => val,
            _ => unreachable!(),
        };
        let __res = {
            ExpList1.push(Exp);
            ExpList1
        };
        if __push_data {
            __data_stack.push(Self::__variant9(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///ExpList1 -> Exp
    #[inline]
    fn reduce_ExpList1_1(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant6(_)))
            );
        }
        __location_stack.pop();
        let mut Exp = match __data_stack.pop().unwrap() {
            Data::__variant6(val) => val,
            _ => unreachable!(),
        };
        let __res = { vec![Exp] };
        if __push_data {
            __data_stack.push(Self::__variant9(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///ExpList0 -> ExpList1
    #[inline]
    fn reduce_ExpList0_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant9(_)))
            );
        }
        __location_stack.pop();
        let mut ExpList1 = match __data_stack.pop().unwrap() {
            Data::__variant9(val) => val,
            _ => unreachable!(),
        };
        let __res = ExpList1;
        if __push_data {
            __data_stack.push(Self::__variant9(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///ExpList0 ->
    #[inline]
    fn reduce_ExpList0_1(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)] {}
        let __res = { vec![] };
        if __push_data {
            __data_stack.push(Self::__variant9(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///NameList -> NameList comma ident
    #[inline]
    fn reduce_NameList_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__terminals(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::Empty))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 2usize), Some(&
                Data::__variant10(_)))
            );
        }
        __location_stack.truncate(__location_stack.len() - 3);
        let mut ident = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        __data_stack.pop();
        let mut NameList = match __data_stack.pop().unwrap() {
            Data::__variant10(val) => val,
            _ => unreachable!(),
        };
        let __res = {
            NameList.push(ident.into());
            NameList
        };
        if __push_data {
            __data_stack.push(Self::__variant10(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///NameList -> ident
    #[inline]
    fn reduce_NameList_1(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__terminals(_)))
            );
        }
        __location_stack.pop();
        let mut ident = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let __res = { vec![ident.into()] };
        if __push_data {
            __data_stack.push(Self::__variant10(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///AttName -> ident Attrib
    #[inline]
    fn reduce_AttName_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant13(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::__terminals(_)))
            );
        }
        __location_stack.truncate(__location_stack.len() - 2);
        let mut Attrib = match __data_stack.pop().unwrap() {
            Data::__variant13(val) => val,
            _ => unreachable!(),
        };
        let mut ident = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let __res = {
            let span = ident.span();
            statement::AttName::new(ident.into(), Attrib, span)
        };
        if __push_data {
            __data_stack.push(Self::__variant11(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///AttNameList -> AttNameList comma AttName
    #[inline]
    fn reduce_AttNameList_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant11(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::Empty))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 2usize), Some(&
                Data::__variant12(_)))
            );
        }
        __location_stack.truncate(__location_stack.len() - 3);
        let mut AttName = match __data_stack.pop().unwrap() {
            Data::__variant11(val) => val,
            _ => unreachable!(),
        };
        __data_stack.pop();
        let mut AttNameList = match __data_stack.pop().unwrap() {
            Data::__variant12(val) => val,
            _ => unreachable!(),
        };
        let __res = {
            AttNameList.push(AttName);
            AttNameList
        };
        if __push_data {
            __data_stack.push(Self::__variant12(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///AttNameList -> AttName
    #[inline]
    fn reduce_AttNameList_1(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant11(_)))
            );
        }
        __location_stack.pop();
        let mut AttName = match __data_stack.pop().unwrap() {
            Data::__variant11(val) => val,
            _ => unreachable!(),
        };
        let __res = { vec![AttName] };
        if __push_data {
            __data_stack.push(Self::__variant12(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///Attrib -> less ident greater
    #[inline]
    fn reduce_Attrib_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__terminals(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::__terminals(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 2usize), Some(&
                Data::__terminals(_)))
            );
        }
        __location_stack.truncate(__location_stack.len() - 3);
        __data_stack.pop();
        let mut ident = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        __data_stack.pop();
        let __res = {
            let s: SpannedString = ident.into();
            match s.as_str() {
                "const" => Some(statement::Attrib::Const),
                "close" => Some(statement::Attrib::Close),
                _ => {
                    return Err(LuaParseError::UnknownAttribute(s));
                }
            }
        };
        if __push_data {
            __data_stack.push(Self::__variant13(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///Attrib ->
    #[inline]
    fn reduce_Attrib_1(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)] {}
        let __res = { None };
        if __push_data {
            __data_stack.push(Self::__variant13(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///Exp -> numeric_literal
    #[inline]
    fn reduce_Exp_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__terminals(_)))
            );
        }
        __location_stack.pop();
        let mut numeric_literal = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let __res = { Expression::Numeric(numeric_literal.into()) };
        if __push_data {
            __data_stack.push(Self::__variant6(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///Exp -> nil
    #[inline]
    fn reduce_Exp_1(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__terminals(_)))
            );
        }
        __location_stack.pop();
        let mut nil = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let __res = { Expression::Nil(nil.into()) };
        if __push_data {
            __data_stack.push(Self::__variant6(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///Exp -> string_literal
    #[inline]
    fn reduce_Exp_2(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__terminals(_)))
            );
        }
        __location_stack.pop();
        let mut string_literal = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let __res = { Expression::String(string_literal.into()) };
        if __push_data {
            __data_stack.push(Self::__variant6(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///Exp -> bool_
    #[inline]
    fn reduce_Exp_3(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__terminals(_)))
            );
        }
        __location_stack.pop();
        let mut bool_ = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let __res = { Expression::Bool(bool_.into()) };
        if __push_data {
            __data_stack.push(Self::__variant6(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///Exp -> dotdotdot
    #[inline]
    fn reduce_Exp_4(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__terminals(_)))
            );
        }
        __location_stack.pop();
        let mut dotdotdot = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let __res = { Expression::Variadic(dotdotdot.into()) };
        if __push_data {
            __data_stack.push(Self::__variant6(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///Exp -> FunctionDef
    #[inline]
    fn reduce_Exp_5(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant17(_)))
            );
        }
        __location_stack.pop();
        let mut FunctionDef = match __data_stack.pop().unwrap() {
            Data::__variant17(val) => val,
            _ => unreachable!(),
        };
        let __res = { Expression::Function(FunctionDef) };
        if __push_data {
            __data_stack.push(Self::__variant6(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///Exp -> PrefixExp
    #[inline]
    fn reduce_Exp_6(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant6(_)))
            );
        }
        __location_stack.pop();
        let mut PrefixExp = match __data_stack.pop().unwrap() {
            Data::__variant6(val) => val,
            _ => unreachable!(),
        };
        let __res = PrefixExp;
        if __push_data {
            __data_stack.push(Self::__variant6(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///Exp -> TableConstructor
    #[inline]
    fn reduce_Exp_7(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant14(_)))
            );
        }
        __location_stack.pop();
        let mut TableConstructor = match __data_stack.pop().unwrap() {
            Data::__variant14(val) => val,
            _ => unreachable!(),
        };
        let __res = { Expression::Table(TableConstructor) };
        if __push_data {
            __data_stack.push(Self::__variant6(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///Exp -> not_ Exp
    #[inline]
    fn reduce_Exp_8(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant6(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::__terminals(_)))
            );
        }
        __location_stack.truncate(__location_stack.len() - 2);
        let mut Exp = match __data_stack.pop().unwrap() {
            Data::__variant6(val) => val,
            _ => unreachable!(),
        };
        let mut not_ = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let __res = { new_unary_node!(LogicalNot, not_, Exp) };
        if __push_data {
            __data_stack.push(Self::__variant6(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///Exp -> hash Exp
    #[inline]
    fn reduce_Exp_9(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant6(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::__terminals(_)))
            );
        }
        __location_stack.truncate(__location_stack.len() - 2);
        let mut Exp = match __data_stack.pop().unwrap() {
            Data::__variant6(val) => val,
            _ => unreachable!(),
        };
        let mut hash = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let __res = { new_unary_node!(Length, hash, Exp) };
        if __push_data {
            __data_stack.push(Self::__variant6(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///Exp -> minus Exp
    #[inline]
    fn reduce_Exp_10(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant6(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::__terminals(_)))
            );
        }
        __location_stack.truncate(__location_stack.len() - 2);
        let mut Exp = match __data_stack.pop().unwrap() {
            Data::__variant6(val) => val,
            _ => unreachable!(),
        };
        let mut minus = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let __res = { new_unary_node!(Minus, minus, Exp) };
        if __push_data {
            __data_stack.push(Self::__variant6(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///Exp -> plus Exp
    #[inline]
    fn reduce_Exp_11(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant6(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::__terminals(_)))
            );
        }
        __location_stack.truncate(__location_stack.len() - 2);
        let mut Exp = match __data_stack.pop().unwrap() {
            Data::__variant6(val) => val,
            _ => unreachable!(),
        };
        let mut plus = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let __res = { new_unary_node!(Plus, plus, Exp) };
        if __push_data {
            __data_stack.push(Self::__variant6(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///Exp -> tilde Exp
    #[inline]
    fn reduce_Exp_12(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant6(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::__terminals(_)))
            );
        }
        __location_stack.truncate(__location_stack.len() - 2);
        let mut Exp = match __data_stack.pop().unwrap() {
            Data::__variant6(val) => val,
            _ => unreachable!(),
        };
        let mut tilde = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let __res = { new_unary_node!(BitwiseNot, tilde, Exp) };
        if __push_data {
            __data_stack.push(Self::__variant6(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///Exp -> Exp asterisk Exp
    #[inline]
    fn reduce_Exp_13(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant6(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::__terminals(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 2usize), Some(&
                Data::__variant6(_)))
            );
        }
        __location_stack.truncate(__location_stack.len() - 3);
        let mut rhs = match __data_stack.pop().unwrap() {
            Data::__variant6(val) => val,
            _ => unreachable!(),
        };
        let mut asterisk = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let mut lhs = match __data_stack.pop().unwrap() {
            Data::__variant6(val) => val,
            _ => unreachable!(),
        };
        let __res = { new_binary_node!(Mul, asterisk, lhs, rhs) };
        if __push_data {
            __data_stack.push(Self::__variant6(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///Exp -> Exp slash Exp
    #[inline]
    fn reduce_Exp_14(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant6(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::__terminals(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 2usize), Some(&
                Data::__variant6(_)))
            );
        }
        __location_stack.truncate(__location_stack.len() - 3);
        let mut rhs = match __data_stack.pop().unwrap() {
            Data::__variant6(val) => val,
            _ => unreachable!(),
        };
        let mut slash = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let mut lhs = match __data_stack.pop().unwrap() {
            Data::__variant6(val) => val,
            _ => unreachable!(),
        };
        let __res = { new_binary_node!(Div, slash, lhs, rhs) };
        if __push_data {
            __data_stack.push(Self::__variant6(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///Exp -> Exp slashslash Exp
    #[inline]
    fn reduce_Exp_15(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant6(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::__terminals(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 2usize), Some(&
                Data::__variant6(_)))
            );
        }
        __location_stack.truncate(__location_stack.len() - 3);
        let mut rhs = match __data_stack.pop().unwrap() {
            Data::__variant6(val) => val,
            _ => unreachable!(),
        };
        let mut slashslash = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let mut lhs = match __data_stack.pop().unwrap() {
            Data::__variant6(val) => val,
            _ => unreachable!(),
        };
        let __res = { new_binary_node!(FloorDiv, slashslash, lhs, rhs) };
        if __push_data {
            __data_stack.push(Self::__variant6(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///Exp -> Exp percent Exp
    #[inline]
    fn reduce_Exp_16(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant6(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::__terminals(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 2usize), Some(&
                Data::__variant6(_)))
            );
        }
        __location_stack.truncate(__location_stack.len() - 3);
        let mut rhs = match __data_stack.pop().unwrap() {
            Data::__variant6(val) => val,
            _ => unreachable!(),
        };
        let mut percent = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let mut lhs = match __data_stack.pop().unwrap() {
            Data::__variant6(val) => val,
            _ => unreachable!(),
        };
        let __res = { new_binary_node!(Mod, percent, lhs, rhs) };
        if __push_data {
            __data_stack.push(Self::__variant6(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///Exp -> Exp plus Exp
    #[inline]
    fn reduce_Exp_17(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant6(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::__terminals(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 2usize), Some(&
                Data::__variant6(_)))
            );
        }
        __location_stack.truncate(__location_stack.len() - 3);
        let mut rhs = match __data_stack.pop().unwrap() {
            Data::__variant6(val) => val,
            _ => unreachable!(),
        };
        let mut plus = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let mut lhs = match __data_stack.pop().unwrap() {
            Data::__variant6(val) => val,
            _ => unreachable!(),
        };
        let __res = { new_binary_node!(Add, plus, lhs, rhs) };
        if __push_data {
            __data_stack.push(Self::__variant6(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///Exp -> Exp minus Exp
    #[inline]
    fn reduce_Exp_18(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant6(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::__terminals(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 2usize), Some(&
                Data::__variant6(_)))
            );
        }
        __location_stack.truncate(__location_stack.len() - 3);
        let mut rhs = match __data_stack.pop().unwrap() {
            Data::__variant6(val) => val,
            _ => unreachable!(),
        };
        let mut minus = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let mut lhs = match __data_stack.pop().unwrap() {
            Data::__variant6(val) => val,
            _ => unreachable!(),
        };
        let __res = { new_binary_node!(Sub, minus, lhs, rhs) };
        if __push_data {
            __data_stack.push(Self::__variant6(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///Exp -> Exp dotdot Exp
    #[inline]
    fn reduce_Exp_19(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant6(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::__terminals(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 2usize), Some(&
                Data::__variant6(_)))
            );
        }
        __location_stack.truncate(__location_stack.len() - 3);
        let mut rhs = match __data_stack.pop().unwrap() {
            Data::__variant6(val) => val,
            _ => unreachable!(),
        };
        let mut dotdot = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let mut lhs = match __data_stack.pop().unwrap() {
            Data::__variant6(val) => val,
            _ => unreachable!(),
        };
        let __res = { new_binary_node!(Concat, dotdot, lhs, rhs) };
        if __push_data {
            __data_stack.push(Self::__variant6(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///Exp -> Exp lessless Exp
    #[inline]
    fn reduce_Exp_20(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant6(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::__terminals(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 2usize), Some(&
                Data::__variant6(_)))
            );
        }
        __location_stack.truncate(__location_stack.len() - 3);
        let mut rhs = match __data_stack.pop().unwrap() {
            Data::__variant6(val) => val,
            _ => unreachable!(),
        };
        let mut lessless = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let mut lhs = match __data_stack.pop().unwrap() {
            Data::__variant6(val) => val,
            _ => unreachable!(),
        };
        let __res = { new_binary_node!(ShiftLeft, lessless, lhs, rhs) };
        if __push_data {
            __data_stack.push(Self::__variant6(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///Exp -> Exp greatergreater Exp
    #[inline]
    fn reduce_Exp_21(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant6(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::__terminals(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 2usize), Some(&
                Data::__variant6(_)))
            );
        }
        __location_stack.truncate(__location_stack.len() - 3);
        let mut rhs = match __data_stack.pop().unwrap() {
            Data::__variant6(val) => val,
            _ => unreachable!(),
        };
        let mut greatergreater = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let mut lhs = match __data_stack.pop().unwrap() {
            Data::__variant6(val) => val,
            _ => unreachable!(),
        };
        let __res = { new_binary_node!(ShiftRight, greatergreater, lhs, rhs) };
        if __push_data {
            __data_stack.push(Self::__variant6(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///Exp -> Exp ampersand Exp
    #[inline]
    fn reduce_Exp_22(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant6(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::__terminals(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 2usize), Some(&
                Data::__variant6(_)))
            );
        }
        __location_stack.truncate(__location_stack.len() - 3);
        let mut rhs = match __data_stack.pop().unwrap() {
            Data::__variant6(val) => val,
            _ => unreachable!(),
        };
        let mut ampersand = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let mut lhs = match __data_stack.pop().unwrap() {
            Data::__variant6(val) => val,
            _ => unreachable!(),
        };
        let __res = { new_binary_node!(BitwiseAnd, ampersand, lhs, rhs) };
        if __push_data {
            __data_stack.push(Self::__variant6(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///Exp -> Exp tilde Exp
    #[inline]
    fn reduce_Exp_23(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant6(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::__terminals(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 2usize), Some(&
                Data::__variant6(_)))
            );
        }
        __location_stack.truncate(__location_stack.len() - 3);
        let mut rhs = match __data_stack.pop().unwrap() {
            Data::__variant6(val) => val,
            _ => unreachable!(),
        };
        let mut tilde = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let mut lhs = match __data_stack.pop().unwrap() {
            Data::__variant6(val) => val,
            _ => unreachable!(),
        };
        let __res = { new_binary_node!(BitwiseXor, tilde, lhs, rhs) };
        if __push_data {
            __data_stack.push(Self::__variant6(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///Exp -> Exp pipe Exp
    #[inline]
    fn reduce_Exp_24(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant6(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::__terminals(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 2usize), Some(&
                Data::__variant6(_)))
            );
        }
        __location_stack.truncate(__location_stack.len() - 3);
        let mut rhs = match __data_stack.pop().unwrap() {
            Data::__variant6(val) => val,
            _ => unreachable!(),
        };
        let mut pipe = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let mut lhs = match __data_stack.pop().unwrap() {
            Data::__variant6(val) => val,
            _ => unreachable!(),
        };
        let __res = { new_binary_node!(BitwiseOr, pipe, lhs, rhs) };
        if __push_data {
            __data_stack.push(Self::__variant6(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///Exp -> Exp less Exp
    #[inline]
    fn reduce_Exp_25(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant6(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::__terminals(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 2usize), Some(&
                Data::__variant6(_)))
            );
        }
        __location_stack.truncate(__location_stack.len() - 3);
        let mut rhs = match __data_stack.pop().unwrap() {
            Data::__variant6(val) => val,
            _ => unreachable!(),
        };
        let mut less = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let mut lhs = match __data_stack.pop().unwrap() {
            Data::__variant6(val) => val,
            _ => unreachable!(),
        };
        let __res = { new_binary_node!(LessThan, less, lhs, rhs) };
        if __push_data {
            __data_stack.push(Self::__variant6(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///Exp -> Exp lessequal Exp
    #[inline]
    fn reduce_Exp_26(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant6(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::__terminals(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 2usize), Some(&
                Data::__variant6(_)))
            );
        }
        __location_stack.truncate(__location_stack.len() - 3);
        let mut rhs = match __data_stack.pop().unwrap() {
            Data::__variant6(val) => val,
            _ => unreachable!(),
        };
        let mut lessequal = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let mut lhs = match __data_stack.pop().unwrap() {
            Data::__variant6(val) => val,
            _ => unreachable!(),
        };
        let __res = { new_binary_node!(LessEqual, lessequal, lhs, rhs) };
        if __push_data {
            __data_stack.push(Self::__variant6(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///Exp -> Exp greater Exp
    #[inline]
    fn reduce_Exp_27(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant6(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::__terminals(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 2usize), Some(&
                Data::__variant6(_)))
            );
        }
        __location_stack.truncate(__location_stack.len() - 3);
        let mut rhs = match __data_stack.pop().unwrap() {
            Data::__variant6(val) => val,
            _ => unreachable!(),
        };
        let mut greater = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let mut lhs = match __data_stack.pop().unwrap() {
            Data::__variant6(val) => val,
            _ => unreachable!(),
        };
        let __res = { new_binary_node!(GreaterThan, greater, lhs, rhs) };
        if __push_data {
            __data_stack.push(Self::__variant6(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///Exp -> Exp greaterequal Exp
    #[inline]
    fn reduce_Exp_28(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant6(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::__terminals(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 2usize), Some(&
                Data::__variant6(_)))
            );
        }
        __location_stack.truncate(__location_stack.len() - 3);
        let mut rhs = match __data_stack.pop().unwrap() {
            Data::__variant6(val) => val,
            _ => unreachable!(),
        };
        let mut greaterequal = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let mut lhs = match __data_stack.pop().unwrap() {
            Data::__variant6(val) => val,
            _ => unreachable!(),
        };
        let __res = { new_binary_node!(GreaterEqual, greaterequal, lhs, rhs) };
        if __push_data {
            __data_stack.push(Self::__variant6(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///Exp -> Exp tildeequal Exp
    #[inline]
    fn reduce_Exp_29(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant6(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::__terminals(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 2usize), Some(&
                Data::__variant6(_)))
            );
        }
        __location_stack.truncate(__location_stack.len() - 3);
        let mut rhs = match __data_stack.pop().unwrap() {
            Data::__variant6(val) => val,
            _ => unreachable!(),
        };
        let mut tildeequal = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let mut lhs = match __data_stack.pop().unwrap() {
            Data::__variant6(val) => val,
            _ => unreachable!(),
        };
        let __res = { new_binary_node!(NotEqual, tildeequal, lhs, rhs) };
        if __push_data {
            __data_stack.push(Self::__variant6(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///Exp -> Exp equalequal Exp
    #[inline]
    fn reduce_Exp_30(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant6(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::__terminals(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 2usize), Some(&
                Data::__variant6(_)))
            );
        }
        __location_stack.truncate(__location_stack.len() - 3);
        let mut rhs = match __data_stack.pop().unwrap() {
            Data::__variant6(val) => val,
            _ => unreachable!(),
        };
        let mut equalequal = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let mut lhs = match __data_stack.pop().unwrap() {
            Data::__variant6(val) => val,
            _ => unreachable!(),
        };
        let __res = { new_binary_node!(Equal, equalequal, lhs, rhs) };
        if __push_data {
            __data_stack.push(Self::__variant6(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///Exp -> Exp and_ Exp
    #[inline]
    fn reduce_Exp_31(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant6(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::__terminals(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 2usize), Some(&
                Data::__variant6(_)))
            );
        }
        __location_stack.truncate(__location_stack.len() - 3);
        let mut rhs = match __data_stack.pop().unwrap() {
            Data::__variant6(val) => val,
            _ => unreachable!(),
        };
        let mut and_ = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let mut lhs = match __data_stack.pop().unwrap() {
            Data::__variant6(val) => val,
            _ => unreachable!(),
        };
        let __res = { new_binary_node!(LogicalAnd, and_, lhs, rhs) };
        if __push_data {
            __data_stack.push(Self::__variant6(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///Exp -> Exp or_ Exp
    #[inline]
    fn reduce_Exp_32(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant6(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::__terminals(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 2usize), Some(&
                Data::__variant6(_)))
            );
        }
        __location_stack.truncate(__location_stack.len() - 3);
        let mut rhs = match __data_stack.pop().unwrap() {
            Data::__variant6(val) => val,
            _ => unreachable!(),
        };
        let mut or_ = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let mut lhs = match __data_stack.pop().unwrap() {
            Data::__variant6(val) => val,
            _ => unreachable!(),
        };
        let __res = { new_binary_node!(LogicalOr, or_, lhs, rhs) };
        if __push_data {
            __data_stack.push(Self::__variant6(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///Exp -> Exp caret Exp
    #[inline]
    fn reduce_Exp_33(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant6(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::__terminals(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 2usize), Some(&
                Data::__variant6(_)))
            );
        }
        __location_stack.truncate(__location_stack.len() - 3);
        let mut rhs = match __data_stack.pop().unwrap() {
            Data::__variant6(val) => val,
            _ => unreachable!(),
        };
        let mut caret = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let mut lhs = match __data_stack.pop().unwrap() {
            Data::__variant6(val) => val,
            _ => unreachable!(),
        };
        let __res = { new_binary_node!(Pow, caret, lhs, rhs) };
        if __push_data {
            __data_stack.push(Self::__variant6(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///TableConstructor -> lbrace FieldList rbrace
    #[inline]
    fn reduce_TableConstructor_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__terminals(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::__variant15(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 2usize), Some(&
                Data::__terminals(_)))
            );
        }
        __location_stack.truncate(__location_stack.len() - 3);
        let mut rbrace = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let mut FieldList = match __data_stack.pop().unwrap() {
            Data::__variant15(val) => val,
            _ => unreachable!(),
        };
        let mut lbrace = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let __res = {
            let span = lbrace.span().merge_ordered(&rbrace.span());
            expression::ExprTable::new(FieldList, span)
        };
        if __push_data {
            __data_stack.push(Self::__variant14(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///FieldList -> FieldList1
    #[inline]
    fn reduce_FieldList_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant15(_)))
            );
        }
        __location_stack.pop();
        let mut FieldList1 = match __data_stack.pop().unwrap() {
            Data::__variant15(val) => val,
            _ => unreachable!(),
        };
        let __res = FieldList1;
        if __push_data {
            __data_stack.push(Self::__variant15(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///FieldList -> FieldList1 comma
    #[inline]
    fn reduce_FieldList_1(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::Empty))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::__variant15(_)))
            );
        }
        __location_stack.truncate(__location_stack.len() - 2);
        __data_stack.pop();
        let mut FieldList1 = match __data_stack.pop().unwrap() {
            Data::__variant15(val) => val,
            _ => unreachable!(),
        };
        let __res = FieldList1;
        if __push_data {
            __data_stack.push(Self::__variant15(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///FieldList -> FieldList1 semicolon
    #[inline]
    fn reduce_FieldList_2(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__terminals(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::__variant15(_)))
            );
        }
        __location_stack.truncate(__location_stack.len() - 2);
        __data_stack.pop();
        let mut FieldList1 = match __data_stack.pop().unwrap() {
            Data::__variant15(val) => val,
            _ => unreachable!(),
        };
        let __res = FieldList1;
        if __push_data {
            __data_stack.push(Self::__variant15(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///FieldList ->
    #[inline]
    fn reduce_FieldList_3(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)] {}
        let __res = { vec![] };
        if __push_data {
            __data_stack.push(Self::__variant15(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///FieldList1 -> FieldList1 comma Field
    #[inline]
    fn reduce_FieldList1_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant16(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::Empty))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 2usize), Some(&
                Data::__variant15(_)))
            );
        }
        __location_stack.truncate(__location_stack.len() - 3);
        let mut Field = match __data_stack.pop().unwrap() {
            Data::__variant16(val) => val,
            _ => unreachable!(),
        };
        __data_stack.pop();
        let mut FieldList1 = match __data_stack.pop().unwrap() {
            Data::__variant15(val) => val,
            _ => unreachable!(),
        };
        let __res = {
            FieldList1.push(Field);
            FieldList1
        };
        if __push_data {
            __data_stack.push(Self::__variant15(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///FieldList1 -> FieldList1 semicolon Field
    #[inline]
    fn reduce_FieldList1_1(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant16(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::__terminals(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 2usize), Some(&
                Data::__variant15(_)))
            );
        }
        __location_stack.truncate(__location_stack.len() - 3);
        let mut Field = match __data_stack.pop().unwrap() {
            Data::__variant16(val) => val,
            _ => unreachable!(),
        };
        __data_stack.pop();
        let mut FieldList1 = match __data_stack.pop().unwrap() {
            Data::__variant15(val) => val,
            _ => unreachable!(),
        };
        let __res = {
            FieldList1.push(Field);
            FieldList1
        };
        if __push_data {
            __data_stack.push(Self::__variant15(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///FieldList1 -> Field
    #[inline]
    fn reduce_FieldList1_2(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant16(_)))
            );
        }
        __location_stack.pop();
        let mut Field = match __data_stack.pop().unwrap() {
            Data::__variant16(val) => val,
            _ => unreachable!(),
        };
        let __res = { vec![Field] };
        if __push_data {
            __data_stack.push(Self::__variant15(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///Field -> lbracket Exp rbracket equal Exp
    #[inline]
    fn reduce_Field_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant6(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::__terminals(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 2usize), Some(&
                Data::__terminals(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 3usize), Some(&
                Data::__variant6(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 4usize), Some(&
                Data::__terminals(_)))
            );
        }
        __location_stack.truncate(__location_stack.len() - 5);
        let mut v = match __data_stack.pop().unwrap() {
            Data::__variant6(val) => val,
            _ => unreachable!(),
        };
        __data_stack.truncate(__data_stack.len() - 2);
        let mut k = match __data_stack.pop().unwrap() {
            Data::__variant6(val) => val,
            _ => unreachable!(),
        };
        let mut lbracket = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let __res = {
            let span = lbracket.span().merge_ordered(&v.span());
            expression::TableField::KeyValue(
                expression::TableFieldKeyValue::new(k, v, span),
            )
        };
        if __push_data {
            __data_stack.push(Self::__variant16(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///Field -> ident equal Exp
    #[inline]
    fn reduce_Field_1(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant6(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::__terminals(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 2usize), Some(&
                Data::__terminals(_)))
            );
        }
        __location_stack.truncate(__location_stack.len() - 3);
        let mut Exp = match __data_stack.pop().unwrap() {
            Data::__variant6(val) => val,
            _ => unreachable!(),
        };
        __data_stack.pop();
        let mut ident = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let __res = {
            let span = ident.span().merge_ordered(&Exp.span());
            expression::TableField::NameValue(
                expression::TableFieldNameValue::new(ident.into(), Exp, span),
            )
        };
        if __push_data {
            __data_stack.push(Self::__variant16(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///Field -> Exp
    #[inline]
    fn reduce_Field_2(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant6(_)))
            );
        }
        __location_stack.pop();
        let mut Exp = match __data_stack.pop().unwrap() {
            Data::__variant6(val) => val,
            _ => unreachable!(),
        };
        let __res = {
            expression::TableField::Value(expression::TableFieldValue::new(Exp))
        };
        if __push_data {
            __data_stack.push(Self::__variant16(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///FunctionDef -> function_ FuncBody
    #[inline]
    fn reduce_FunctionDef_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant17(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::__terminals(_)))
            );
        }
        __location_stack.truncate(__location_stack.len() - 2);
        let mut FuncBody = match __data_stack.pop().unwrap() {
            Data::__variant17(val) => val,
            _ => unreachable!(),
        };
        let mut function_ = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let __res = {
            let span = function_.span().merge_ordered(&FuncBody.span());
            FuncBody.span = span;
            FuncBody
        };
        if __push_data {
            __data_stack.push(Self::__variant17(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///FuncBody -> lparen ParList? rparen Block end_
    #[inline]
    fn reduce_FuncBody_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__terminals(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::__variant2(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 2usize), Some(&
                Data::__terminals(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 3usize), Some(&
                Data::__variant27(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 4usize), Some(&
                Data::__terminals(_)))
            );
        }
        __location_stack.truncate(__location_stack.len() - 5);
        let mut end_ = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let mut Block = match __data_stack.pop().unwrap() {
            Data::__variant2(val) => val,
            _ => unreachable!(),
        };
        __data_stack.pop();
        let mut ParList = match __data_stack.pop().unwrap() {
            Data::__variant27(val) => val,
            _ => unreachable!(),
        };
        let mut lparen = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let __res = {
            let span = lparen.span().merge_ordered(&end_.span());
            expression::ExprFunction::new(ParList, Block, span)
        };
        if __push_data {
            __data_stack.push(Self::__variant17(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///FuncName1 -> FuncName1 dot ident
    #[inline]
    fn reduce_FuncName1_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__terminals(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::Empty))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 2usize), Some(&
                Data::__variant10(_)))
            );
        }
        __location_stack.truncate(__location_stack.len() - 3);
        let mut ident = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        __data_stack.pop();
        let mut FuncName1 = match __data_stack.pop().unwrap() {
            Data::__variant10(val) => val,
            _ => unreachable!(),
        };
        let __res = {
            FuncName1.push(ident.into());
            FuncName1
        };
        if __push_data {
            __data_stack.push(Self::__variant10(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///FuncName1 -> ident
    #[inline]
    fn reduce_FuncName1_1(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__terminals(_)))
            );
        }
        __location_stack.pop();
        let mut ident = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let __res = { vec![ident.into()] };
        if __push_data {
            __data_stack.push(Self::__variant10(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///FuncName -> FuncName1 colon ident
    #[inline]
    fn reduce_FuncName_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__terminals(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::Empty))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 2usize), Some(&
                Data::__variant10(_)))
            );
        }
        __location_stack.truncate(__location_stack.len() - 3);
        let mut ident = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        __data_stack.pop();
        let mut FuncName1 = match __data_stack.pop().unwrap() {
            Data::__variant10(val) => val,
            _ => unreachable!(),
        };
        let __res = {
            let span = FuncName1.first().unwrap().span().merge_ordered(&ident.span());
            statement::FunctionName::new(FuncName1, Some(ident.into()), span)
        };
        if __push_data {
            __data_stack.push(Self::__variant18(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///FuncName -> FuncName1
    #[inline]
    fn reduce_FuncName_1(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant10(_)))
            );
        }
        __location_stack.pop();
        let mut FuncName1 = match __data_stack.pop().unwrap() {
            Data::__variant10(val) => val,
            _ => unreachable!(),
        };
        let __res = {
            let span = FuncName1
                .first()
                .unwrap()
                .span()
                .merge_ordered(&FuncName1.last().unwrap().span());
            statement::FunctionName::new(FuncName1, None, span)
        };
        if __push_data {
            __data_stack.push(Self::__variant18(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///ParList -> NameList (comma, dotdotdot)?
    #[inline]
    fn reduce_ParList_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant26(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::__variant10(_)))
            );
        }
        __location_stack.truncate(__location_stack.len() - 2);
        let mut var = match __data_stack.pop().unwrap() {
            Data::__variant26(val) => val,
            _ => unreachable!(),
        };
        let mut NameList = match __data_stack.pop().unwrap() {
            Data::__variant10(val) => val,
            _ => unreachable!(),
        };
        let __res = {
            if let Some(var) = var {
                let span = NameList.first().unwrap().span().merge_ordered(&var.span());
                expression::ParameterList::new(NameList, true, span)
            } else {
                let span = NameList.first().unwrap().span();
                expression::ParameterList::new(NameList, false, span)
            }
        };
        if __push_data {
            __data_stack.push(Self::__variant19(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///ParList -> dotdotdot
    #[inline]
    fn reduce_ParList_1(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__terminals(_)))
            );
        }
        __location_stack.pop();
        let mut dotdotdot = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let __res = {
            expression::ParameterList::new(Vec::new(), true, dotdotdot.span())
        };
        if __push_data {
            __data_stack.push(Self::__variant19(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///Statement+ -> Statement
    #[inline]
    fn reduce__StatementPlus27_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant3(_)))
            );
        }
        __location_stack.pop();
        let mut A = match __data_stack.pop().unwrap() {
            Data::__variant3(val) => val,
            _ => unreachable!(),
        };
        let __res = { vec![A] };
        if __push_data {
            __data_stack.push(Self::__variant20(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///Statement+ -> Statement+ Statement
    #[inline]
    fn reduce__StatementPlus27_1(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant3(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::__variant20(_)))
            );
        }
        __location_stack.truncate(__location_stack.len() - 2);
        let mut A = match __data_stack.pop().unwrap() {
            Data::__variant3(val) => val,
            _ => unreachable!(),
        };
        let mut Ap = match __data_stack.pop().unwrap() {
            Data::__variant20(val) => val,
            _ => unreachable!(),
        };
        let __res = {
            Ap.push(A);
            Ap
        };
        if __push_data {
            __data_stack.push(Self::__variant20(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///Statement* -> Statement+
    #[inline]
    fn reduce__StatementStar28_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant20(_)))
            );
        }
        __location_stack.pop();
        let mut __token0 = match __data_stack.pop().unwrap() {
            Data::__variant20(val) => val,
            _ => unreachable!(),
        };
        let __res = __token0;
        if __push_data {
            __data_stack.push(Self::__variant20(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///Statement* ->
    #[inline]
    fn reduce__StatementStar28_1(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)] {}
        let __res = { vec![] };
        if __push_data {
            __data_stack.push(Self::__variant20(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///ReturnStatement? -> ReturnStatement
    #[inline]
    fn reduce__ReturnStatementQuestion29_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant5(_)))
            );
        }
        __location_stack.pop();
        let mut A = match __data_stack.pop().unwrap() {
            Data::__variant5(val) => val,
            _ => unreachable!(),
        };
        let __res = Some(A);
        if __push_data {
            __data_stack.push(Self::__variant21(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///ReturnStatement? ->
    #[inline]
    fn reduce__ReturnStatementQuestion29_1(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)] {}
        let __res = { None };
        if __push_data {
            __data_stack.push(Self::__variant21(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///ElseIf+ -> ElseIf
    #[inline]
    fn reduce__ElseIfPlus30_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant4(_)))
            );
        }
        __location_stack.pop();
        let mut A = match __data_stack.pop().unwrap() {
            Data::__variant4(val) => val,
            _ => unreachable!(),
        };
        let __res = { vec![A] };
        if __push_data {
            __data_stack.push(Self::__variant22(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///ElseIf+ -> ElseIf+ ElseIf
    #[inline]
    fn reduce__ElseIfPlus30_1(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant4(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::__variant22(_)))
            );
        }
        __location_stack.truncate(__location_stack.len() - 2);
        let mut A = match __data_stack.pop().unwrap() {
            Data::__variant4(val) => val,
            _ => unreachable!(),
        };
        let mut Ap = match __data_stack.pop().unwrap() {
            Data::__variant22(val) => val,
            _ => unreachable!(),
        };
        let __res = {
            Ap.push(A);
            Ap
        };
        if __push_data {
            __data_stack.push(Self::__variant22(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///ElseIf* -> ElseIf+
    #[inline]
    fn reduce__ElseIfStar31_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant22(_)))
            );
        }
        __location_stack.pop();
        let mut __token0 = match __data_stack.pop().unwrap() {
            Data::__variant22(val) => val,
            _ => unreachable!(),
        };
        let __res = __token0;
        if __push_data {
            __data_stack.push(Self::__variant22(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///ElseIf* ->
    #[inline]
    fn reduce__ElseIfStar31_1(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)] {}
        let __res = { vec![] };
        if __push_data {
            __data_stack.push(Self::__variant22(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///(else_, Block) -> else_ Block
    #[inline]
    fn reduce__Group32_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant2(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::Empty))
            );
        }
        __location_stack.truncate(__location_stack.len() - 2);
        let mut __token1 = match __data_stack.pop().unwrap() {
            Data::__variant2(val) => val,
            _ => unreachable!(),
        };
        __data_stack.pop();
        let __res = __token1;
        if __push_data {
            __data_stack.push(Self::__variant2(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///(else_, Block)? -> (else_, Block)
    #[inline]
    fn reduce___Group32Question33_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant2(_)))
            );
        }
        __location_stack.pop();
        let mut A = match __data_stack.pop().unwrap() {
            Data::__variant2(val) => val,
            _ => unreachable!(),
        };
        let __res = Some(A);
        if __push_data {
            __data_stack.push(Self::__variant23(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///(else_, Block)? ->
    #[inline]
    fn reduce___Group32Question33_1(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)] {}
        let __res = { None };
        if __push_data {
            __data_stack.push(Self::__variant23(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///(comma, Exp) -> comma Exp
    #[inline]
    fn reduce__Group34_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant6(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::Empty))
            );
        }
        __location_stack.truncate(__location_stack.len() - 2);
        let mut __token1 = match __data_stack.pop().unwrap() {
            Data::__variant6(val) => val,
            _ => unreachable!(),
        };
        __data_stack.pop();
        let __res = __token1;
        if __push_data {
            __data_stack.push(Self::__variant6(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///(comma, Exp)? -> (comma, Exp)
    #[inline]
    fn reduce___Group34Question35_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant6(_)))
            );
        }
        __location_stack.pop();
        let mut A = match __data_stack.pop().unwrap() {
            Data::__variant6(val) => val,
            _ => unreachable!(),
        };
        let __res = Some(A);
        if __push_data {
            __data_stack.push(Self::__variant24(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///(comma, Exp)? ->
    #[inline]
    fn reduce___Group34Question35_1(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)] {}
        let __res = { None };
        if __push_data {
            __data_stack.push(Self::__variant24(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///(equal, ExpList1) -> equal ExpList1
    #[inline]
    fn reduce__Group36_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant9(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::__terminals(_)))
            );
        }
        __location_stack.truncate(__location_stack.len() - 2);
        let mut __token1 = match __data_stack.pop().unwrap() {
            Data::__variant9(val) => val,
            _ => unreachable!(),
        };
        __data_stack.pop();
        let __res = __token1;
        if __push_data {
            __data_stack.push(Self::__variant9(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///(equal, ExpList1)? -> (equal, ExpList1)
    #[inline]
    fn reduce___Group36Question37_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant9(_)))
            );
        }
        __location_stack.pop();
        let mut A = match __data_stack.pop().unwrap() {
            Data::__variant9(val) => val,
            _ => unreachable!(),
        };
        let __res = Some(A);
        if __push_data {
            __data_stack.push(Self::__variant25(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///(equal, ExpList1)? ->
    #[inline]
    fn reduce___Group36Question37_1(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)] {}
        let __res = { None };
        if __push_data {
            __data_stack.push(Self::__variant25(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///semicolon? -> semicolon
    #[inline]
    fn reduce__semicolonQuestion38_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__terminals(_)))
            );
        }
        __location_stack.pop();
        let mut A = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let __res = Some(A);
        if __push_data {
            __data_stack.push(Self::__variant26(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///semicolon? ->
    #[inline]
    fn reduce__semicolonQuestion38_1(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)] {}
        let __res = { None };
        if __push_data {
            __data_stack.push(Self::__variant26(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///ParList? -> ParList
    #[inline]
    fn reduce__ParListQuestion39_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant19(_)))
            );
        }
        __location_stack.pop();
        let mut A = match __data_stack.pop().unwrap() {
            Data::__variant19(val) => val,
            _ => unreachable!(),
        };
        let __res = Some(A);
        if __push_data {
            __data_stack.push(Self::__variant27(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///ParList? ->
    #[inline]
    fn reduce__ParListQuestion39_1(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)] {}
        let __res = { None };
        if __push_data {
            __data_stack.push(Self::__variant27(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///(comma, dotdotdot) -> comma dotdotdot
    #[inline]
    fn reduce__Group40_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__terminals(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::Empty))
            );
        }
        __location_stack.truncate(__location_stack.len() - 2);
        let mut __token1 = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        __data_stack.pop();
        let __res = __token1;
        if __push_data {
            __data_stack.push(Self::__terminals(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///(comma, dotdotdot)? -> (comma, dotdotdot)
    #[inline]
    fn reduce___Group40Question41_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__terminals(_)))
            );
        }
        __location_stack.pop();
        let mut A = match __data_stack.pop().unwrap() {
            Data::__terminals(val) => val,
            _ => unreachable!(),
        };
        let __res = Some(A);
        if __push_data {
            __data_stack.push(Self::__variant26(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
    ///(comma, dotdotdot)? ->
    #[inline]
    fn reduce___Group40Question41_1(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)] {}
        let __res = { None };
        if __push_data {
            __data_stack.push(Self::__variant26(__res));
        } else {
            __data_stack.push(Self::Empty);
        }
        Ok(())
    }
}
#[rustfmt::skip]
#[allow(
    unused_braces,
    unused_parens,
    non_snake_case,
    non_camel_case_types,
    unused_variables
)]
impl ::rusty_lr::parser::semantic_value::SemanticValue for Data {
    type Term = Token;
    type NonTerm = NonTerminals;
    type ReduceActionError = LuaParseError;
    type UserData = ();
    type Location = ::rusty_lr::DefaultLocation;
    fn new_empty() -> Self {
        Self::Empty
    }
    fn new_terminal(term: Self::Term) -> Self {
        Self::__terminals(term)
    }
    fn reduce_action(
        data_stack: &mut Vec<Self>,
        location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        push_data: bool,
        rule_index: usize,
        shift: &mut bool,
        lookahead: &::rusty_lr::TerminalSymbol<Self::Term>,
        user_data: &mut Self::UserData,
        location0: &mut Self::Location,
    ) -> Result<(), Self::ReduceActionError> {
        match rule_index {
            0usize => {
                Self::reduce_ChunkOrExpressions_0(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            1usize => {
                Self::reduce_ChunkOrExpressions_1(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            2usize => {
                Self::reduce_Block_0(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            3usize => {
                Self::reduce_Statement_0(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            4usize => {
                Self::reduce_Statement_1(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            5usize => {
                Self::reduce_Statement_2(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            6usize => {
                Self::reduce_Statement_3(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            7usize => {
                Self::reduce_Statement_4(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            8usize => {
                Self::reduce_Statement_5(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            9usize => {
                Self::reduce_Statement_6(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            10usize => {
                Self::reduce_Statement_7(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            11usize => {
                Self::reduce_Statement_8(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            12usize => {
                Self::reduce_Statement_9(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            13usize => {
                Self::reduce_Statement_10(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            14usize => {
                Self::reduce_Statement_11(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            15usize => {
                Self::reduce_Statement_12(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            16usize => {
                Self::reduce_Statement_13(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            17usize => {
                Self::reduce_Statement_14(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            18usize => {
                Self::reduce_ElseIf_0(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            19usize => {
                Self::reduce_ReturnStatement_0(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            20usize => {
                Self::reduce_Var_0(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            21usize => {
                Self::reduce_Var_1(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            22usize => {
                Self::reduce_Var_2(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            23usize => {
                Self::reduce_PrefixExp_0(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            24usize => {
                Self::reduce_PrefixExp_1(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            25usize => {
                Self::reduce_PrefixExp_2(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            26usize => {
                Self::reduce_FunctionCall_0(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            27usize => {
                Self::reduce_FunctionCall_1(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            28usize => {
                Self::reduce_Args_0(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            29usize => {
                Self::reduce_Args_1(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            30usize => {
                Self::reduce_Args_2(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            31usize => {
                Self::reduce_VarList_0(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            32usize => {
                Self::reduce_VarList_1(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            33usize => {
                Self::reduce_ExpList1_0(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            34usize => {
                Self::reduce_ExpList1_1(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            35usize => {
                Self::reduce_ExpList0_0(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            36usize => {
                Self::reduce_ExpList0_1(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            37usize => {
                Self::reduce_NameList_0(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            38usize => {
                Self::reduce_NameList_1(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            39usize => {
                Self::reduce_AttName_0(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            40usize => {
                Self::reduce_AttNameList_0(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            41usize => {
                Self::reduce_AttNameList_1(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            42usize => {
                Self::reduce_Attrib_0(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            43usize => {
                Self::reduce_Attrib_1(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            44usize => {
                Self::reduce_Exp_0(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            45usize => {
                Self::reduce_Exp_1(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            46usize => {
                Self::reduce_Exp_2(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            47usize => {
                Self::reduce_Exp_3(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            48usize => {
                Self::reduce_Exp_4(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            49usize => {
                Self::reduce_Exp_5(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            50usize => {
                Self::reduce_Exp_6(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            51usize => {
                Self::reduce_Exp_7(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            52usize => {
                Self::reduce_Exp_8(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            53usize => {
                Self::reduce_Exp_9(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            54usize => {
                Self::reduce_Exp_10(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            55usize => {
                Self::reduce_Exp_11(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            56usize => {
                Self::reduce_Exp_12(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            57usize => {
                Self::reduce_Exp_13(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            58usize => {
                Self::reduce_Exp_14(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            59usize => {
                Self::reduce_Exp_15(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            60usize => {
                Self::reduce_Exp_16(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            61usize => {
                Self::reduce_Exp_17(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            62usize => {
                Self::reduce_Exp_18(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            63usize => {
                Self::reduce_Exp_19(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            64usize => {
                Self::reduce_Exp_20(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            65usize => {
                Self::reduce_Exp_21(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            66usize => {
                Self::reduce_Exp_22(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            67usize => {
                Self::reduce_Exp_23(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            68usize => {
                Self::reduce_Exp_24(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            69usize => {
                Self::reduce_Exp_25(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            70usize => {
                Self::reduce_Exp_26(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            71usize => {
                Self::reduce_Exp_27(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            72usize => {
                Self::reduce_Exp_28(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            73usize => {
                Self::reduce_Exp_29(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            74usize => {
                Self::reduce_Exp_30(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            75usize => {
                Self::reduce_Exp_31(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            76usize => {
                Self::reduce_Exp_32(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            77usize => {
                Self::reduce_Exp_33(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            78usize => {
                Self::reduce_TableConstructor_0(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            79usize => {
                Self::reduce_FieldList_0(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            80usize => {
                Self::reduce_FieldList_1(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            81usize => {
                Self::reduce_FieldList_2(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            82usize => {
                Self::reduce_FieldList_3(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            83usize => {
                Self::reduce_FieldList1_0(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            84usize => {
                Self::reduce_FieldList1_1(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            85usize => {
                Self::reduce_FieldList1_2(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            86usize => {
                Self::reduce_Field_0(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            87usize => {
                Self::reduce_Field_1(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            88usize => {
                Self::reduce_Field_2(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            89usize => {
                Self::reduce_FunctionDef_0(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            90usize => {
                Self::reduce_FuncBody_0(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            91usize => {
                Self::reduce_FuncName1_0(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            92usize => {
                Self::reduce_FuncName1_1(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            93usize => {
                Self::reduce_FuncName_0(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            94usize => {
                Self::reduce_FuncName_1(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            95usize => {
                Self::reduce_ParList_0(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            96usize => {
                Self::reduce_ParList_1(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            97usize => {
                Self::reduce__StatementPlus27_0(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            98usize => {
                Self::reduce__StatementPlus27_1(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            99usize => {
                Self::reduce__StatementStar28_0(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            100usize => {
                Self::reduce__StatementStar28_1(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            101usize => {
                Self::reduce__ReturnStatementQuestion29_0(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            102usize => {
                Self::reduce__ReturnStatementQuestion29_1(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            103usize => {
                Self::reduce__ElseIfPlus30_0(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            104usize => {
                Self::reduce__ElseIfPlus30_1(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            105usize => {
                Self::reduce__ElseIfStar31_0(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            106usize => {
                Self::reduce__ElseIfStar31_1(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            107usize => {
                Self::reduce__Group32_0(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            108usize => {
                Self::reduce___Group32Question33_0(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            109usize => {
                Self::reduce___Group32Question33_1(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            110usize => {
                Self::reduce__Group34_0(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            111usize => {
                Self::reduce___Group34Question35_0(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            112usize => {
                Self::reduce___Group34Question35_1(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            113usize => {
                Self::reduce__Group36_0(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            114usize => {
                Self::reduce___Group36Question37_0(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            115usize => {
                Self::reduce___Group36Question37_1(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            116usize => {
                Self::reduce__semicolonQuestion38_0(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            117usize => {
                Self::reduce__semicolonQuestion38_1(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            118usize => {
                Self::reduce__ParListQuestion39_0(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            119usize => {
                Self::reduce__ParListQuestion39_1(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            120usize => {
                Self::reduce__Group40_0(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            121usize => {
                Self::reduce___Group40Question41_0(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            122usize => {
                Self::reduce___Group40Question41_1(
                    data_stack,
                    location_stack,
                    push_data,
                    shift,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            _ => {
                unreachable!("Invalid Rule: {}", rule_index);
            }
        }
    }
}
/// A lightweight parser struct that references the static parser tables and production rules.
///
/// Since this struct only holds `'static` references to shared, read-only static parser tables,
/// it is extremely cheap to instantiate, copy, or clone, and takes very little space.
#[allow(
    unused_braces,
    unused_parens,
    unused_variables,
    non_snake_case,
    unused_mut
)]
#[derive(Clone, Copy)]
pub struct Parser;
unsafe impl ::std::marker::Send for Parser {}
unsafe impl ::std::marker::Sync for Parser {}
#[rustfmt::skip]
impl ::rusty_lr::parser::Parser for Parser {
    type Term = Token;
    type TermClass = TerminalClasses;
    type NonTerm = NonTerminals;
    type StateIndex = u8;
    type ReduceRules = ::rusty_lr::parser::table::ArrayVec<u8, 2usize>;
    type Tables = Tables;
    const ERROR_USED: bool = false;
    fn get_tables() -> &'static Tables {
        static TABLES: std::sync::OnceLock<Tables> = std::sync::OnceLock::new();
        TABLES
            .get_or_init(|| {
                static RULE_NAMES: &[u32] = &[
                    0, 0, 1, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 3, 4, 5, 5, 5,
                    6, 6, 6, 7, 7, 8, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13, 14, 14, 15,
                    15, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16,
                    16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16,
                    16, 17, 18, 18, 18, 18, 19, 19, 19, 20, 20, 20, 21, 22, 23, 23, 24,
                    24, 25, 25, 26, 26, 27, 27, 28, 28, 29, 29, 30, 30, 31, 32, 32, 33,
                    34, 34, 35, 36, 36, 37, 37, 38, 38, 39, 40, 40, 41,
                ];
                static RULE_LENGTHS: &[u32] = &[
                    1, 1, 2, 1, 3, 1, 3, 1, 2, 3, 5, 4, 7, 10, 7, 3, 4, 3, 4, 3, 1, 4, 3,
                    1, 1, 3, 2, 4, 3, 1, 1, 3, 1, 3, 1, 1, 0, 3, 1, 2, 3, 1, 3, 0, 1, 1,
                    1, 1, 1, 1, 1, 1, 2, 2, 2, 2, 2, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3,
                    3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 1, 2, 2, 0, 3, 3, 1, 5, 3, 1, 2, 5, 3,
                    1, 3, 1, 2, 1, 1, 2, 1, 0, 1, 0, 1, 2, 1, 0, 2, 1, 0, 2, 1, 0, 2, 1,
                    0, 1, 0, 1, 0, 2, 1, 0, 3,
                ];
                static SHIFT_TERM_DATA: &[u32] = &[
                    2147516476, 2147549184, 2147581953, 2147614722, 2147647491,
                    2147680260, 2147713029, 2147745798, 2147778571, 2147811341,
                    2147844121, 2147876891, 2150137887, 2150236192, 2147975205,
                    2150268967, 2150301736, 2150334508, 2154659885, 2150694958,
                    2150760495, 2151088177, 2148433970, 2151481396, 2151514168,
                    2147549184, 2147581953, 2147614722, 2147647491, 2147680260,
                    2147713029, 2147745798, 2147778571, 2147811341, 2147844121,
                    2147876891, 2147975205, 2148007981, 2148433970, 2147549184,
                    2147581953, 2147614722, 2147647491, 2147680260, 2147713029,
                    2147745798, 2147778571, 2147811341, 2147844121, 2147876891,
                    2147975205, 2148007981, 2148433970, 2147549184, 2147581953,
                    2147614722, 2147647491, 2147680260, 2147713029, 2147745798,
                    2147778571, 2147811341, 2147844121, 2147876891, 2147975205,
                    2148007981, 2148433970, 2147549184, 2147581953, 2147614722,
                    2147647491, 2147680260, 2147713029, 2147745798, 2147778571,
                    2147811341, 2147844121, 2147876891, 2147975205, 2148007981,
                    2148433970, 2147549184, 2147581953, 2147614722, 2147647491,
                    2147680260, 2147713029, 2147745798, 2147778571, 2147811341,
                    2147844121, 2147876891, 2147975205, 2148007981, 2148433970,
                    2147909632, 2147581953, 2147614722, 2147647491, 2147680260,
                    2147713029, 2147745798, 2147778571, 2147811341, 2147844121,
                    2147876891, 2150105117, 2147975205, 2148007981, 2148433970,
                    2147942424, 2147549184, 2147581953, 2147614722, 2147647491,
                    2147680260, 2147713029, 2147745798, 2147778571, 2147811341,
                    2147844121, 2147876891, 2147975205, 2148007981, 2148433970,
                    2148040729, 2148073472, 2148106277, 688162, 2148204544, 2148237349,
                    2148401178, 2147549184, 2147844121, 2150137887, 2150236192,
                    2150268967, 2150301736, 2150334508, 2150432813, 2150694958,
                    2150760495, 2151088177, 2151481396, 2151514168, 2147549184,
                    2147581953, 2147614722, 2147647491, 2147680260, 2147713029,
                    2147745798, 2147778571, 2147811341, 2147844121, 2147876891,
                    2147975205, 2148007981, 2148433970, 2148499457, 2148532249,
                    2147876891, 2151907357, 4620321, 4751395, 2147549184, 2147581953,
                    2147614722, 2147647491, 2147680260, 2147713029, 2147745798,
                    2147778571, 2147811341, 2147844121, 2147876891, 2147975205,
                    2148007981, 2148433970, 2148630533, 2149089286, 2148696071,
                    2148892680, 2148958217, 2148761610, 2149154828, 2149416973,
                    2149482510, 2149220367, 2149351440, 2149023761, 2149548050,
                    2149613587, 2149679124, 2149744661, 2149810198, 2149875735,
                    2149941274, 2149285924, 2149974054, 2150039603, 2147549184,
                    2147581953, 2147614722, 2147647491, 2147680260, 2147713029,
                    2147745798, 2147778571, 2147811341, 2147844121, 2147876891,
                    2147975205, 2148007981, 2148433970, 2148696071, 2148892680,
                    2148958217, 2148761610, 2149023761, 2147549184, 2147581953,
                    2147614722, 2147647491, 2147680260, 2147713029, 2147745798,
                    2147778571, 2147811341, 2147844121, 2147876891, 2147975205,
                    2148007981, 2148433970, 2148761610, 2147549184, 2147581953,
                    2147614722, 2147647491, 2147680260, 2147713029, 2147745798,
                    2147778571, 2147811341, 2147844121, 2147876891, 2147975205,
                    2148007981, 2148433970, 2148761610, 2147549184, 2147581953,
                    2147614722, 2147647491, 2147680260, 2147713029, 2147745798,
                    2147778571, 2147811341, 2147844121, 2147876891, 2147975205,
                    2148007981, 2148433970, 2148761610, 2147549184, 2147581953,
                    2147614722, 2147647491, 2147680260, 2147713029, 2147745798,
                    2147778571, 2147811341, 2147844121, 2147876891, 2147975205,
                    2148007981, 2148433970, 2148761610, 2147549184, 2147581953,
                    2147614722, 2147647491, 2147680260, 2147713029, 2147745798,
                    2147778571, 2147811341, 2147844121, 2147876891, 2147975205,
                    2148007981, 2148433970, 2148761610, 2147549184, 2147581953,
                    2147614722, 2147647491, 2147680260, 2147713029, 2147745798,
                    2147778571, 2147811341, 2147844121, 2147876891, 2147975205,
                    2148007981, 2148433970, 2148696071, 2148892680, 2148958217,
                    2148761610, 2149023761, 2147549184, 2147581953, 2147614722,
                    2147647491, 2147680260, 2147713029, 2147745798, 2147778571,
                    2147811341, 2147844121, 2147876891, 2147975205, 2148007981,
                    2148433970, 2148630533, 2149089286, 2148696071, 2148892680,
                    2148958217, 2148761610, 2149220367, 2149351440, 2149023761,
                    2149285924, 2147549184, 2147581953, 2147614722, 2147647491,
                    2147680260, 2147713029, 2147745798, 2147778571, 2147811341,
                    2147844121, 2147876891, 2147975205, 2148007981, 2148433970,
                    2148630533, 2149089286, 2148696071, 2148892680, 2148958217,
                    2148761610, 2149023761, 2149285924, 2147549184, 2147581953,
                    2147614722, 2147647491, 2147680260, 2147713029, 2147745798,
                    2147778571, 2147811341, 2147844121, 2147876891, 2147975205,
                    2148007981, 2148433970, 2148630533, 2149089286, 2148696071,
                    2148892680, 2148958217, 2148761610, 2149023761, 2149285924,
                    2147549184, 2147581953, 2147614722, 2147647491, 2147680260,
                    2147713029, 2147745798, 2147778571, 2147811341, 2147844121,
                    2147876891, 2147975205, 2148007981, 2148433970, 2148630533,
                    2149089286, 2148696071, 2148892680, 2148958217, 2148761610,
                    2149023761, 2149285924, 2147549184, 2147581953, 2147614722,
                    2147647491, 2147680260, 2147713029, 2147745798, 2147778571,
                    2147811341, 2147844121, 2147876891, 2147975205, 2148007981,
                    2148433970, 2148630533, 2149089286, 2148696071, 2148892680,
                    2148958217, 2148761610, 2149154828, 2149220367, 2149351440,
                    2149023761, 2149285924, 2147549184, 2147581953, 2147614722,
                    2147647491, 2147680260, 2147713029, 2147745798, 2147778571,
                    2147811341, 2147844121, 2147876891, 2147975205, 2148007981,
                    2148433970, 2148630533, 2149089286, 2148696071, 2148892680,
                    2148958217, 2148761610, 2149154828, 2149416973, 2149220367,
                    2149351440, 2149023761, 2149285924, 2147549184, 2147581953,
                    2147614722, 2147647491, 2147680260, 2147713029, 2147745798,
                    2147778571, 2147811341, 2147844121, 2147876891, 2147975205,
                    2148007981, 2148433970, 2148630533, 2149089286, 2148696071,
                    2148892680, 2148958217, 2148761610, 2149154828, 2149416973,
                    2149482510, 2149220367, 2149351440, 2149023761, 2149285924,
                    2147549184, 2147581953, 2147614722, 2147647491, 2147680260,
                    2147713029, 2147745798, 2147778571, 2147811341, 2147844121,
                    2147876891, 2147975205, 2148007981, 2148433970, 2148630533,
                    2149089286, 2148696071, 2148892680, 2148958217, 2148761610,
                    2149154828, 2149416973, 2149482510, 2149220367, 2149351440,
                    2149023761, 2149285924, 2147549184, 2147581953, 2147614722,
                    2147647491, 2147680260, 2147713029, 2147745798, 2147778571,
                    2147811341, 2147844121, 2147876891, 2147975205, 2148007981,
                    2148433970, 2148630533, 2149089286, 2148696071, 2148892680,
                    2148958217, 2148761610, 2149154828, 2149416973, 2149482510,
                    2149220367, 2149351440, 2149023761, 2149285924, 2147549184,
                    2147581953, 2147614722, 2147647491, 2147680260, 2147713029,
                    2147745798, 2147778571, 2147811341, 2147844121, 2147876891,
                    2147975205, 2148007981, 2148433970, 2148630533, 2149089286,
                    2148696071, 2148892680, 2148958217, 2148761610, 2149154828,
                    2149416973, 2149482510, 2149220367, 2149351440, 2149023761,
                    2149285924, 2147549184, 2147581953, 2147614722, 2147647491,
                    2147680260, 2147713029, 2147745798, 2147778571, 2147811341,
                    2147844121, 2147876891, 2147975205, 2148007981, 2148433970,
                    2148630533, 2149089286, 2148696071, 2148892680, 2148958217,
                    2148761610, 2149154828, 2149416973, 2149482510, 2149220367,
                    2149351440, 2149023761, 2149285924, 2147549184, 2147581953,
                    2147614722, 2147647491, 2147680260, 2147713029, 2147745798,
                    2147778571, 2147811341, 2147844121, 2147876891, 2147975205,
                    2148007981, 2148433970, 2148630533, 2149089286, 2148696071,
                    2148892680, 2148958217, 2148761610, 2149154828, 2149416973,
                    2149482510, 2149220367, 2149351440, 2149023761, 2149285924,
                    2147549184, 2147581953, 2147614722, 2147647491, 2147680260,
                    2147713029, 2147745798, 2147778571, 2147811341, 2147844121,
                    2147876891, 2147975205, 2148007981, 2148433970, 2148630533,
                    2149089286, 2148696071, 2148892680, 2148958217, 2148761610,
                    2149154828, 2149416973, 2149482510, 2149220367, 2149351440,
                    2149023761, 2149548050, 2149613587, 2149679124, 2149744661,
                    2149810198, 2149875735, 2149285924, 2147549184, 2147581953,
                    2147614722, 2147647491, 2147680260, 2147713029, 2147745798,
                    2147778571, 2147811341, 2147844121, 2147876891, 2147975205,
                    2148007981, 2148433970, 2148630533, 2149089286, 2148696071,
                    2148892680, 2148958217, 2148761610, 2149154828, 2149416973,
                    2149482510, 2149220367, 2149351440, 2149023761, 2149548050,
                    2149613587, 2149679124, 2149744661, 2149810198, 2149875735,
                    2149285924, 2149974054, 2147549184, 2147581953, 2147614722,
                    2147647491, 2147680260, 2147713029, 2147745798, 2147778571,
                    2147811341, 2147844121, 2147876891, 2147975205, 2148007981,
                    2148433970, 2150170624, 2150203423, 2147549184, 2147844121,
                    2150137887, 2150236192, 2150268967, 2150301736, 2150334508,
                    2150432813, 2150694958, 2150760495, 2151088177, 2151481396,
                    2151514168, 2150367232, 2150400024, 2147549184, 2147581953,
                    2147614722, 2147647491, 2147680260, 2147713029, 2147745798,
                    2147778571, 2147811341, 2147844121, 2147876891, 2147975205,
                    2148007981, 2148433970, 2150465536, 3047457, 3112995, 2150563840,
                    2150629376, 2148040729, 2150727680, 2147549184, 2147581953,
                    2147614722, 2147647491, 2147680260, 2147713029, 2147745798,
                    2147778571, 2147811341, 2147844121, 2147876891, 2147975205,
                    2148007981, 2148433970, 2148630533, 2149089286, 2148696071,
                    2148892680, 2148958217, 2148761610, 2149154828, 2149416973,
                    2149482510, 2149220367, 2149351440, 2149023761, 2149548050,
                    2149613587, 2149679124, 2149744661, 2149810198, 2149875735,
                    2149285924, 2149974054, 2150039603, 2150858780, 2150924320, 3506210,
                    2147909632, 2147581953, 2147614722, 2147647491, 2147680260,
                    2147713029, 2147745798, 2147778571, 2147811341, 2147844121,
                    2147876891, 2150105117, 2147975205, 2148007981, 2148433970,
                    2147909632, 2147581953, 2147614722, 2147647491, 2147680260,
                    2147713029, 2147745798, 2147778571, 2147811341, 2147844121,
                    2147876891, 2150105117, 2147975205, 2148007981, 2148433970,
                    2151120896, 2151284781, 2151153686, 2151186432, 2151219223,
                    2151317504, 2148040729, 2151448600, 6324258, 2147549184, 2147581953,
                    2147614722, 2147647491, 2147680260, 2147713029, 2147745798,
                    2147778571, 2147811341, 2147844121, 2147876891, 2147975205,
                    2148007981, 2148433970, 2147549184, 2147844121, 2150137887,
                    2150236192, 2150268967, 2150301736, 2150334508, 2150432813,
                    2150694958, 2150760495, 2151088177, 2151481396, 2151514168,
                    2147549184, 2147581953, 2147614722, 2147647491, 2147680260,
                    2147713029, 2147745798, 2147778571, 2147811341, 2147844121,
                    2147876891, 2147975205, 2148007981, 2148433970, 2151579691,
                    2148499457, 2148532249, 2147876891, 2151907357, 4620321, 4751395,
                    4259874, 2147549184, 2147581953, 2147614722, 2147647491, 2147680260,
                    2147713029, 2147745798, 2147778571, 2147811341, 2147844121,
                    2147876891, 2147975205, 2148007981, 2148433970, 2148630533,
                    2149089286, 2148696071, 2148892680, 2148958217, 2148761610,
                    2149154828, 2149416973, 2149482510, 2149220367, 2149351440,
                    2149023761, 2149548050, 2149613587, 2149679124, 2149744661,
                    2149810198, 2149875735, 2149285924, 2149974054, 2150039603,
                    2151841818, 2148630533, 2149089286, 2148696071, 2148892680,
                    2148958217, 2148761610, 2149154828, 2149416973, 2149482510,
                    2149220367, 2149351440, 2149023761, 2149548050, 2149613587,
                    2149679124, 2149744661, 2149810198, 2149875735, 2149285924,
                    2149974054, 2150039603, 2147549184, 2147581953, 2147614722,
                    2147647491, 2147680260, 2147713029, 2147745798, 2147778571,
                    2147811341, 2147844121, 2147876891, 2147975205, 2148007981,
                    2148433970, 2152005656, 4915234, 2147549184, 2147581953, 2147614722,
                    2147647491, 2147680260, 2147713029, 2147745798, 2147778571,
                    2147811341, 2147844121, 2147876891, 2147975205, 2148007981,
                    2148433970, 2148630533, 2149089286, 2148696071, 2148892680,
                    2148958217, 2148761610, 2149154828, 2149416973, 2149482510,
                    2149220367, 2149351440, 2149023761, 2149548050, 2149613587,
                    2149679124, 2149744661, 2149810198, 2149875735, 2152071198,
                    2149285924, 2149974054, 2150039603, 2152136704, 2148499457,
                    2148532249, 2147876891, 2152267776, 4259874, 2147549184, 2147844121,
                    2147549184, 2147844121, 2150137887, 2150236192, 2150268967,
                    2150301736, 2150334508, 2150432813, 2150694958, 2150760495,
                    2151088177, 2151481396, 2151514168, 2152562741, 2147549184,
                    2147581953, 2147614722, 2147647491, 2147680260, 2147713029,
                    2147745798, 2147778571, 2147811341, 2147844121, 2147876891,
                    2147975205, 2148007981, 2148433970, 2152792096, 2148630533,
                    2149089286, 2148696071, 2148892680, 2148958217, 2148761610,
                    2149154828, 2149416973, 2149482510, 2149220367, 2149351440,
                    2149023761, 2149548050, 2149613587, 2149679124, 2149744661,
                    2149810198, 2149875735, 2149285924, 2149974054, 2152955944,
                    2150039603, 2147549184, 2147844121, 2150137887, 2150236192,
                    2150268967, 2150301736, 2150334508, 2150432813, 2150694958,
                    2150760495, 2151088177, 2151481396, 2151514168, 2153021483,
                    2153087019, 2148630533, 2149089286, 2148696071, 2148892680,
                    2148958217, 2148761610, 2149154828, 2149416973, 2149482510,
                    2149220367, 2149351440, 2149023761, 2149548050, 2149613587,
                    2149679124, 2149744661, 2149810198, 2149875735, 5668898, 2149285924,
                    2149974054, 2150039603, 2147549184, 2147581953, 2147614722,
                    2147647491, 2147680260, 2147713029, 2147745798, 2147778571,
                    2147811341, 2147844121, 2147876891, 2147975205, 2148007981,
                    2148433970, 2148630533, 2149089286, 2148696071, 2148892680,
                    2148958217, 2148761610, 2149154828, 2149416973, 2149482510,
                    2149220367, 2149351440, 2149023761, 2149548050, 2149613587,
                    2149679124, 2149744661, 2149810198, 2149875735, 5734434, 2149285924,
                    2149974054, 2150039603, 2147549184, 2147581953, 2147614722,
                    2147647491, 2147680260, 2147713029, 2147745798, 2147778571,
                    2147811341, 2147844121, 2147876891, 2147975205, 2148007981,
                    2148433970, 2148630533, 2149089286, 2148696071, 2148892680,
                    2148958217, 2148761610, 2149154828, 2149416973, 2149482510,
                    2149220367, 2149351440, 2149023761, 2149548050, 2149613587,
                    2149679124, 2149744661, 2149810198, 2149875735, 2149285924,
                    2149974054, 2150039603, 2153349160, 2147549184, 2147844121,
                    2150137887, 2150236192, 2150268967, 2150301736, 2150334508,
                    2150432813, 2150694958, 2150760495, 2151088177, 2151481396,
                    2151514168, 2153414699, 5996578, 6029360, 2148204544, 2147549184,
                    2147581953, 2147614722, 2147647491, 2147680260, 2147713029,
                    2147745798, 2147778571, 2147811341, 2147844121, 2147876891,
                    2147975205, 2148007981, 2148433970, 4259874, 2153578536, 2147549184,
                    2147844121, 2150137887, 2150236192, 2150268967, 2150301736,
                    2150334508, 2150432813, 2150694958, 2150760495, 2151088177,
                    2151481396, 2151514168, 2153644075, 2148630533, 2149089286,
                    2148696071, 2148892680, 2148958217, 2148761610, 2149154828,
                    2149416973, 2149482510, 2149220367, 2149351440, 2149023761,
                    2149548050, 2149613587, 2149679124, 2149744661, 2149810198,
                    2149875735, 2149285924, 2149974054, 2150039603, 2153742390,
                    2147549184, 2147844121, 2150137887, 2150236192, 2150268967,
                    2150301736, 2150334508, 2150432813, 2150694958, 2150760495,
                    2151088177, 2151481396, 2151514168, 4259874, 2151120896, 6488119,
                    2147549184, 2147581953, 2147614722, 2147647491, 2147680260,
                    2147713029, 2147745798, 2147778571, 2147811341, 2147844121,
                    2147876891, 2147975205, 2148007981, 2148433970, 2148630533,
                    2149089286, 2148696071, 2148892680, 2148958217, 2148761610,
                    2149154828, 2149416973, 2149482510, 2149220367, 2149351440,
                    2149023761, 2149548050, 2149613587, 2149679124, 2149744661,
                    2149810198, 2149875735, 2149285924, 2149974054, 2150039603,
                    2154070058, 2147549184, 2147581953, 2147614722, 2147647491,
                    2147680260, 2147713029, 2147745798, 2147778571, 2147811341,
                    2147844121, 2147876891, 2147975205, 2148007981, 2148433970,
                    2148630533, 2149089286, 2148696071, 2148892680, 2148958217,
                    2148761610, 2149154828, 2149416973, 2149482510, 2149220367,
                    2149351440, 2149023761, 2149548050, 2149613587, 2149679124,
                    2149744661, 2149810198, 2149875735, 2149285924, 2149974054,
                    2150039603, 2154135606, 2147549184, 2147844121, 2150137887,
                    2150236192, 2150268967, 2150301736, 2150334508, 2150432813,
                    2150694958, 2150760495, 2151088177, 2151481396, 2151514168,
                    2154070058, 6848553, 2147549184, 2147844121, 2150137887, 2150236192,
                    2150268967, 2150301736, 2150334508, 2150432813, 2150694958,
                    2150760495, 2151088177, 2151481396, 2151514168, 2154463275,
                    2148630533, 2149089286, 2148696071, 2148892680, 2148958217,
                    2148761610, 2149154828, 2149416973, 2149482510, 2149220367,
                    2149351440, 2149023761, 2149548050, 2149613587, 2149679124,
                    2149744661, 2149810198, 2149875735, 2154528798, 2149285924,
                    2149974054, 2150039603, 2154561560, 2147549184, 2147581953,
                    2147614722, 2147647491, 2147680260, 2147713029, 2147745798,
                    2147778571, 2147811341, 2147844121, 2147876891, 2147975205,
                    2148007981, 2148433970, 2148630533, 2149089286, 2148696071,
                    2148892680, 2148958217, 2148761610, 2149154828, 2149416973,
                    2149482510, 2149220367, 2149351440, 2149023761, 2149548050,
                    2149613587, 2149679124, 2149744661, 2149810198, 2149875735,
                    2149285924, 2149974054, 2150039603, 2148630533, 2149089286,
                    2148696071, 2148892680, 2148958217, 2148761610, 2149154828,
                    2149416973, 2149482510, 2149220367, 2149351440, 2149023761,
                    2149548050, 2149613587, 2149679124, 2149744661, 2149810198,
                    2149875735, 2149285924, 2149974054, 2150039603, 2150465536,
                    2148040729, 2154725435, 4259874,
                ];
                static SHIFT_TERM_OFFSETS: &[u32] = &[
                    0, 1, 25, 25, 25, 25, 25, 25, 39, 53, 67, 81, 95, 110, 111, 125, 125,
                    126, 128, 128, 128, 129, 131, 131, 131, 131, 131, 131, 132, 145, 159,
                    165, 165, 179, 179, 201, 215, 220, 234, 235, 249, 250, 250, 250, 264,
                    265, 279, 280, 294, 295, 309, 314, 328, 338, 352, 360, 374, 382, 396,
                    404, 418, 429, 443, 455, 469, 482, 496, 509, 523, 536, 550, 563, 577,
                    590, 604, 617, 617, 631, 650, 664, 684, 698, 699, 700, 700, 700, 700,
                    713, 714, 715, 729, 730, 730, 732, 733, 733, 734, 734, 735, 736, 736,
                    750, 771, 772, 772, 774, 789, 789, 804, 804, 804, 806, 807, 808, 809,
                    809, 809, 810, 811, 811, 811, 813, 827, 840, 854, 855, 855, 855, 855,
                    861, 862, 876, 897, 898, 898, 919, 933, 933, 935, 949, 971, 971, 972,
                    975, 975, 975, 976, 976, 976, 976, 977, 979, 979, 992, 992, 993,
                    1007, 1007, 1007, 1007, 1007, 1007, 1008, 1008, 1008, 1008, 1008,
                    1030, 1043, 1044, 1044, 1045, 1045, 1067, 1081, 1103, 1117, 1138,
                    1138, 1139, 1152, 1153, 1153, 1155, 1156, 1170, 1172, 1185, 1186,
                    1186, 1186, 1208, 1221, 1222, 1223, 1223, 1223, 1223, 1224, 1238,
                    1259, 1260, 1274, 1296, 1309, 1309, 1309, 1310, 1310, 1311, 1324,
                    1324, 1324, 1325, 1325, 1347, 1348, 1362, 1383, 1404, 1406, 1407,
                    1407, 1407, 1408,
                ];
                static SHIFT_NONTERM_DATA: &[u32] = &[
                    2154692608, 2154758145, 2151612418, 2151645189, 2148466694,
                    2151940103, 2151972873, 2154790922, 2151874576, 2148827153,
                    2148859925, 2152464410, 2152529947, 2148466693, 2148466694,
                    2148564999, 2152726544, 2148827153, 2148859925, 2148466693,
                    2148466694, 2148564999, 2152693776, 2148827153, 2148859925,
                    2148466693, 2148466694, 2148564999, 2152661008, 2148827153,
                    2148859925, 2148466693, 2148466694, 2148564999, 2152628240,
                    2148827153, 2148859925, 2148466693, 2148466694, 2148564999,
                    2148597776, 2148827153, 2148859925, 2148466693, 2148466694,
                    2148564999, 2150793232, 2148827153, 2150826002, 2150891539,
                    2151055380, 2148859925, 2148466693, 2148466694, 2148564999,
                    2154627088, 2148827153, 2148859925, 2152595478, 2148139020,
                    2148335641, 2148368422, 2148270119, 2148302888, 2151546881,
                    2151612418, 2151645189, 2151677958, 2151940103, 2151972873,
                    2152464410, 2152529947, 2148466693, 2148466694, 2148564999,
                    2152333328, 2148827153, 2148859925, 2152300552, 2152202257,
                    2148466693, 2148466694, 2148564999, 2151710730, 2151809035,
                    2151874576, 2148827153, 2148859925, 2148466693, 2148466694,
                    2148564999, 2148663312, 2148827153, 2148859925, 2148466693,
                    2148466694, 2148564999, 2148728848, 2148827153, 2148859925,
                    2148466693, 2148466694, 2148564999, 2148794384, 2148827153,
                    2148859925, 2148466693, 2148466694, 2148564999, 2148925456,
                    2148827153, 2148859925, 2148466693, 2148466694, 2148564999,
                    2148990992, 2148827153, 2148859925, 2148466693, 2148466694,
                    2148564999, 2149056528, 2148827153, 2148859925, 2148466693,
                    2148466694, 2148564999, 2149122064, 2148827153, 2148859925,
                    2148466693, 2148466694, 2148564999, 2149187600, 2148827153,
                    2148859925, 2148466693, 2148466694, 2148564999, 2149253136,
                    2148827153, 2148859925, 2148466693, 2148466694, 2148564999,
                    2149318672, 2148827153, 2148859925, 2148466693, 2148466694,
                    2148564999, 2149384208, 2148827153, 2148859925, 2148466693,
                    2148466694, 2148564999, 2149449744, 2148827153, 2148859925,
                    2148466693, 2148466694, 2148564999, 2149515280, 2148827153,
                    2148859925, 2148466693, 2148466694, 2148564999, 2149580816,
                    2148827153, 2148859925, 2148466693, 2148466694, 2148564999,
                    2149646352, 2148827153, 2148859925, 2148466693, 2148466694,
                    2148564999, 2149711888, 2148827153, 2148859925, 2148466693,
                    2148466694, 2148564999, 2149777424, 2148827153, 2148859925,
                    2148466693, 2148466694, 2148564999, 2149842960, 2148827153,
                    2148859925, 2148466693, 2148466694, 2148564999, 2149908496,
                    2148827153, 2148859925, 2148466693, 2148466694, 2148564999,
                    2150006800, 2148827153, 2148859925, 2148466693, 2148466694,
                    2148564999, 2150072336, 2148827153, 2148859925, 2148466693,
                    2148466694, 2148564999, 2154496016, 2148827153, 2148859925,
                    2153054209, 2151612418, 2151645189, 2151677958, 2151940103,
                    2151972873, 2152464410, 2152529947, 2153447436, 2148466693,
                    2148466694, 2148564999, 2153119760, 2148827153, 2148859925,
                    2150498327, 2150662168, 2153676822, 2148466693, 2148466694,
                    2148564999, 2153709584, 2148827153, 2148859925, 2148466693,
                    2148466694, 2148564999, 2150793232, 2148827153, 2150957076,
                    2148859925, 2148466693, 2148466694, 2148564999, 2150793232,
                    2148827153, 2151022612, 2148859925, 2151383053, 2151415822,
                    2151251983, 2151350294, 2153873443, 2153906212, 2148466693,
                    2148466694, 2148564999, 2153775114, 2151874576, 2148827153,
                    2148859925, 2153938945, 2151612418, 2151645189, 2151677958,
                    2151940103, 2151972873, 2152464410, 2152529947, 2148466693,
                    2148466694, 2148564999, 2152923152, 2148827153, 2148859925,
                    2152300552, 2152202257, 2148466693, 2148466694, 2148564999,
                    2151776272, 2148827153, 2148859925, 2148466693, 2148466694,
                    2148564999, 2152038416, 2148827153, 2148859925, 2148466693,
                    2148466694, 2148564999, 2152366090, 2151874576, 2148827153,
                    2148859925, 2152169480, 2152202257, 2152431621, 2151677958,
                    2148564999, 2152497154, 2151645189, 2151677958, 2151940103,
                    2151972873, 2152857604, 2152890396, 2148466693, 2148466694,
                    2148564999, 2151710730, 2152759307, 2151874576, 2148827153,
                    2148859925, 2152824869, 2152988673, 2151612418, 2151645189,
                    2151677958, 2151940103, 2151972873, 2152464410, 2152529947,
                    2148466693, 2148466694, 2148564999, 2153185296, 2148827153,
                    2148859925, 2153283617, 2153316386, 2148466693, 2148466694,
                    2148564999, 2153250832, 2148827153, 2148859925, 2153381889,
                    2151612418, 2151645189, 2151677958, 2151940103, 2151972873,
                    2152464410, 2152529947, 2148466693, 2148466694, 2148564999,
                    2153545738, 2151874576, 2148827153, 2148859925, 2153611265,
                    2151612418, 2151645189, 2151677958, 2151940103, 2151972873,
                    2152464410, 2152529947, 2154037249, 2151612418, 2151645189,
                    2151677958, 2151940103, 2151972873, 2152464410, 2152529947,
                    2153840653, 2148466693, 2148466694, 2148564999, 2154004496,
                    2148827153, 2148859925, 2154201091, 2154233885, 2154299422,
                    2148466693, 2148466694, 2148564999, 2154102800, 2148827153,
                    2148859925, 2154168321, 2151612418, 2151645189, 2151677958,
                    2151940103, 2151972873, 2152464410, 2152529947, 2154266627,
                    2154397727, 2154430496, 2154364929, 2151612418, 2151645189,
                    2151677958, 2151940103, 2151972873, 2152464410, 2152529947,
                    2148466693, 2148466694, 2148564999, 2154594320, 2148827153,
                    2148859925, 2152595478, 2150498327, 2150662168,
                ];
                static SHIFT_NONTERM_OFFSETS: &[u32] = &[
                    0, 0, 13, 13, 13, 13, 13, 13, 19, 25, 31, 37, 43, 52, 52, 58, 58, 59,
                    62, 62, 62, 64, 64, 64, 64, 64, 64, 64, 64, 72, 78, 80, 80, 88, 88,
                    88, 94, 94, 100, 100, 106, 106, 106, 106, 112, 112, 118, 118, 124,
                    124, 130, 130, 136, 136, 142, 142, 148, 148, 154, 154, 160, 160, 166,
                    166, 172, 172, 178, 178, 184, 184, 190, 190, 196, 196, 202, 202, 202,
                    208, 208, 214, 214, 220, 220, 220, 220, 220, 220, 228, 229, 229, 235,
                    237, 237, 237, 237, 237, 237, 237, 238, 238, 238, 244, 244, 244, 244,
                    244, 251, 251, 258, 258, 258, 260, 261, 261, 261, 261, 261, 261, 262,
                    262, 262, 264, 271, 279, 285, 285, 285, 285, 285, 287, 287, 293, 293,
                    293, 293, 293, 299, 299, 299, 306, 306, 306, 306, 308, 308, 308, 308,
                    308, 308, 308, 308, 311, 311, 316, 316, 318, 326, 326, 326, 326, 326,
                    326, 327, 327, 327, 327, 327, 327, 335, 335, 335, 335, 335, 335, 341,
                    343, 349, 349, 349, 349, 357, 357, 357, 357, 357, 364, 364, 372, 372,
                    372, 372, 372, 380, 380, 381, 381, 381, 381, 381, 387, 387, 390, 396,
                    396, 404, 404, 404, 405, 405, 407, 415, 415, 415, 415, 415, 415, 415,
                    421, 421, 421, 424, 424, 424, 424, 424,
                ];
                static REDUCE_DATA: &[u32] = &[
                    53, 1, 100, 59, 1, 100, 0, 1, 20, 1, 1, 20, 5, 1, 20, 6, 1, 20, 7, 1,
                    20, 8, 1, 20, 9, 1, 20, 10, 1, 20, 12, 1, 20, 13, 1, 20, 14, 1, 20,
                    15, 1, 20, 16, 1, 20, 17, 1, 20, 18, 1, 20, 19, 1, 20, 20, 1, 20, 21,
                    1, 20, 22, 1, 20, 23, 1, 20, 24, 1, 20, 25, 1, 20, 26, 1, 20, 27, 1,
                    20, 28, 1, 20, 29, 1, 20, 30, 1, 20, 31, 1, 20, 32, 1, 20, 33, 1, 20,
                    34, 1, 20, 35, 1, 20, 36, 1, 20, 38, 1, 20, 39, 1, 20, 40, 1, 20, 41,
                    1, 20, 42, 1, 20, 43, 1, 20, 44, 1, 20, 45, 1, 20, 46, 1, 20, 47, 1,
                    20, 49, 1, 20, 51, 1, 20, 52, 1, 20, 53, 1, 20, 54, 1, 20, 55, 1, 20,
                    56, 1, 20, 59, 1, 20, 0, 1, 46, 5, 1, 46, 6, 1, 46, 7, 1, 46, 8, 1,
                    46, 9, 1, 46, 10, 1, 46, 12, 1, 46, 13, 1, 46, 14, 1, 46, 15, 1, 46,
                    16, 1, 46, 17, 1, 46, 18, 1, 46, 19, 1, 46, 20, 1, 46, 21, 1, 46, 22,
                    1, 46, 23, 1, 46, 25, 1, 46, 26, 1, 46, 28, 1, 46, 30, 1, 46, 31, 1,
                    46, 32, 1, 46, 34, 1, 46, 36, 1, 46, 38, 1, 46, 39, 1, 46, 40, 1, 46,
                    41, 1, 46, 42, 1, 46, 43, 1, 46, 44, 1, 46, 45, 1, 46, 46, 1, 46, 47,
                    1, 46, 49, 1, 46, 51, 1, 46, 52, 1, 46, 53, 1, 46, 54, 1, 46, 55, 1,
                    46, 56, 1, 46, 59, 1, 46, 0, 1, 44, 5, 1, 44, 6, 1, 44, 7, 1, 44, 8,
                    1, 44, 9, 1, 44, 10, 1, 44, 12, 1, 44, 13, 1, 44, 14, 1, 44, 15, 1,
                    44, 16, 1, 44, 17, 1, 44, 18, 1, 44, 19, 1, 44, 20, 1, 44, 21, 1, 44,
                    22, 1, 44, 23, 1, 44, 25, 1, 44, 26, 1, 44, 28, 1, 44, 30, 1, 44, 31,
                    1, 44, 32, 1, 44, 34, 1, 44, 36, 1, 44, 38, 1, 44, 39, 1, 44, 40, 1,
                    44, 41, 1, 44, 42, 1, 44, 43, 1, 44, 44, 1, 44, 45, 1, 44, 46, 1, 44,
                    47, 1, 44, 49, 1, 44, 51, 1, 44, 52, 1, 44, 53, 1, 44, 54, 1, 44, 55,
                    1, 44, 56, 1, 44, 59, 1, 44, 0, 1, 45, 5, 1, 45, 6, 1, 45, 7, 1, 45,
                    8, 1, 45, 9, 1, 45, 10, 1, 45, 12, 1, 45, 13, 1, 45, 14, 1, 45, 15,
                    1, 45, 16, 1, 45, 17, 1, 45, 18, 1, 45, 19, 1, 45, 20, 1, 45, 21, 1,
                    45, 22, 1, 45, 23, 1, 45, 25, 1, 45, 26, 1, 45, 28, 1, 45, 30, 1, 45,
                    31, 1, 45, 32, 1, 45, 34, 1, 45, 36, 1, 45, 38, 1, 45, 39, 1, 45, 40,
                    1, 45, 41, 1, 45, 42, 1, 45, 43, 1, 45, 44, 1, 45, 45, 1, 45, 46, 1,
                    45, 47, 1, 45, 49, 1, 45, 51, 1, 45, 52, 1, 45, 53, 1, 45, 54, 1, 45,
                    55, 1, 45, 56, 1, 45, 59, 1, 45, 0, 1, 47, 5, 1, 47, 6, 1, 47, 7, 1,
                    47, 8, 1, 47, 9, 1, 47, 10, 1, 47, 12, 1, 47, 13, 1, 47, 14, 1, 47,
                    15, 1, 47, 16, 1, 47, 17, 1, 47, 18, 1, 47, 19, 1, 47, 20, 1, 47, 21,
                    1, 47, 22, 1, 47, 23, 1, 47, 25, 1, 47, 26, 1, 47, 28, 1, 47, 30, 1,
                    47, 31, 1, 47, 32, 1, 47, 34, 1, 47, 36, 1, 47, 38, 1, 47, 39, 1, 47,
                    40, 1, 47, 41, 1, 47, 42, 1, 47, 43, 1, 47, 44, 1, 47, 45, 1, 47, 46,
                    1, 47, 47, 1, 47, 49, 1, 47, 51, 1, 47, 52, 1, 47, 53, 1, 47, 54, 1,
                    47, 55, 1, 47, 56, 1, 47, 59, 1, 47, 28, 1, 82, 1, 1, 20, 5, 1, 20,
                    6, 1, 20, 7, 1, 20, 8, 1, 20, 9, 1, 20, 10, 1, 20, 12, 1, 20, 13, 1,
                    20, 14, 1, 20, 15, 1, 20, 16, 1, 20, 17, 1, 20, 18, 1, 20, 19, 1, 20,
                    20, 1, 20, 21, 1, 20, 22, 1, 20, 23, 1, 20, 25, 1, 20, 27, 1, 20, 28,
                    1, 20, 29, 1, 20, 32, 1, 20, 33, 1, 20, 34, 1, 20, 35, 1, 20, 36, 1,
                    20, 38, 1, 20, 51, 1, 20, 0, 1, 48, 5, 1, 48, 6, 1, 48, 7, 1, 48, 8,
                    1, 48, 9, 1, 48, 10, 1, 48, 12, 1, 48, 13, 1, 48, 14, 1, 48, 15, 1,
                    48, 16, 1, 48, 17, 1, 48, 18, 1, 48, 19, 1, 48, 20, 1, 48, 21, 1, 48,
                    22, 1, 48, 23, 1, 48, 25, 1, 48, 26, 1, 48, 28, 1, 48, 30, 1, 48, 31,
                    1, 48, 32, 1, 48, 34, 1, 48, 36, 1, 48, 38, 1, 48, 39, 1, 48, 40, 1,
                    48, 41, 1, 48, 42, 1, 48, 43, 1, 48, 44, 1, 48, 45, 1, 48, 46, 1, 48,
                    47, 1, 48, 49, 1, 48, 51, 1, 48, 52, 1, 48, 53, 1, 48, 54, 1, 48, 55,
                    1, 48, 56, 1, 48, 59, 1, 48, 26, 1, 119, 26, 1, 38, 34, 1, 38, 26, 1,
                    96, 26, 1, 122, 26, 1, 37, 34, 1, 37, 48, 1, 37, 26, 1, 120, 26, 1,
                    121, 26, 1, 95, 26, 1, 118, 43, 1, 100, 53, 1, 100, 0, 1, 50, 5, 1,
                    50, 6, 1, 50, 7, 1, 50, 8, 1, 50, 9, 1, 50, 10, 1, 50, 12, 1, 50, 13,
                    1, 50, 14, 1, 50, 15, 1, 50, 16, 1, 50, 17, 1, 50, 18, 1, 50, 19, 1,
                    50, 20, 1, 50, 21, 1, 50, 22, 1, 50, 23, 1, 50, 25, 1, 50, 26, 1, 50,
                    28, 1, 50, 30, 1, 50, 31, 1, 50, 32, 1, 50, 34, 1, 50, 36, 1, 50, 38,
                    1, 50, 39, 1, 50, 40, 1, 50, 41, 1, 50, 42, 1, 50, 43, 1, 50, 44, 1,
                    50, 45, 1, 50, 46, 1, 50, 47, 1, 50, 49, 1, 50, 51, 1, 50, 52, 1, 50,
                    53, 1, 50, 54, 1, 50, 55, 1, 50, 56, 1, 50, 59, 1, 50, 0, 1, 30, 1,
                    1, 30, 5, 1, 30, 6, 1, 30, 7, 1, 30, 8, 1, 30, 9, 1, 30, 10, 1, 30,
                    12, 1, 30, 13, 1, 30, 14, 1, 30, 15, 1, 30, 16, 1, 30, 17, 1, 30, 18,
                    1, 30, 19, 1, 30, 20, 1, 30, 21, 1, 30, 22, 1, 30, 23, 1, 30, 25, 1,
                    30, 26, 1, 30, 27, 1, 30, 28, 1, 30, 29, 1, 30, 30, 1, 30, 31, 1, 30,
                    32, 1, 30, 33, 1, 30, 34, 1, 30, 35, 1, 30, 36, 1, 30, 38, 1, 30, 39,
                    1, 30, 40, 1, 30, 41, 1, 30, 42, 1, 30, 43, 1, 30, 44, 1, 30, 45, 1,
                    30, 46, 1, 30, 47, 1, 30, 49, 1, 30, 51, 1, 30, 52, 1, 30, 53, 1, 30,
                    54, 1, 30, 55, 1, 30, 56, 1, 30, 59, 1, 30, 26, 1, 36, 0, 1, 24, 1,
                    1, 24, 5, 1, 24, 6, 1, 24, 7, 1, 24, 8, 1, 24, 9, 1, 24, 10, 1, 24,
                    12, 1, 24, 13, 1, 24, 14, 1, 24, 15, 1, 24, 16, 1, 24, 17, 1, 24, 18,
                    1, 24, 19, 1, 24, 20, 1, 24, 21, 1, 24, 22, 1, 24, 23, 1, 24, 25, 1,
                    24, 26, 1, 24, 27, 1, 24, 28, 1, 24, 29, 1, 24, 30, 1, 24, 31, 1, 24,
                    32, 1, 24, 33, 1, 24, 34, 1, 24, 35, 1, 24, 36, 1, 24, 38, 1, 24, 39,
                    1, 24, 40, 1, 24, 41, 1, 24, 42, 1, 24, 43, 1, 24, 44, 1, 24, 45, 1,
                    24, 46, 1, 24, 47, 1, 24, 49, 1, 24, 51, 1, 24, 52, 1, 24, 53, 1, 24,
                    54, 1, 24, 55, 1, 24, 56, 1, 24, 59, 1, 24, 0, 1, 61, 5, 1, 61, 6, 1,
                    61, 12, 1, 61, 13, 1, 61, 14, 1, 61, 15, 1, 61, 16, 1, 61, 18, 1, 61,
                    19, 1, 61, 20, 1, 61, 21, 1, 61, 22, 1, 61, 23, 1, 61, 25, 1, 61, 26,
                    1, 61, 28, 1, 61, 30, 1, 61, 31, 1, 61, 32, 1, 61, 34, 1, 61, 36, 1,
                    61, 38, 1, 61, 39, 1, 61, 40, 1, 61, 41, 1, 61, 42, 1, 61, 43, 1, 61,
                    44, 1, 61, 45, 1, 61, 46, 1, 61, 47, 1, 61, 49, 1, 61, 51, 1, 61, 52,
                    1, 61, 53, 1, 61, 54, 1, 61, 55, 1, 61, 56, 1, 61, 59, 1, 61, 0, 1,
                    57, 5, 1, 57, 6, 1, 57, 7, 1, 57, 8, 1, 57, 9, 1, 57, 12, 1, 57, 13,
                    1, 57, 14, 1, 57, 15, 1, 57, 16, 1, 57, 17, 1, 57, 18, 1, 57, 19, 1,
                    57, 20, 1, 57, 21, 1, 57, 22, 1, 57, 23, 1, 57, 25, 1, 57, 26, 1, 57,
                    28, 1, 57, 30, 1, 57, 31, 1, 57, 32, 1, 57, 34, 1, 57, 36, 1, 57, 38,
                    1, 57, 39, 1, 57, 40, 1, 57, 41, 1, 57, 42, 1, 57, 43, 1, 57, 44, 1,
                    57, 45, 1, 57, 46, 1, 57, 47, 1, 57, 49, 1, 57, 51, 1, 57, 52, 1, 57,
                    53, 1, 57, 54, 1, 57, 55, 1, 57, 56, 1, 57, 59, 1, 57, 0, 1, 77, 5,
                    1, 77, 6, 1, 77, 7, 1, 77, 8, 1, 77, 9, 1, 77, 12, 1, 77, 13, 1, 77,
                    14, 1, 77, 15, 1, 77, 16, 1, 77, 17, 1, 77, 18, 1, 77, 19, 1, 77, 20,
                    1, 77, 21, 1, 77, 22, 1, 77, 23, 1, 77, 25, 1, 77, 26, 1, 77, 28, 1,
                    77, 30, 1, 77, 31, 1, 77, 32, 1, 77, 34, 1, 77, 36, 1, 77, 38, 1, 77,
                    39, 1, 77, 40, 1, 77, 41, 1, 77, 42, 1, 77, 43, 1, 77, 44, 1, 77, 45,
                    1, 77, 46, 1, 77, 47, 1, 77, 49, 1, 77, 51, 1, 77, 52, 1, 77, 53, 1,
                    77, 54, 1, 77, 55, 1, 77, 56, 1, 77, 59, 1, 77, 0, 1, 51, 5, 1, 51,
                    6, 1, 51, 7, 1, 51, 8, 1, 51, 9, 1, 51, 10, 1, 51, 12, 1, 51, 13, 1,
                    51, 14, 1, 51, 15, 1, 51, 16, 1, 51, 17, 1, 51, 18, 1, 51, 19, 1, 51,
                    20, 1, 51, 21, 1, 51, 22, 1, 51, 23, 1, 51, 25, 1, 51, 26, 1, 51, 28,
                    1, 51, 30, 1, 51, 31, 1, 51, 32, 1, 51, 34, 1, 51, 36, 1, 51, 38, 1,
                    51, 39, 1, 51, 40, 1, 51, 41, 1, 51, 42, 1, 51, 43, 1, 51, 44, 1, 51,
                    45, 1, 51, 46, 1, 51, 47, 1, 51, 49, 1, 51, 51, 1, 51, 52, 1, 51, 53,
                    1, 51, 54, 1, 51, 55, 1, 51, 56, 1, 51, 59, 1, 51, 0, 1, 49, 5, 1,
                    49, 6, 1, 49, 7, 1, 49, 8, 1, 49, 9, 1, 49, 10, 1, 49, 12, 1, 49, 13,
                    1, 49, 14, 1, 49, 15, 1, 49, 16, 1, 49, 17, 1, 49, 18, 1, 49, 19, 1,
                    49, 20, 1, 49, 21, 1, 49, 22, 1, 49, 23, 1, 49, 25, 1, 49, 26, 1, 49,
                    28, 1, 49, 30, 1, 49, 31, 1, 49, 32, 1, 49, 34, 1, 49, 36, 1, 49, 38,
                    1, 49, 39, 1, 49, 40, 1, 49, 41, 1, 49, 42, 1, 49, 43, 1, 49, 44, 1,
                    49, 45, 1, 49, 46, 1, 49, 47, 1, 49, 49, 1, 49, 51, 1, 49, 52, 1, 49,
                    53, 1, 49, 54, 1, 49, 55, 1, 49, 56, 1, 49, 59, 1, 49, 0, 1, 58, 5,
                    1, 58, 6, 1, 58, 7, 1, 58, 8, 1, 58, 9, 1, 58, 12, 1, 58, 13, 1, 58,
                    14, 1, 58, 15, 1, 58, 16, 1, 58, 17, 1, 58, 18, 1, 58, 19, 1, 58, 20,
                    1, 58, 21, 1, 58, 22, 1, 58, 23, 1, 58, 25, 1, 58, 26, 1, 58, 28, 1,
                    58, 30, 1, 58, 31, 1, 58, 32, 1, 58, 34, 1, 58, 36, 1, 58, 38, 1, 58,
                    39, 1, 58, 40, 1, 58, 41, 1, 58, 42, 1, 58, 43, 1, 58, 44, 1, 58, 45,
                    1, 58, 46, 1, 58, 47, 1, 58, 49, 1, 58, 51, 1, 58, 52, 1, 58, 53, 1,
                    58, 54, 1, 58, 55, 1, 58, 56, 1, 58, 59, 1, 58, 0, 1, 60, 5, 1, 60,
                    6, 1, 60, 7, 1, 60, 8, 1, 60, 9, 1, 60, 12, 1, 60, 13, 1, 60, 14, 1,
                    60, 15, 1, 60, 16, 1, 60, 17, 1, 60, 18, 1, 60, 19, 1, 60, 20, 1, 60,
                    21, 1, 60, 22, 1, 60, 23, 1, 60, 25, 1, 60, 26, 1, 60, 28, 1, 60, 30,
                    1, 60, 31, 1, 60, 32, 1, 60, 34, 1, 60, 36, 1, 60, 38, 1, 60, 39, 1,
                    60, 40, 1, 60, 41, 1, 60, 42, 1, 60, 43, 1, 60, 44, 1, 60, 45, 1, 60,
                    46, 1, 60, 47, 1, 60, 49, 1, 60, 51, 1, 60, 52, 1, 60, 53, 1, 60, 54,
                    1, 60, 55, 1, 60, 56, 1, 60, 59, 1, 60, 0, 1, 59, 5, 1, 59, 6, 1, 59,
                    7, 1, 59, 8, 1, 59, 9, 1, 59, 12, 1, 59, 13, 1, 59, 14, 1, 59, 15, 1,
                    59, 16, 1, 59, 17, 1, 59, 18, 1, 59, 19, 1, 59, 20, 1, 59, 21, 1, 59,
                    22, 1, 59, 23, 1, 59, 25, 1, 59, 26, 1, 59, 28, 1, 59, 30, 1, 59, 31,
                    1, 59, 32, 1, 59, 34, 1, 59, 36, 1, 59, 38, 1, 59, 39, 1, 59, 40, 1,
                    59, 41, 1, 59, 42, 1, 59, 43, 1, 59, 44, 1, 59, 45, 1, 59, 46, 1, 59,
                    47, 1, 59, 49, 1, 59, 51, 1, 59, 52, 1, 59, 53, 1, 59, 54, 1, 59, 55,
                    1, 59, 56, 1, 59, 59, 1, 59, 0, 1, 62, 5, 1, 62, 6, 1, 62, 12, 1, 62,
                    13, 1, 62, 14, 1, 62, 15, 1, 62, 16, 1, 62, 18, 1, 62, 19, 1, 62, 20,
                    1, 62, 21, 1, 62, 22, 1, 62, 23, 1, 62, 25, 1, 62, 26, 1, 62, 28, 1,
                    62, 30, 1, 62, 31, 1, 62, 32, 1, 62, 34, 1, 62, 36, 1, 62, 38, 1, 62,
                    39, 1, 62, 40, 1, 62, 41, 1, 62, 42, 1, 62, 43, 1, 62, 44, 1, 62, 45,
                    1, 62, 46, 1, 62, 47, 1, 62, 49, 1, 62, 51, 1, 62, 52, 1, 62, 53, 1,
                    62, 54, 1, 62, 55, 1, 62, 56, 1, 62, 59, 1, 62, 0, 1, 66, 12, 1, 66,
                    13, 1, 66, 14, 1, 66, 18, 1, 66, 19, 1, 66, 20, 1, 66, 21, 1, 66, 22,
                    1, 66, 23, 1, 66, 25, 1, 66, 26, 1, 66, 28, 1, 66, 30, 1, 66, 31, 1,
                    66, 32, 1, 66, 34, 1, 66, 38, 1, 66, 39, 1, 66, 40, 1, 66, 41, 1, 66,
                    42, 1, 66, 43, 1, 66, 44, 1, 66, 45, 1, 66, 46, 1, 66, 47, 1, 66, 49,
                    1, 66, 51, 1, 66, 52, 1, 66, 53, 1, 66, 54, 1, 66, 55, 1, 66, 56, 1,
                    66, 59, 1, 66, 0, 1, 64, 12, 1, 64, 13, 1, 64, 14, 1, 64, 15, 1, 64,
                    16, 1, 64, 18, 1, 64, 19, 1, 64, 20, 1, 64, 21, 1, 64, 22, 1, 64, 23,
                    1, 64, 25, 1, 64, 26, 1, 64, 28, 1, 64, 30, 1, 64, 31, 1, 64, 32, 1,
                    64, 34, 1, 64, 38, 1, 64, 39, 1, 64, 40, 1, 64, 41, 1, 64, 42, 1, 64,
                    43, 1, 64, 44, 1, 64, 45, 1, 64, 46, 1, 64, 47, 1, 64, 49, 1, 64, 51,
                    1, 64, 52, 1, 64, 53, 1, 64, 54, 1, 64, 55, 1, 64, 56, 1, 64, 59, 1,
                    64, 0, 1, 63, 12, 1, 63, 13, 1, 63, 14, 1, 63, 15, 1, 63, 16, 1, 63,
                    18, 1, 63, 19, 1, 63, 20, 1, 63, 21, 1, 63, 22, 1, 63, 23, 1, 63, 25,
                    1, 63, 26, 1, 63, 28, 1, 63, 30, 1, 63, 31, 1, 63, 32, 1, 63, 34, 1,
                    63, 38, 1, 63, 39, 1, 63, 40, 1, 63, 41, 1, 63, 42, 1, 63, 43, 1, 63,
                    44, 1, 63, 45, 1, 63, 46, 1, 63, 47, 1, 63, 49, 1, 63, 51, 1, 63, 52,
                    1, 63, 53, 1, 63, 54, 1, 63, 55, 1, 63, 56, 1, 63, 59, 1, 63, 0, 1,
                    65, 12, 1, 65, 13, 1, 65, 14, 1, 65, 15, 1, 65, 16, 1, 65, 18, 1, 65,
                    19, 1, 65, 20, 1, 65, 21, 1, 65, 22, 1, 65, 23, 1, 65, 25, 1, 65, 26,
                    1, 65, 28, 1, 65, 30, 1, 65, 31, 1, 65, 32, 1, 65, 34, 1, 65, 38, 1,
                    65, 39, 1, 65, 40, 1, 65, 41, 1, 65, 42, 1, 65, 43, 1, 65, 44, 1, 65,
                    45, 1, 65, 46, 1, 65, 47, 1, 65, 49, 1, 65, 51, 1, 65, 52, 1, 65, 53,
                    1, 65, 54, 1, 65, 55, 1, 65, 56, 1, 65, 59, 1, 65, 0, 1, 67, 13, 1,
                    67, 14, 1, 67, 18, 1, 67, 19, 1, 67, 20, 1, 67, 21, 1, 67, 22, 1, 67,
                    23, 1, 67, 25, 1, 67, 26, 1, 67, 28, 1, 67, 30, 1, 67, 31, 1, 67, 32,
                    1, 67, 34, 1, 67, 38, 1, 67, 39, 1, 67, 40, 1, 67, 41, 1, 67, 42, 1,
                    67, 43, 1, 67, 44, 1, 67, 45, 1, 67, 46, 1, 67, 47, 1, 67, 49, 1, 67,
                    51, 1, 67, 52, 1, 67, 53, 1, 67, 54, 1, 67, 55, 1, 67, 56, 1, 67, 59,
                    1, 67, 0, 1, 68, 14, 1, 68, 18, 1, 68, 19, 1, 68, 20, 1, 68, 21, 1,
                    68, 22, 1, 68, 23, 1, 68, 25, 1, 68, 26, 1, 68, 28, 1, 68, 30, 1, 68,
                    31, 1, 68, 32, 1, 68, 34, 1, 68, 38, 1, 68, 39, 1, 68, 40, 1, 68, 41,
                    1, 68, 42, 1, 68, 43, 1, 68, 44, 1, 68, 45, 1, 68, 46, 1, 68, 47, 1,
                    68, 49, 1, 68, 51, 1, 68, 52, 1, 68, 53, 1, 68, 54, 1, 68, 55, 1, 68,
                    56, 1, 68, 59, 1, 68, 0, 1, 74, 18, 1, 74, 19, 1, 74, 20, 1, 74, 21,
                    1, 74, 22, 1, 74, 23, 1, 74, 25, 1, 74, 26, 1, 74, 28, 1, 74, 30, 1,
                    74, 31, 1, 74, 32, 1, 74, 34, 1, 74, 38, 1, 74, 39, 1, 74, 40, 1, 74,
                    41, 1, 74, 42, 1, 74, 43, 1, 74, 44, 1, 74, 45, 1, 74, 46, 1, 74, 47,
                    1, 74, 49, 1, 74, 51, 1, 74, 52, 1, 74, 53, 1, 74, 54, 1, 74, 55, 1,
                    74, 56, 1, 74, 59, 1, 74, 0, 1, 73, 18, 1, 73, 19, 1, 73, 20, 1, 73,
                    21, 1, 73, 22, 1, 73, 23, 1, 73, 25, 1, 73, 26, 1, 73, 28, 1, 73, 30,
                    1, 73, 31, 1, 73, 32, 1, 73, 34, 1, 73, 38, 1, 73, 39, 1, 73, 40, 1,
                    73, 41, 1, 73, 42, 1, 73, 43, 1, 73, 44, 1, 73, 45, 1, 73, 46, 1, 73,
                    47, 1, 73, 49, 1, 73, 51, 1, 73, 52, 1, 73, 53, 1, 73, 54, 1, 73, 55,
                    1, 73, 56, 1, 73, 59, 1, 73, 0, 1, 70, 18, 1, 70, 19, 1, 70, 20, 1,
                    70, 21, 1, 70, 22, 1, 70, 23, 1, 70, 25, 1, 70, 26, 1, 70, 28, 1, 70,
                    30, 1, 70, 31, 1, 70, 32, 1, 70, 34, 1, 70, 38, 1, 70, 39, 1, 70, 40,
                    1, 70, 41, 1, 70, 42, 1, 70, 43, 1, 70, 44, 1, 70, 45, 1, 70, 46, 1,
                    70, 47, 1, 70, 49, 1, 70, 51, 1, 70, 52, 1, 70, 53, 1, 70, 54, 1, 70,
                    55, 1, 70, 56, 1, 70, 59, 1, 70, 0, 1, 72, 18, 1, 72, 19, 1, 72, 20,
                    1, 72, 21, 1, 72, 22, 1, 72, 23, 1, 72, 25, 1, 72, 26, 1, 72, 28, 1,
                    72, 30, 1, 72, 31, 1, 72, 32, 1, 72, 34, 1, 72, 38, 1, 72, 39, 1, 72,
                    40, 1, 72, 41, 1, 72, 42, 1, 72, 43, 1, 72, 44, 1, 72, 45, 1, 72, 46,
                    1, 72, 47, 1, 72, 49, 1, 72, 51, 1, 72, 52, 1, 72, 53, 1, 72, 54, 1,
                    72, 55, 1, 72, 56, 1, 72, 59, 1, 72, 0, 1, 69, 18, 1, 69, 19, 1, 69,
                    20, 1, 69, 21, 1, 69, 22, 1, 69, 23, 1, 69, 25, 1, 69, 26, 1, 69, 28,
                    1, 69, 30, 1, 69, 31, 1, 69, 32, 1, 69, 34, 1, 69, 38, 1, 69, 39, 1,
                    69, 40, 1, 69, 41, 1, 69, 42, 1, 69, 43, 1, 69, 44, 1, 69, 45, 1, 69,
                    46, 1, 69, 47, 1, 69, 49, 1, 69, 51, 1, 69, 52, 1, 69, 53, 1, 69, 54,
                    1, 69, 55, 1, 69, 56, 1, 69, 59, 1, 69, 0, 1, 71, 18, 1, 71, 19, 1,
                    71, 20, 1, 71, 21, 1, 71, 22, 1, 71, 23, 1, 71, 25, 1, 71, 26, 1, 71,
                    28, 1, 71, 30, 1, 71, 31, 1, 71, 32, 1, 71, 34, 1, 71, 38, 1, 71, 39,
                    1, 71, 40, 1, 71, 41, 1, 71, 42, 1, 71, 43, 1, 71, 44, 1, 71, 45, 1,
                    71, 46, 1, 71, 47, 1, 71, 49, 1, 71, 51, 1, 71, 52, 1, 71, 53, 1, 71,
                    54, 1, 71, 55, 1, 71, 56, 1, 71, 59, 1, 71, 0, 1, 25, 1, 1, 25, 5, 1,
                    25, 6, 1, 25, 7, 1, 25, 8, 1, 25, 9, 1, 25, 10, 1, 25, 12, 1, 25, 13,
                    1, 25, 14, 1, 25, 15, 1, 25, 16, 1, 25, 17, 1, 25, 18, 1, 25, 19, 1,
                    25, 20, 1, 25, 21, 1, 25, 22, 1, 25, 23, 1, 25, 25, 1, 25, 26, 1, 25,
                    27, 1, 25, 28, 1, 25, 29, 1, 25, 30, 1, 25, 31, 1, 25, 32, 1, 25, 33,
                    1, 25, 34, 1, 25, 35, 1, 25, 36, 1, 25, 38, 1, 25, 39, 1, 25, 40, 1,
                    25, 41, 1, 25, 42, 1, 25, 43, 1, 25, 44, 1, 25, 45, 1, 25, 46, 1, 25,
                    47, 1, 25, 49, 1, 25, 51, 1, 25, 52, 1, 25, 53, 1, 25, 54, 1, 25, 55,
                    1, 25, 56, 1, 25, 59, 1, 25, 0, 1, 75, 25, 1, 75, 26, 1, 75, 28, 1,
                    75, 30, 1, 75, 31, 1, 75, 32, 1, 75, 34, 1, 75, 38, 1, 75, 39, 1, 75,
                    40, 1, 75, 41, 1, 75, 42, 1, 75, 43, 1, 75, 44, 1, 75, 45, 1, 75, 46,
                    1, 75, 47, 1, 75, 49, 1, 75, 51, 1, 75, 52, 1, 75, 53, 1, 75, 54, 1,
                    75, 55, 1, 75, 56, 1, 75, 59, 1, 75, 0, 1, 76, 25, 1, 76, 26, 1, 76,
                    28, 1, 76, 30, 1, 76, 31, 1, 76, 32, 1, 76, 34, 1, 76, 39, 1, 76, 40,
                    1, 76, 41, 1, 76, 42, 1, 76, 43, 1, 76, 44, 1, 76, 45, 1, 76, 46, 1,
                    76, 47, 1, 76, 49, 1, 76, 51, 1, 76, 52, 1, 76, 53, 1, 76, 54, 1, 76,
                    55, 1, 76, 56, 1, 76, 59, 1, 76, 0, 1, 6, 25, 1, 6, 31, 1, 6, 32, 1,
                    6, 39, 1, 6, 40, 1, 6, 41, 1, 6, 42, 1, 6, 43, 1, 6, 44, 1, 6, 45, 1,
                    6, 46, 1, 6, 47, 1, 6, 49, 1, 6, 52, 1, 6, 53, 1, 6, 55, 1, 6, 56, 1,
                    6, 59, 1, 6, 0, 1, 3, 25, 1, 3, 31, 1, 3, 32, 1, 3, 39, 1, 3, 40, 1,
                    3, 41, 1, 3, 42, 1, 3, 43, 1, 3, 44, 1, 3, 45, 1, 3, 46, 1, 3, 47, 1,
                    3, 49, 1, 3, 52, 1, 3, 53, 1, 3, 55, 1, 3, 56, 1, 3, 59, 1, 3, 0, 1,
                    7, 25, 1, 7, 31, 1, 7, 32, 1, 7, 39, 1, 7, 40, 1, 7, 41, 1, 7, 42, 1,
                    7, 43, 1, 7, 44, 1, 7, 45, 1, 7, 46, 1, 7, 47, 1, 7, 49, 1, 7, 52, 1,
                    7, 53, 1, 7, 55, 1, 7, 56, 1, 7, 59, 1, 7, 43, 1, 100, 53, 1, 100,
                    34, 1, 38, 48, 1, 38, 25, 1, 92, 33, 1, 92, 35, 1, 92, 25, 1, 94, 25,
                    1, 93, 25, 1, 91, 33, 1, 91, 35, 1, 91, 0, 1, 8, 25, 1, 8, 31, 1, 8,
                    32, 1, 8, 39, 1, 8, 40, 1, 8, 41, 1, 8, 42, 1, 8, 43, 1, 8, 44, 1, 8,
                    45, 1, 8, 46, 1, 8, 47, 1, 8, 49, 1, 8, 52, 1, 8, 53, 1, 8, 55, 1, 8,
                    56, 1, 8, 59, 1, 8, 28, 1, 88, 32, 1, 88, 34, 1, 88, 0, 1, 78, 1, 1,
                    78, 5, 1, 78, 6, 1, 78, 7, 1, 78, 8, 1, 78, 9, 1, 78, 10, 1, 78, 12,
                    1, 78, 13, 1, 78, 14, 1, 78, 15, 1, 78, 16, 1, 78, 17, 1, 78, 18, 1,
                    78, 19, 1, 78, 20, 1, 78, 21, 1, 78, 22, 1, 78, 23, 1, 78, 25, 1, 78,
                    26, 1, 78, 27, 1, 78, 28, 1, 78, 29, 1, 78, 30, 1, 78, 31, 1, 78, 32,
                    1, 78, 33, 1, 78, 34, 1, 78, 35, 1, 78, 36, 1, 78, 38, 1, 78, 39, 1,
                    78, 40, 1, 78, 41, 1, 78, 42, 1, 78, 43, 1, 78, 44, 1, 78, 45, 1, 78,
                    46, 1, 78, 47, 1, 78, 49, 1, 78, 51, 1, 78, 52, 1, 78, 53, 1, 78, 54,
                    1, 78, 55, 1, 78, 56, 1, 78, 59, 1, 78, 28, 1, 79, 28, 1, 81, 28, 1,
                    84, 32, 1, 84, 34, 1, 84, 28, 1, 80, 28, 1, 83, 32, 1, 83, 34, 1, 83,
                    28, 1, 85, 32, 1, 85, 34, 1, 85, 0, 1, 43, 24, 1, 43, 25, 1, 43, 31,
                    1, 43, 32, 1, 43, 34, 1, 43, 39, 1, 43, 40, 1, 43, 41, 1, 43, 42, 1,
                    43, 43, 1, 43, 44, 1, 43, 45, 1, 43, 46, 1, 43, 47, 1, 43, 49, 1, 43,
                    52, 1, 43, 53, 1, 43, 55, 1, 43, 56, 1, 43, 59, 1, 43, 0, 1, 42, 24,
                    1, 42, 25, 1, 42, 31, 1, 42, 32, 1, 42, 34, 1, 42, 39, 1, 42, 40, 1,
                    42, 41, 1, 42, 42, 1, 42, 43, 1, 42, 44, 1, 42, 45, 1, 42, 46, 1, 42,
                    47, 1, 42, 49, 1, 42, 52, 1, 42, 53, 1, 42, 55, 1, 42, 56, 1, 42, 59,
                    1, 42, 0, 1, 39, 24, 1, 39, 25, 1, 39, 31, 1, 39, 32, 1, 39, 34, 1,
                    39, 39, 1, 39, 40, 1, 39, 41, 1, 39, 42, 1, 39, 43, 1, 39, 44, 1, 39,
                    45, 1, 39, 46, 1, 39, 47, 1, 39, 49, 1, 39, 52, 1, 39, 53, 1, 39, 55,
                    1, 39, 56, 1, 39, 59, 1, 39, 0, 1, 16, 25, 1, 16, 31, 1, 16, 32, 1,
                    16, 39, 1, 16, 40, 1, 16, 41, 1, 16, 42, 1, 16, 43, 1, 16, 44, 1, 16,
                    45, 1, 16, 46, 1, 16, 47, 1, 16, 49, 1, 16, 52, 1, 16, 53, 1, 16, 55,
                    1, 16, 56, 1, 16, 59, 1, 16, 0, 1, 41, 24, 1, 41, 25, 1, 41, 31, 1,
                    41, 32, 1, 41, 34, 1, 41, 39, 1, 41, 40, 1, 41, 41, 1, 41, 42, 1, 41,
                    43, 1, 41, 44, 1, 41, 45, 1, 41, 46, 1, 41, 47, 1, 41, 49, 1, 41, 52,
                    1, 41, 53, 1, 41, 55, 1, 41, 56, 1, 41, 59, 1, 41, 0, 1, 115, 25, 1,
                    115, 31, 1, 115, 32, 1, 115, 39, 1, 115, 40, 1, 115, 41, 1, 115, 42,
                    1, 115, 43, 1, 115, 44, 1, 115, 45, 1, 115, 46, 1, 115, 47, 1, 115,
                    49, 1, 115, 52, 1, 115, 53, 1, 115, 55, 1, 115, 56, 1, 115, 59, 1,
                    115, 53, 1, 100, 55, 1, 100, 0, 1, 90, 5, 1, 90, 6, 1, 90, 7, 1, 90,
                    8, 1, 90, 9, 1, 90, 10, 1, 90, 12, 1, 90, 13, 1, 90, 14, 1, 90, 15,
                    1, 90, 16, 1, 90, 17, 1, 90, 18, 1, 90, 19, 1, 90, 20, 1, 90, 21, 1,
                    90, 22, 1, 90, 23, 1, 90, 25, 1, 90, 26, 1, 90, 28, 1, 90, 30, 1, 90,
                    31, 1, 90, 32, 1, 90, 34, 1, 90, 36, 1, 90, 38, 1, 90, 39, 1, 90, 40,
                    1, 90, 41, 1, 90, 42, 1, 90, 43, 1, 90, 44, 1, 90, 45, 1, 90, 46, 1,
                    90, 47, 1, 90, 49, 1, 90, 51, 1, 90, 52, 1, 90, 53, 1, 90, 54, 1, 90,
                    55, 1, 90, 56, 1, 90, 59, 1, 90, 0, 1, 97, 25, 1, 97, 31, 1, 97, 32,
                    1, 97, 39, 1, 97, 40, 1, 97, 41, 1, 97, 42, 1, 97, 43, 1, 97, 44, 1,
                    97, 45, 1, 97, 46, 1, 97, 47, 1, 97, 49, 1, 97, 52, 1, 97, 53, 1, 97,
                    55, 1, 97, 56, 1, 97, 59, 1, 97, 1, 1, 23, 5, 1, 23, 6, 1, 23, 7, 1,
                    23, 8, 1, 23, 9, 1, 23, 10, 1, 23, 12, 1, 23, 13, 1, 23, 14, 1, 23,
                    15, 1, 23, 16, 1, 23, 17, 1, 23, 18, 1, 23, 19, 1, 23, 20, 1, 23, 21,
                    1, 23, 22, 1, 23, 23, 1, 23, 24, 1, 32, 25, 1, 23, 27, 1, 23, 29, 1,
                    23, 33, 1, 23, 34, 2, 23, 32, 35, 1, 23, 36, 1, 23, 38, 1, 23, 51, 1,
                    23, 59, 1, 23, 26, 1, 35, 32, 1, 35, 41, 1, 35, 42, 1, 35, 43, 1, 35,
                    55, 1, 35, 59, 1, 35, 0, 1, 33, 25, 1, 33, 26, 1, 33, 31, 1, 33, 32,
                    1, 33, 34, 1, 33, 39, 1, 33, 40, 1, 33, 41, 1, 33, 42, 1, 33, 43, 1,
                    33, 44, 1, 33, 45, 1, 33, 46, 1, 33, 47, 1, 33, 49, 1, 33, 52, 1, 33,
                    53, 1, 33, 55, 1, 33, 56, 1, 33, 59, 1, 33, 0, 1, 28, 1, 1, 28, 5, 1,
                    28, 6, 1, 28, 7, 1, 28, 8, 1, 28, 9, 1, 28, 10, 1, 28, 12, 1, 28, 13,
                    1, 28, 14, 1, 28, 15, 1, 28, 16, 1, 28, 17, 1, 28, 18, 1, 28, 19, 1,
                    28, 20, 1, 28, 21, 1, 28, 22, 1, 28, 23, 1, 28, 25, 1, 28, 26, 1, 28,
                    27, 1, 28, 28, 1, 28, 29, 1, 28, 30, 1, 28, 31, 1, 28, 32, 1, 28, 33,
                    1, 28, 34, 1, 28, 35, 1, 28, 36, 1, 28, 38, 1, 28, 39, 1, 28, 40, 1,
                    28, 41, 1, 28, 42, 1, 28, 43, 1, 28, 44, 1, 28, 45, 1, 28, 46, 1, 28,
                    47, 1, 28, 49, 1, 28, 51, 1, 28, 52, 1, 28, 53, 1, 28, 54, 1, 28, 55,
                    1, 28, 56, 1, 28, 59, 1, 28, 0, 1, 34, 25, 1, 34, 26, 1, 34, 31, 1,
                    34, 32, 1, 34, 34, 1, 34, 39, 1, 34, 40, 1, 34, 41, 1, 34, 42, 1, 34,
                    43, 1, 34, 44, 1, 34, 45, 1, 34, 46, 1, 34, 47, 1, 34, 49, 1, 34, 52,
                    1, 34, 53, 1, 34, 55, 1, 34, 56, 1, 34, 59, 1, 34, 0, 1, 5, 1, 1, 24,
                    5, 1, 24, 6, 1, 24, 7, 1, 24, 8, 1, 24, 9, 1, 24, 10, 1, 24, 12, 1,
                    24, 13, 1, 24, 14, 1, 24, 15, 1, 24, 16, 1, 24, 17, 1, 24, 18, 1, 24,
                    19, 1, 24, 20, 1, 24, 21, 1, 24, 22, 1, 24, 23, 1, 24, 25, 2, 5, 24,
                    27, 1, 24, 29, 1, 24, 31, 1, 5, 32, 1, 5, 33, 1, 24, 34, 1, 24, 35,
                    1, 24, 36, 1, 24, 38, 1, 24, 39, 1, 5, 40, 1, 5, 41, 1, 5, 42, 1, 5,
                    43, 1, 5, 44, 1, 5, 45, 1, 5, 46, 1, 5, 47, 1, 5, 49, 1, 5, 51, 1,
                    24, 52, 1, 5, 53, 1, 5, 55, 1, 5, 56, 1, 5, 59, 2, 5, 24, 0, 1, 21,
                    1, 1, 21, 5, 1, 21, 6, 1, 21, 7, 1, 21, 8, 1, 21, 9, 1, 21, 10, 1,
                    21, 12, 1, 21, 13, 1, 21, 14, 1, 21, 15, 1, 21, 16, 1, 21, 17, 1, 21,
                    18, 1, 21, 19, 1, 21, 20, 1, 21, 21, 1, 21, 22, 1, 21, 23, 1, 21, 24,
                    1, 21, 25, 1, 21, 26, 1, 21, 27, 1, 21, 28, 1, 21, 29, 1, 21, 30, 1,
                    21, 31, 1, 21, 32, 1, 21, 33, 1, 21, 34, 1, 21, 35, 1, 21, 36, 1, 21,
                    38, 1, 21, 39, 1, 21, 40, 1, 21, 41, 1, 21, 42, 1, 21, 43, 1, 21, 44,
                    1, 21, 45, 1, 21, 46, 1, 21, 47, 1, 21, 49, 1, 21, 51, 1, 21, 52, 1,
                    21, 53, 1, 21, 54, 1, 21, 55, 1, 21, 56, 1, 21, 59, 1, 21, 0, 1, 27,
                    1, 1, 27, 5, 1, 27, 6, 1, 27, 7, 1, 27, 8, 1, 27, 9, 1, 27, 10, 1,
                    27, 12, 1, 27, 13, 1, 27, 14, 1, 27, 15, 1, 27, 16, 1, 27, 17, 1, 27,
                    18, 1, 27, 19, 1, 27, 20, 1, 27, 21, 1, 27, 22, 1, 27, 23, 1, 27, 25,
                    1, 27, 26, 1, 27, 27, 1, 27, 28, 1, 27, 29, 1, 27, 30, 1, 27, 31, 1,
                    27, 32, 1, 27, 33, 1, 27, 34, 1, 27, 35, 1, 27, 36, 1, 27, 38, 1, 27,
                    39, 1, 27, 40, 1, 27, 41, 1, 27, 42, 1, 27, 43, 1, 27, 44, 1, 27, 45,
                    1, 27, 46, 1, 27, 47, 1, 27, 49, 1, 27, 51, 1, 27, 52, 1, 27, 53, 1,
                    27, 54, 1, 27, 55, 1, 27, 56, 1, 27, 59, 1, 27, 0, 1, 29, 1, 1, 29,
                    5, 1, 29, 6, 1, 29, 7, 1, 29, 8, 1, 29, 9, 1, 29, 10, 1, 29, 12, 1,
                    29, 13, 1, 29, 14, 1, 29, 15, 1, 29, 16, 1, 29, 17, 1, 29, 18, 1, 29,
                    19, 1, 29, 20, 1, 29, 21, 1, 29, 22, 1, 29, 23, 1, 29, 25, 1, 29, 26,
                    1, 29, 27, 1, 29, 28, 1, 29, 29, 1, 29, 30, 1, 29, 31, 1, 29, 32, 1,
                    29, 33, 1, 29, 34, 1, 29, 35, 1, 29, 36, 1, 29, 38, 1, 29, 39, 1, 29,
                    40, 1, 29, 41, 1, 29, 42, 1, 29, 43, 1, 29, 44, 1, 29, 45, 1, 29, 46,
                    1, 29, 47, 1, 29, 49, 1, 29, 51, 1, 29, 52, 1, 29, 53, 1, 29, 54, 1,
                    29, 55, 1, 29, 56, 1, 29, 59, 1, 29, 0, 1, 22, 1, 1, 22, 5, 1, 22, 6,
                    1, 22, 7, 1, 22, 8, 1, 22, 9, 1, 22, 10, 1, 22, 12, 1, 22, 13, 1, 22,
                    14, 1, 22, 15, 1, 22, 16, 1, 22, 17, 1, 22, 18, 1, 22, 19, 1, 22, 20,
                    1, 22, 21, 1, 22, 22, 1, 22, 23, 1, 22, 24, 1, 22, 25, 1, 22, 26, 1,
                    22, 27, 1, 22, 28, 1, 22, 29, 1, 22, 30, 1, 22, 31, 1, 22, 32, 1, 22,
                    33, 1, 22, 34, 1, 22, 35, 1, 22, 36, 1, 22, 38, 1, 22, 39, 1, 22, 40,
                    1, 22, 41, 1, 22, 42, 1, 22, 43, 1, 22, 44, 1, 22, 45, 1, 22, 46, 1,
                    22, 47, 1, 22, 49, 1, 22, 51, 1, 22, 52, 1, 22, 53, 1, 22, 54, 1, 22,
                    55, 1, 22, 56, 1, 22, 59, 1, 22, 0, 1, 26, 1, 1, 26, 5, 1, 26, 6, 1,
                    26, 7, 1, 26, 8, 1, 26, 9, 1, 26, 10, 1, 26, 12, 1, 26, 13, 1, 26,
                    14, 1, 26, 15, 1, 26, 16, 1, 26, 17, 1, 26, 18, 1, 26, 19, 1, 26, 20,
                    1, 26, 21, 1, 26, 22, 1, 26, 23, 1, 26, 25, 1, 26, 26, 1, 26, 27, 1,
                    26, 28, 1, 26, 29, 1, 26, 30, 1, 26, 31, 1, 26, 32, 1, 26, 33, 1, 26,
                    34, 1, 26, 35, 1, 26, 36, 1, 26, 38, 1, 26, 39, 1, 26, 40, 1, 26, 41,
                    1, 26, 42, 1, 26, 43, 1, 26, 44, 1, 26, 45, 1, 26, 46, 1, 26, 47, 1,
                    26, 49, 1, 26, 51, 1, 26, 52, 1, 26, 53, 1, 26, 54, 1, 26, 55, 1, 26,
                    56, 1, 26, 59, 1, 26, 0, 1, 52, 5, 1, 52, 6, 1, 52, 7, 1, 52, 8, 1,
                    52, 9, 1, 52, 10, 1, 52, 12, 1, 52, 13, 1, 52, 14, 1, 52, 15, 1, 52,
                    16, 1, 52, 17, 1, 52, 18, 1, 52, 19, 1, 52, 20, 1, 52, 21, 1, 52, 22,
                    1, 52, 23, 1, 52, 25, 1, 52, 26, 1, 52, 28, 1, 52, 30, 1, 52, 31, 1,
                    52, 32, 1, 52, 34, 1, 52, 36, 1, 52, 38, 1, 52, 39, 1, 52, 40, 1, 52,
                    41, 1, 52, 42, 1, 52, 43, 1, 52, 44, 1, 52, 45, 1, 52, 46, 1, 52, 47,
                    1, 52, 49, 1, 52, 51, 1, 52, 52, 1, 52, 53, 1, 52, 54, 1, 52, 55, 1,
                    52, 56, 1, 52, 59, 1, 52, 0, 1, 4, 25, 1, 4, 31, 1, 4, 32, 1, 4, 39,
                    1, 4, 40, 1, 4, 41, 1, 4, 42, 1, 4, 43, 1, 4, 44, 1, 4, 45, 1, 4, 46,
                    1, 4, 47, 1, 4, 49, 1, 4, 52, 1, 4, 53, 1, 4, 55, 1, 4, 56, 1, 4, 59,
                    1, 4, 1, 1, 23, 24, 1, 31, 25, 1, 23, 27, 1, 23, 29, 1, 23, 33, 1,
                    23, 34, 1, 31, 35, 1, 23, 41, 1, 99, 42, 1, 99, 43, 1, 99, 53, 1, 99,
                    55, 1, 99, 59, 1, 99, 0, 1, 98, 25, 1, 98, 31, 1, 98, 32, 1, 98, 39,
                    1, 98, 40, 1, 98, 41, 1, 98, 42, 1, 98, 43, 1, 98, 44, 1, 98, 45, 1,
                    98, 46, 1, 98, 47, 1, 98, 49, 1, 98, 52, 1, 98, 53, 1, 98, 55, 1, 98,
                    56, 1, 98, 59, 1, 98, 41, 1, 102, 42, 1, 102, 43, 1, 102, 55, 1, 102,
                    59, 1, 102, 32, 1, 36, 41, 1, 36, 42, 1, 36, 43, 1, 36, 55, 1, 36,
                    59, 1, 36, 0, 1, 89, 5, 1, 89, 6, 1, 89, 7, 1, 89, 8, 1, 89, 9, 1,
                    89, 10, 1, 89, 12, 1, 89, 13, 1, 89, 14, 1, 89, 15, 1, 89, 16, 1, 89,
                    17, 1, 89, 18, 1, 89, 19, 1, 89, 20, 1, 89, 21, 1, 89, 22, 1, 89, 23,
                    1, 89, 25, 1, 89, 26, 1, 89, 28, 1, 89, 30, 1, 89, 31, 1, 89, 32, 1,
                    89, 34, 1, 89, 36, 1, 89, 38, 1, 89, 39, 1, 89, 40, 1, 89, 41, 1, 89,
                    42, 1, 89, 43, 1, 89, 44, 1, 89, 45, 1, 89, 46, 1, 89, 47, 1, 89, 49,
                    1, 89, 51, 1, 89, 52, 1, 89, 53, 1, 89, 54, 1, 89, 55, 1, 89, 56, 1,
                    89, 59, 1, 89, 0, 1, 56, 5, 1, 56, 6, 1, 56, 7, 1, 56, 8, 1, 56, 9,
                    1, 56, 10, 1, 56, 12, 1, 56, 13, 1, 56, 14, 1, 56, 15, 1, 56, 16, 1,
                    56, 17, 1, 56, 18, 1, 56, 19, 1, 56, 20, 1, 56, 21, 1, 56, 22, 1, 56,
                    23, 1, 56, 25, 1, 56, 26, 1, 56, 28, 1, 56, 30, 1, 56, 31, 1, 56, 32,
                    1, 56, 34, 1, 56, 36, 1, 56, 38, 1, 56, 39, 1, 56, 40, 1, 56, 41, 1,
                    56, 42, 1, 56, 43, 1, 56, 44, 1, 56, 45, 1, 56, 46, 1, 56, 47, 1, 56,
                    49, 1, 56, 51, 1, 56, 52, 1, 56, 53, 1, 56, 54, 1, 56, 55, 1, 56, 56,
                    1, 56, 59, 1, 56, 0, 1, 53, 5, 1, 53, 6, 1, 53, 7, 1, 53, 8, 1, 53,
                    9, 1, 53, 10, 1, 53, 12, 1, 53, 13, 1, 53, 14, 1, 53, 15, 1, 53, 16,
                    1, 53, 17, 1, 53, 18, 1, 53, 19, 1, 53, 20, 1, 53, 21, 1, 53, 22, 1,
                    53, 23, 1, 53, 25, 1, 53, 26, 1, 53, 28, 1, 53, 30, 1, 53, 31, 1, 53,
                    32, 1, 53, 34, 1, 53, 36, 1, 53, 38, 1, 53, 39, 1, 53, 40, 1, 53, 41,
                    1, 53, 42, 1, 53, 43, 1, 53, 44, 1, 53, 45, 1, 53, 46, 1, 53, 47, 1,
                    53, 49, 1, 53, 51, 1, 53, 52, 1, 53, 53, 1, 53, 54, 1, 53, 55, 1, 53,
                    56, 1, 53, 59, 1, 53, 0, 1, 54, 5, 1, 54, 6, 1, 54, 7, 1, 54, 8, 1,
                    54, 9, 1, 54, 10, 1, 54, 12, 1, 54, 13, 1, 54, 14, 1, 54, 15, 1, 54,
                    16, 1, 54, 17, 1, 54, 18, 1, 54, 19, 1, 54, 20, 1, 54, 21, 1, 54, 22,
                    1, 54, 23, 1, 54, 25, 1, 54, 26, 1, 54, 28, 1, 54, 30, 1, 54, 31, 1,
                    54, 32, 1, 54, 34, 1, 54, 36, 1, 54, 38, 1, 54, 39, 1, 54, 40, 1, 54,
                    41, 1, 54, 42, 1, 54, 43, 1, 54, 44, 1, 54, 45, 1, 54, 46, 1, 54, 47,
                    1, 54, 49, 1, 54, 51, 1, 54, 52, 1, 54, 53, 1, 54, 54, 1, 54, 55, 1,
                    54, 56, 1, 54, 59, 1, 54, 0, 1, 55, 5, 1, 55, 6, 1, 55, 7, 1, 55, 8,
                    1, 55, 9, 1, 55, 10, 1, 55, 12, 1, 55, 13, 1, 55, 14, 1, 55, 15, 1,
                    55, 16, 1, 55, 17, 1, 55, 18, 1, 55, 19, 1, 55, 20, 1, 55, 21, 1, 55,
                    22, 1, 55, 23, 1, 55, 25, 1, 55, 26, 1, 55, 28, 1, 55, 30, 1, 55, 31,
                    1, 55, 32, 1, 55, 34, 1, 55, 36, 1, 55, 38, 1, 55, 39, 1, 55, 40, 1,
                    55, 41, 1, 55, 42, 1, 55, 43, 1, 55, 44, 1, 55, 45, 1, 55, 46, 1, 55,
                    47, 1, 55, 49, 1, 55, 51, 1, 55, 52, 1, 55, 53, 1, 55, 54, 1, 55, 55,
                    1, 55, 56, 1, 55, 59, 1, 55, 41, 1, 117, 42, 1, 117, 43, 1, 117, 55,
                    1, 117, 59, 1, 117, 41, 1, 116, 42, 1, 116, 43, 1, 116, 55, 1, 116,
                    59, 1, 116, 41, 1, 19, 42, 1, 19, 43, 1, 19, 55, 1, 19, 59, 1, 19,
                    41, 1, 101, 42, 1, 101, 43, 1, 101, 55, 1, 101, 59, 1, 101, 41, 1, 2,
                    42, 1, 2, 43, 1, 2, 55, 1, 2, 59, 1, 2, 43, 1, 100, 53, 1, 100, 0, 1,
                    10, 25, 1, 10, 31, 1, 10, 32, 1, 10, 39, 1, 10, 40, 1, 10, 41, 1, 10,
                    42, 1, 10, 43, 1, 10, 44, 1, 10, 45, 1, 10, 46, 1, 10, 47, 1, 10, 49,
                    1, 10, 52, 1, 10, 53, 1, 10, 55, 1, 10, 56, 1, 10, 59, 1, 10, 0, 1,
                    9, 25, 1, 9, 31, 1, 9, 32, 1, 9, 39, 1, 9, 40, 1, 9, 41, 1, 9, 42, 1,
                    9, 43, 1, 9, 44, 1, 9, 45, 1, 9, 46, 1, 9, 47, 1, 9, 49, 1, 9, 52, 1,
                    9, 53, 1, 9, 55, 1, 9, 56, 1, 9, 59, 1, 9, 40, 1, 112, 40, 1, 110,
                    40, 1, 111, 43, 1, 100, 53, 1, 100, 0, 1, 13, 25, 1, 13, 31, 1, 13,
                    32, 1, 13, 39, 1, 13, 40, 1, 13, 41, 1, 13, 42, 1, 13, 43, 1, 13, 44,
                    1, 13, 45, 1, 13, 46, 1, 13, 47, 1, 13, 49, 1, 13, 52, 1, 13, 53, 1,
                    13, 55, 1, 13, 56, 1, 13, 59, 1, 13, 43, 1, 100, 53, 1, 100, 0, 1,
                    14, 25, 1, 14, 31, 1, 14, 32, 1, 14, 39, 1, 14, 40, 1, 14, 41, 1, 14,
                    42, 1, 14, 43, 1, 14, 44, 1, 14, 45, 1, 14, 46, 1, 14, 47, 1, 14, 49,
                    1, 14, 52, 1, 14, 53, 1, 14, 55, 1, 14, 56, 1, 14, 59, 1, 14, 0, 1,
                    15, 25, 1, 15, 31, 1, 15, 32, 1, 15, 39, 1, 15, 40, 1, 15, 41, 1, 15,
                    42, 1, 15, 43, 1, 15, 44, 1, 15, 45, 1, 15, 46, 1, 15, 47, 1, 15, 49,
                    1, 15, 52, 1, 15, 53, 1, 15, 55, 1, 15, 56, 1, 15, 59, 1, 15, 41, 1,
                    100, 42, 1, 100, 43, 1, 100, 53, 1, 100, 0, 1, 113, 25, 1, 113, 31,
                    1, 113, 32, 1, 113, 39, 1, 113, 40, 1, 113, 41, 1, 113, 42, 1, 113,
                    43, 1, 113, 44, 1, 113, 45, 1, 113, 46, 1, 113, 47, 1, 113, 49, 1,
                    113, 52, 1, 113, 53, 1, 113, 55, 1, 113, 56, 1, 113, 59, 1, 113, 0,
                    1, 40, 24, 1, 40, 25, 1, 40, 31, 1, 40, 32, 1, 40, 34, 1, 40, 39, 1,
                    40, 40, 1, 40, 41, 1, 40, 42, 1, 40, 43, 1, 40, 44, 1, 40, 45, 1, 40,
                    46, 1, 40, 47, 1, 40, 49, 1, 40, 52, 1, 40, 53, 1, 40, 55, 1, 40, 56,
                    1, 40, 59, 1, 40, 0, 1, 114, 25, 1, 114, 31, 1, 114, 32, 1, 114, 39,
                    1, 114, 40, 1, 114, 41, 1, 114, 42, 1, 114, 43, 1, 114, 44, 1, 114,
                    45, 1, 114, 46, 1, 114, 47, 1, 114, 49, 1, 114, 52, 1, 114, 53, 1,
                    114, 55, 1, 114, 56, 1, 114, 59, 1, 114, 0, 1, 17, 25, 1, 17, 31, 1,
                    17, 32, 1, 17, 39, 1, 17, 40, 1, 17, 41, 1, 17, 42, 1, 17, 43, 1, 17,
                    44, 1, 17, 45, 1, 17, 46, 1, 17, 47, 1, 17, 49, 1, 17, 52, 1, 17, 53,
                    1, 17, 55, 1, 17, 56, 1, 17, 59, 1, 17, 0, 1, 11, 25, 1, 11, 31, 1,
                    11, 32, 1, 11, 39, 1, 11, 40, 1, 11, 41, 1, 11, 42, 1, 11, 43, 1, 11,
                    44, 1, 11, 45, 1, 11, 46, 1, 11, 47, 1, 11, 49, 1, 11, 52, 1, 11, 53,
                    1, 11, 55, 1, 11, 56, 1, 11, 59, 1, 11, 41, 1, 106, 43, 1, 106, 41,
                    1, 100, 42, 1, 100, 43, 1, 100, 53, 1, 100, 41, 1, 18, 42, 1, 18, 43,
                    1, 18, 41, 1, 103, 42, 1, 103, 43, 1, 103, 41, 1, 105, 43, 1, 105,
                    41, 1, 104, 42, 1, 104, 43, 1, 104, 43, 1, 109, 43, 1, 100, 53, 1,
                    100, 43, 1, 107, 43, 1, 108, 0, 1, 12, 25, 1, 12, 31, 1, 12, 32, 1,
                    12, 39, 1, 12, 40, 1, 12, 41, 1, 12, 42, 1, 12, 43, 1, 12, 44, 1, 12,
                    45, 1, 12, 46, 1, 12, 47, 1, 12, 49, 1, 12, 52, 1, 12, 53, 1, 12, 55,
                    1, 12, 56, 1, 12, 59, 1, 12, 28, 1, 86, 32, 1, 86, 34, 1, 86, 28, 1,
                    87, 32, 1, 87, 34, 1, 87, 59, 1, 0, 59, 1, 1,
                ];
                static REDUCE_OFFSETS: &[u32] = &[
                    0, 0, 6, 159, 294, 429, 564, 699, 699, 699, 699, 699, 699, 702, 792,
                    792, 927, 927, 930, 936, 939, 942, 942, 951, 954, 957, 960, 963, 963,
                    969, 969, 1104, 1254, 1257, 1407, 1407, 1407, 1527, 1527, 1659, 1659,
                    1791, 1926, 2061, 2061, 2193, 2193, 2325, 2325, 2457, 2457, 2577,
                    2577, 2682, 2682, 2793, 2793, 2904, 2904, 3015, 3015, 3117, 3117,
                    3216, 3216, 3312, 3312, 3408, 3408, 3504, 3504, 3600, 3600, 3696,
                    3696, 3792, 3942, 3942, 4020, 4020, 4095, 4095, 4095, 4095, 4152,
                    4209, 4266, 4272, 4272, 4278, 4278, 4278, 4287, 4290, 4290, 4293,
                    4293, 4302, 4302, 4302, 4359, 4359, 4368, 4368, 4518, 4521, 4524,
                    4533, 4536, 4545, 4554, 4554, 4617, 4617, 4617, 4680, 4743, 4743,
                    4743, 4800, 4863, 4920, 4920, 4926, 4926, 4926, 5061, 5118, 5209,
                    5209, 5230, 5230, 5293, 5293, 5443, 5506, 5506, 5646, 5646, 5646,
                    5646, 5799, 5799, 5799, 5949, 6099, 6099, 6252, 6402, 6537, 6594,
                    6594, 6618, 6636, 6693, 6708, 6726, 6861, 6996, 7131, 7266, 7401,
                    7416, 7431, 7446, 7461, 7476, 7476, 7482, 7482, 7539, 7539, 7596,
                    7596, 7596, 7599, 7599, 7602, 7605, 7605, 7611, 7611, 7668, 7668,
                    7668, 7668, 7668, 7674, 7674, 7731, 7788, 7788, 7800, 7857, 7857,
                    7920, 7977, 8034, 8034, 8034, 8091, 8097, 8097, 8097, 8109, 8118,
                    8127, 8133, 8142, 8145, 8151, 8154, 8157, 8157, 8214, 8214, 8214,
                    8214, 8223, 8232, 8232, 8232, 8232, 8235, 8238,
                ];
                let num_rules = 124usize;
                let mut rules = Vec::with_capacity(num_rules);
                for i in 0..num_rules {
                    let lhs = NonTerminals::from_usize(RULE_NAMES[i] as usize);
                    rules
                        .push(::rusty_lr::parser::table::RuleInfo {
                            lhs,
                            len: RULE_LENGTHS[i] as usize,
                        });
                }
                let num_states = 224usize;
                let mut state_rows = Vec::with_capacity(num_states);
                for i in 0..num_states {
                    let term_start = SHIFT_TERM_OFFSETS[i] as usize;
                    let term_end = SHIFT_TERM_OFFSETS[i + 1] as usize;
                    let mut shift_goto_map_term = Vec::with_capacity(
                        term_end - term_start,
                    );
                    for idx in term_start..term_end {
                        let val = SHIFT_TERM_DATA[idx];
                        let term_class = TerminalClasses::from_usize(
                            (val & 0x7fff) as usize,
                        );
                        let state = ((val >> 15) & 0xffff) as usize;
                        let push = (val >> 31) != 0;
                        shift_goto_map_term
                            .push((
                                term_class,
                                ::rusty_lr::parser::table::ShiftTarget::new(state, push),
                            ));
                    }
                    let nonterm_start = SHIFT_NONTERM_OFFSETS[i] as usize;
                    let nonterm_end = SHIFT_NONTERM_OFFSETS[i + 1] as usize;
                    let mut shift_goto_map_nonterm = Vec::with_capacity(
                        nonterm_end - nonterm_start,
                    );
                    for idx in nonterm_start..nonterm_end {
                        let val = SHIFT_NONTERM_DATA[idx];
                        let nonterm = NonTerminals::from_usize((val & 0x7fff) as usize);
                        let state = ((val >> 15) & 0xffff) as usize;
                        let push = (val >> 31) != 0;
                        shift_goto_map_nonterm
                            .push((
                                nonterm,
                                ::rusty_lr::parser::table::ShiftTarget::new(state, push),
                            ));
                    }
                    let reduce_start = REDUCE_OFFSETS[i] as usize;
                    let reduce_end = REDUCE_OFFSETS[i + 1] as usize;
                    let mut reduce_map = Vec::new();
                    let mut idx = reduce_start;
                    while idx < reduce_end {
                        let term_val = REDUCE_DATA[idx];
                        let term_class = TerminalClasses::from_usize(term_val as usize);
                        let len = REDUCE_DATA[idx + 1] as usize;
                        let mut rules = Vec::with_capacity(len);
                        for r_idx in 0..len {
                            rules.push(REDUCE_DATA[idx + 2 + r_idx] as usize);
                        }
                        reduce_map.push((term_class, rules));
                        idx += 2 + len;
                    }
                    let intermediate = ::rusty_lr::parser::state::IntermediateState {
                        shift_goto_map_term,
                        shift_goto_map_nonterm,
                        reduce_map,
                        ruleset: Vec::new(),
                    };
                    state_rows.push(intermediate);
                }
                ::rusty_lr::parser::table::IntermediateTables {
                    state_rows,
                    rules,
                }
                    .into()
            })
    }
    #[doc(hidden)]
    fn __rusty_lr_parser_version() -> (usize, usize, usize) {
        (4, 6, 0)
    }
    #[doc(hidden)]
    fn __rustylr_version() -> (usize, usize, usize) {
        (1, 37, 0)
    }
    #[doc(hidden)]
    fn __rusty_lr_version() -> (usize, usize, usize) {
        (4, 6, 0)
    }
}

// ==============================Generated Codes End===============================

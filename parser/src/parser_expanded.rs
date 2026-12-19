// ================================User Codes Begin================================
use crate::expression::{self, ExprBinary, ExprBinaryData, ExprUnary, ExprUnaryData};
use crate::{
    statement, ChunkOrExpressions, Expression, ParseError as LuaParseError, Span, SpannedString,
    Statement,
};
use lua_tokenizer::{Token, TokenType};
fn binary(
    make: fn(ExprBinaryData) -> ExprBinary,
    lhs: Expression,
    op: Token,
    rhs: Expression,
) -> Expression {
    let span = lhs.span().merge_ordered(&rhs.span());
    Expression::Binary(make(ExprBinaryData::new(lhs, rhs, span, op.span())))
}
fn unary(make: fn(ExprUnaryData) -> ExprUnary, op: Token, operand: Expression) -> Expression {
    let span = op.span().merge_ordered(&operand.span());
    Expression::Unary(make(ExprUnaryData::new(operand, span, op.span())))
}

// =================================User Codes End=================================
/*
====================================Grammar=====================================

# of terminal classes: 58
# of states: 226

0: ChunkOrExpressions -> Block
1: ChunkOrExpressions -> $sep(Exp, comma, +)
2: Block -> Statement* ReturnStatement?
3: Statement -> semicolon
4: Statement -> $sep(Var, comma, +) equal $sep(Exp, comma, +)
5: Statement -> FunctionCall
6: Statement -> coloncolon ident coloncolon
7: Statement -> break_
8: Statement -> goto_ ident
9: Statement -> do_ Block end_
10: Statement -> while_ Exp do_ Block end_
11: Statement -> repeat_ Block until_ Exp
12: Statement -> if_ Exp then_ Block ElseIf* (else_, Block)? end_
13: Statement -> for_ ident equal Exp comma Exp (comma, Exp)? do_ Block end_
14: Statement -> for_ $sep(Name, comma, +) in_ $sep(Exp, comma, +) do_ Block end_
15: Statement -> function_ FuncName FuncBody
16: Statement -> local_ function_ ident FuncBody
17: Statement -> local_ $sep(AttName, comma, +) (equal, ExpList)?
18: ElseIf -> elseif_ Exp then_ Block
19: ReturnStatement -> return_ $sep(Exp, comma, *) semicolon?
20: Var -> ident
21: Var -> PrefixExp lbracket Exp rbracket
22: Var -> PrefixExp dot ident
23: PrefixExp -> Var
24: PrefixExp -> FunctionCall
25: PrefixExp -> lparen Exp rparen
26: FunctionCall -> PrefixExp (colon, Name)? Args
27: Args -> lparen $sep(Exp, comma, *) rparen
28: Args -> TableConstructor
29: Args -> string_literal
30: AttName -> ident Attrib?
31: Attrib -> less ident greater
32: Exp -> numeric_literal
33: Exp -> nil
34: Exp -> string_literal
35: Exp -> bool_
36: Exp -> dotdotdot
37: Exp -> function_ FuncBody
38: Exp -> PrefixExp
39: Exp -> TableConstructor
40: Exp -> not_ Exp
41: Exp -> hash Exp
42: Exp -> minus Exp
43: Exp -> plus Exp
44: Exp -> tilde Exp
45: Exp -> Exp asterisk Exp
46: Exp -> Exp slash Exp
47: Exp -> Exp slashslash Exp
48: Exp -> Exp percent Exp
49: Exp -> Exp plus Exp
50: Exp -> Exp minus Exp
51: Exp -> Exp dotdot Exp
52: Exp -> Exp lessless Exp
53: Exp -> Exp greatergreater Exp
54: Exp -> Exp ampersand Exp
55: Exp -> Exp tilde Exp
56: Exp -> Exp pipe Exp
57: Exp -> Exp less Exp
58: Exp -> Exp lessequal Exp
59: Exp -> Exp greater Exp
60: Exp -> Exp greaterequal Exp
61: Exp -> Exp tildeequal Exp
62: Exp -> Exp equalequal Exp
63: Exp -> Exp and_ Exp
64: Exp -> Exp or_ Exp
65: Exp -> Exp caret Exp
66: TableConstructor -> lbrace (Fields, [comma, semicolon]?)? rbrace
67: Fields -> Field
68: Fields -> Fields [comma, semicolon] Field
69: Field -> lbracket Exp rbracket equal Exp
70: Field -> ident equal Exp
71: Field -> Exp
72: FuncBody -> lparen ParList? rparen Block end_
73: FuncName -> $sep(Name, dot, +) (colon, Name)?
74: ParList -> $sep(Name, comma, +) (comma, dotdotdot)?
75: ParList -> dotdotdot
76: Statement+ -> Statement
77: Statement+ -> Statement+ Statement
78: Statement* -> Statement+
79: Statement* ->
80: ReturnStatement? -> ReturnStatement
81: ReturnStatement? ->
82: $sep(Var, comma, +) -> Var
83: $sep(Var, comma, +) -> $sep(Var, comma, +) comma Var
84: $sep(Var, comma, +) -> $sep(Var, comma, +)
85: ElseIf+ -> ElseIf
86: ElseIf+ -> ElseIf+ ElseIf
87: ElseIf* -> ElseIf+
88: ElseIf* ->
89: (else_, Block) -> else_ Block
90: (else_, Block)? -> (else_, Block)
91: (else_, Block)? ->
92: (comma, Exp) -> comma Exp
93: (comma, Exp)? -> (comma, Exp)
94: (comma, Exp)? ->
95: $sep(AttName, comma, +) -> AttName
96: $sep(AttName, comma, +) -> $sep(AttName, comma, +) comma AttName
97: $sep(AttName, comma, +) -> $sep(AttName, comma, +)
98: (equal, ExpList) -> equal $sep(Exp, comma, +)
99: (equal, ExpList)? -> (equal, ExpList)
100: (equal, ExpList)? ->
101: $sep(Exp, comma, +) -> Exp
102: $sep(Exp, comma, +) -> $sep(Exp, comma, +) comma Exp
103: $sep(Exp, comma, *) -> $sep(Exp, comma, +)
104: $sep(Exp, comma, *) ->
105: semicolon? -> semicolon
106: semicolon? ->
107: (colon, Name) -> colon ident
108: (colon, Name)? -> (colon, Name)
109: (colon, Name)? ->
110: $sep(Exp, comma, +) -> $sep(Exp, comma, +)
111: $sep(Name, comma, +) -> ident
112: $sep(Name, comma, +) -> $sep(Name, comma, +) comma ident
113: $sep(Name, comma, +) -> $sep(Name, comma, +)
114: Attrib? -> Attrib
115: Attrib? ->
116: [comma, semicolon] -> semicolon
117: [comma, semicolon] -> comma
118: [comma, semicolon]? -> [comma, semicolon]
119: [comma, semicolon]? ->
120: (Fields, [comma, semicolon]?) -> Fields [comma, semicolon]?
121: (Fields, [comma, semicolon]?)? -> (Fields, [comma, semicolon]?)
122: (Fields, [comma, semicolon]?)? ->
123: ParList? -> ParList
124: ParList? ->
125: $sep(Name, dot, +) -> ident
126: $sep(Name, dot, +) -> $sep(Name, dot, +) dot ident
127: $sep(Name, dot, +) -> $sep(Name, dot, +)
128: (comma, dotdotdot) -> comma dotdotdot
129: (comma, dotdotdot)? -> (comma, dotdotdot)
130: (comma, dotdotdot)? ->
131: Augmented -> VirtualStart(0) ChunkOrExpressions eof

*/
// =============================Generated Codes Begin==============================
///Alias of [`ChunkOrExpressionsDfsContext`].
#[allow(non_camel_case_types, dead_code)]
pub type ChunkOrExpressionsContext = ChunkOrExpressionsDfsContext;
#[allow(non_camel_case_types, dead_code)]
pub type ChunkOrExpressionsDfsContext = ::rusty_lr::parser::nondeterministic::DfsContext<
    Parser,
    Data,
    ChunkOrExpressionsExtracter,
    u8,
    2usize,
    { <Data as ::rusty_lr::parser::semantic_value::SemanticValue>::HAS_LIST_FOLDS as usize },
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
    (),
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
        unsafe { ::std::mem::transmute(value as usize) }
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
    #[inline]
    fn to_usize(&self) -> usize {
        *self as usize
    }
    #[inline]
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
        use ::rusty_lr::parser::terminalclass::TerminalClass;
        write!(f, "{}", self.as_str())
    }
}
impl std::fmt::Debug for TerminalClasses {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use ::rusty_lr::parser::terminalclass::TerminalClass;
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
    AttName,
    Attrib,
    Exp,
    TableConstructor,
    Fields,
    Field,
    FuncBody,
    FuncName,
    ParList,
    _StatementPlusInner21,
    _StatementStar22,
    _ReturnStatementQuestion23,
    _VarSepPlusInner24,
    _VarSepPlus25,
    _ElseIfPlusInner26,
    _ElseIfStar27,
    _Group28,
    __Group28Question29,
    _Group30,
    __Group30Question31,
    _AttNameSepPlusInner32,
    _AttNameSepPlus33,
    _Group34,
    __Group34Question35,
    _ExpSepPlusInner36,
    _ExpSepStar37,
    _semicolonQuestion38,
    _Group39,
    __Group39Question40,
    _ExpSepPlus41,
    _NameSepPlusInner42,
    _NameSepPlus43,
    _AttribQuestion44,
    _TermSet45,
    __TermSet45Question46,
    _Group47,
    __Group47Question48,
    _ParListQuestion49,
    _NameSepPlusInner50,
    _NameSepPlus51,
    _Group52,
    __Group52Question53,
    Augmented,
}
impl NonTerminals {
    #[inline]
    pub fn from_usize(value: usize) -> Self {
        debug_assert!(
            value < 52usize,
            "Non-terminal index {} is out of bounds (max {})",
            value,
            52usize
        );
        unsafe { ::std::mem::transmute(value as usize) }
    }
}
impl std::fmt::Display for NonTerminals {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use ::rusty_lr::parser::nonterminal::NonTerminal;
        write!(f, "{}", self.as_str())
    }
}
impl std::fmt::Debug for NonTerminals {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use ::rusty_lr::parser::nonterminal::NonTerminal;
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
            NonTerminals::AttName => "AttName",
            NonTerminals::Attrib => "Attrib",
            NonTerminals::Exp => "Exp",
            NonTerminals::TableConstructor => "TableConstructor",
            NonTerminals::Fields => "Fields",
            NonTerminals::Field => "Field",
            NonTerminals::FuncBody => "FuncBody",
            NonTerminals::FuncName => "FuncName",
            NonTerminals::ParList => "ParList",
            NonTerminals::_StatementPlusInner21 => "Statement+",
            NonTerminals::_StatementStar22 => "Statement*",
            NonTerminals::_ReturnStatementQuestion23 => "ReturnStatement?",
            NonTerminals::_VarSepPlusInner24 => "$sep(Var, comma, +)",
            NonTerminals::_VarSepPlus25 => "$sep(Var, comma, +)",
            NonTerminals::_ElseIfPlusInner26 => "ElseIf+",
            NonTerminals::_ElseIfStar27 => "ElseIf*",
            NonTerminals::_Group28 => "(else_, Block)",
            NonTerminals::__Group28Question29 => "(else_, Block)?",
            NonTerminals::_Group30 => "(comma, Exp)",
            NonTerminals::__Group30Question31 => "(comma, Exp)?",
            NonTerminals::_AttNameSepPlusInner32 => "$sep(AttName, comma, +)",
            NonTerminals::_AttNameSepPlus33 => "$sep(AttName, comma, +)",
            NonTerminals::_Group34 => "(equal, ExpList)",
            NonTerminals::__Group34Question35 => "(equal, ExpList)?",
            NonTerminals::_ExpSepPlusInner36 => "$sep(Exp, comma, +)",
            NonTerminals::_ExpSepStar37 => "$sep(Exp, comma, *)",
            NonTerminals::_semicolonQuestion38 => "semicolon?",
            NonTerminals::_Group39 => "(colon, Name)",
            NonTerminals::__Group39Question40 => "(colon, Name)?",
            NonTerminals::_ExpSepPlus41 => "$sep(Exp, comma, +)",
            NonTerminals::_NameSepPlusInner42 => "$sep(Name, comma, +)",
            NonTerminals::_NameSepPlus43 => "$sep(Name, comma, +)",
            NonTerminals::_AttribQuestion44 => "Attrib?",
            NonTerminals::_TermSet45 => "[comma, semicolon]",
            NonTerminals::__TermSet45Question46 => "[comma, semicolon]?",
            NonTerminals::_Group47 => "(Fields, [comma, semicolon]?)",
            NonTerminals::__Group47Question48 => "(Fields, [comma, semicolon]?)?",
            NonTerminals::_ParListQuestion49 => "ParList?",
            NonTerminals::_NameSepPlusInner50 => "$sep(Name, dot, +)",
            NonTerminals::_NameSepPlus51 => "$sep(Name, dot, +)",
            NonTerminals::_Group52 => "(comma, dotdotdot)",
            NonTerminals::__Group52Question53 => "(comma, dotdotdot)?",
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
            NonTerminals::AttName => None,
            NonTerminals::Attrib => None,
            NonTerminals::Exp => None,
            NonTerminals::TableConstructor => None,
            NonTerminals::Fields => None,
            NonTerminals::Field => None,
            NonTerminals::FuncBody => None,
            NonTerminals::FuncName => None,
            NonTerminals::ParList => None,
            NonTerminals::_StatementPlusInner21 => {
                Some(::rusty_lr::parser::nonterminal::NonTerminalType::PlusLeft)
            }
            NonTerminals::_StatementStar22 => {
                Some(::rusty_lr::parser::nonterminal::NonTerminalType::Star)
            }
            NonTerminals::_ReturnStatementQuestion23 => {
                Some(::rusty_lr::parser::nonterminal::NonTerminalType::Optional)
            }
            NonTerminals::_VarSepPlusInner24 => {
                Some(::rusty_lr::parser::nonterminal::NonTerminalType::PlusLeft)
            }
            NonTerminals::_VarSepPlus25 => {
                Some(::rusty_lr::parser::nonterminal::NonTerminalType::Plus)
            }
            NonTerminals::_ElseIfPlusInner26 => {
                Some(::rusty_lr::parser::nonterminal::NonTerminalType::PlusLeft)
            }
            NonTerminals::_ElseIfStar27 => {
                Some(::rusty_lr::parser::nonterminal::NonTerminalType::Star)
            }
            NonTerminals::_Group28 => Some(::rusty_lr::parser::nonterminal::NonTerminalType::Group),
            NonTerminals::__Group28Question29 => {
                Some(::rusty_lr::parser::nonterminal::NonTerminalType::Optional)
            }
            NonTerminals::_Group30 => Some(::rusty_lr::parser::nonterminal::NonTerminalType::Group),
            NonTerminals::__Group30Question31 => {
                Some(::rusty_lr::parser::nonterminal::NonTerminalType::Optional)
            }
            NonTerminals::_AttNameSepPlusInner32 => {
                Some(::rusty_lr::parser::nonterminal::NonTerminalType::PlusLeft)
            }
            NonTerminals::_AttNameSepPlus33 => {
                Some(::rusty_lr::parser::nonterminal::NonTerminalType::Plus)
            }
            NonTerminals::_Group34 => Some(::rusty_lr::parser::nonterminal::NonTerminalType::Group),
            NonTerminals::__Group34Question35 => {
                Some(::rusty_lr::parser::nonterminal::NonTerminalType::Optional)
            }
            NonTerminals::_ExpSepPlusInner36 => {
                Some(::rusty_lr::parser::nonterminal::NonTerminalType::PlusLeft)
            }
            NonTerminals::_ExpSepStar37 => {
                Some(::rusty_lr::parser::nonterminal::NonTerminalType::Star)
            }
            NonTerminals::_semicolonQuestion38 => {
                Some(::rusty_lr::parser::nonterminal::NonTerminalType::Optional)
            }
            NonTerminals::_Group39 => Some(::rusty_lr::parser::nonterminal::NonTerminalType::Group),
            NonTerminals::__Group39Question40 => {
                Some(::rusty_lr::parser::nonterminal::NonTerminalType::Optional)
            }
            NonTerminals::_ExpSepPlus41 => {
                Some(::rusty_lr::parser::nonterminal::NonTerminalType::Plus)
            }
            NonTerminals::_NameSepPlusInner42 => {
                Some(::rusty_lr::parser::nonterminal::NonTerminalType::PlusLeft)
            }
            NonTerminals::_NameSepPlus43 => {
                Some(::rusty_lr::parser::nonterminal::NonTerminalType::Plus)
            }
            NonTerminals::_AttribQuestion44 => {
                Some(::rusty_lr::parser::nonterminal::NonTerminalType::Optional)
            }
            NonTerminals::_TermSet45 => {
                Some(::rusty_lr::parser::nonterminal::NonTerminalType::TerminalSet)
            }
            NonTerminals::__TermSet45Question46 => {
                Some(::rusty_lr::parser::nonterminal::NonTerminalType::Optional)
            }
            NonTerminals::_Group47 => Some(::rusty_lr::parser::nonterminal::NonTerminalType::Group),
            NonTerminals::__Group47Question48 => {
                Some(::rusty_lr::parser::nonterminal::NonTerminalType::Optional)
            }
            NonTerminals::_ParListQuestion49 => {
                Some(::rusty_lr::parser::nonterminal::NonTerminalType::Optional)
            }
            NonTerminals::_NameSepPlusInner50 => {
                Some(::rusty_lr::parser::nonterminal::NonTerminalType::PlusLeft)
            }
            NonTerminals::_NameSepPlus51 => {
                Some(::rusty_lr::parser::nonterminal::NonTerminalType::Plus)
            }
            NonTerminals::_Group52 => Some(::rusty_lr::parser::nonterminal::NonTerminalType::Group),
            NonTerminals::__Group52Question53 => {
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
    __RustyLRData28,
    __RustyLRData29,
    __RustyLRData30,
    __RustyLRData31,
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
    __variant28(__RustyLRData28),
    __variant29(__RustyLRData29),
    __variant30(__RustyLRData30),
    __variant31(__RustyLRData31),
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
    statement::AttName,
    statement::Attrib,
    expression::ExprTable,
    Vec<expression::TableField>,
    expression::TableField,
    expression::ExprFunction,
    statement::FunctionName,
    expression::ParameterList,
    Vec<Statement>,
    Option<statement::ReturnStatement>,
    Vec<Expression>,
    Vec<statement::StmtElseIf>,
    Option<statement::Block>,
    Option<Expression>,
    Vec<statement::AttName>,
    Option<Vec<Expression>>,
    Option<Token>,
    SpannedString,
    Option<SpannedString>,
    Vec<SpannedString>,
    Option<statement::Attrib>,
    Option<Vec<expression::TableField>>,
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
            Self::__variant28(..) => f.write_str(stringify!(__variant28)),
            Self::__variant29(..) => f.write_str(stringify!(__variant29)),
            Self::__variant30(..) => f.write_str(stringify!(__variant30)),
            Self::__variant31(..) => f.write_str(stringify!(__variant31)),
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
    fn custom_reduce_action_0(
        mut ident: Token,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<SpannedString, LuaParseError> {
        Ok({ ident.into() })
    }
    #[inline(always)]
    fn __take__terminals<const KEEP: bool>(stack: &mut ::std::vec::Vec<Self>) -> Token {
        let slot = if KEEP {
            ::std::mem::replace(stack.last_mut().unwrap(), Self::Empty)
        } else {
            stack.pop().unwrap()
        };
        let Self::__terminals(value) = slot else { unreachable!() };
        value
    }
    #[inline(always)]
    fn __take__variant1<const KEEP: bool>(
        stack: &mut ::std::vec::Vec<Self>,
    ) -> ChunkOrExpressions {
        let slot = if KEEP {
            ::std::mem::replace(stack.last_mut().unwrap(), Self::Empty)
        } else {
            stack.pop().unwrap()
        };
        let Self::__variant1(value) = slot else { unreachable!() };
        value
    }
    #[inline(always)]
    fn __take__variant2<const KEEP: bool>(
        stack: &mut ::std::vec::Vec<Self>,
    ) -> statement::Block {
        let slot = if KEEP {
            ::std::mem::replace(stack.last_mut().unwrap(), Self::Empty)
        } else {
            stack.pop().unwrap()
        };
        let Self::__variant2(value) = slot else { unreachable!() };
        value
    }
    #[inline(always)]
    fn __take__variant3<const KEEP: bool>(
        stack: &mut ::std::vec::Vec<Self>,
    ) -> Statement {
        let slot = if KEEP {
            ::std::mem::replace(stack.last_mut().unwrap(), Self::Empty)
        } else {
            stack.pop().unwrap()
        };
        let Self::__variant3(value) = slot else { unreachable!() };
        value
    }
    #[inline(always)]
    fn __take__variant4<const KEEP: bool>(
        stack: &mut ::std::vec::Vec<Self>,
    ) -> statement::StmtElseIf {
        let slot = if KEEP {
            ::std::mem::replace(stack.last_mut().unwrap(), Self::Empty)
        } else {
            stack.pop().unwrap()
        };
        let Self::__variant4(value) = slot else { unreachable!() };
        value
    }
    #[inline(always)]
    fn __take__variant5<const KEEP: bool>(
        stack: &mut ::std::vec::Vec<Self>,
    ) -> statement::ReturnStatement {
        let slot = if KEEP {
            ::std::mem::replace(stack.last_mut().unwrap(), Self::Empty)
        } else {
            stack.pop().unwrap()
        };
        let Self::__variant5(value) = slot else { unreachable!() };
        value
    }
    #[inline(always)]
    fn __take__variant6<const KEEP: bool>(
        stack: &mut ::std::vec::Vec<Self>,
    ) -> Expression {
        let slot = if KEEP {
            ::std::mem::replace(stack.last_mut().unwrap(), Self::Empty)
        } else {
            stack.pop().unwrap()
        };
        let Self::__variant6(value) = slot else { unreachable!() };
        value
    }
    #[inline(always)]
    fn __take__variant7<const KEEP: bool>(
        stack: &mut ::std::vec::Vec<Self>,
    ) -> expression::ExprFunctionCall {
        let slot = if KEEP {
            ::std::mem::replace(stack.last_mut().unwrap(), Self::Empty)
        } else {
            stack.pop().unwrap()
        };
        let Self::__variant7(value) = slot else { unreachable!() };
        value
    }
    #[inline(always)]
    fn __take__variant8<const KEEP: bool>(
        stack: &mut ::std::vec::Vec<Self>,
    ) -> expression::FunctionCallArguments {
        let slot = if KEEP {
            ::std::mem::replace(stack.last_mut().unwrap(), Self::Empty)
        } else {
            stack.pop().unwrap()
        };
        let Self::__variant8(value) = slot else { unreachable!() };
        value
    }
    #[inline(always)]
    fn __take__variant9<const KEEP: bool>(
        stack: &mut ::std::vec::Vec<Self>,
    ) -> statement::AttName {
        let slot = if KEEP {
            ::std::mem::replace(stack.last_mut().unwrap(), Self::Empty)
        } else {
            stack.pop().unwrap()
        };
        let Self::__variant9(value) = slot else { unreachable!() };
        value
    }
    #[inline(always)]
    fn __take__variant10<const KEEP: bool>(
        stack: &mut ::std::vec::Vec<Self>,
    ) -> statement::Attrib {
        let slot = if KEEP {
            ::std::mem::replace(stack.last_mut().unwrap(), Self::Empty)
        } else {
            stack.pop().unwrap()
        };
        let Self::__variant10(value) = slot else { unreachable!() };
        value
    }
    #[inline(always)]
    fn __take__variant11<const KEEP: bool>(
        stack: &mut ::std::vec::Vec<Self>,
    ) -> expression::ExprTable {
        let slot = if KEEP {
            ::std::mem::replace(stack.last_mut().unwrap(), Self::Empty)
        } else {
            stack.pop().unwrap()
        };
        let Self::__variant11(value) = slot else { unreachable!() };
        value
    }
    #[inline(always)]
    fn __take__variant12<const KEEP: bool>(
        stack: &mut ::std::vec::Vec<Self>,
    ) -> Vec<expression::TableField> {
        let slot = if KEEP {
            ::std::mem::replace(stack.last_mut().unwrap(), Self::Empty)
        } else {
            stack.pop().unwrap()
        };
        let Self::__variant12(value) = slot else { unreachable!() };
        value
    }
    #[inline(always)]
    fn __take__variant13<const KEEP: bool>(
        stack: &mut ::std::vec::Vec<Self>,
    ) -> expression::TableField {
        let slot = if KEEP {
            ::std::mem::replace(stack.last_mut().unwrap(), Self::Empty)
        } else {
            stack.pop().unwrap()
        };
        let Self::__variant13(value) = slot else { unreachable!() };
        value
    }
    #[inline(always)]
    fn __take__variant14<const KEEP: bool>(
        stack: &mut ::std::vec::Vec<Self>,
    ) -> expression::ExprFunction {
        let slot = if KEEP {
            ::std::mem::replace(stack.last_mut().unwrap(), Self::Empty)
        } else {
            stack.pop().unwrap()
        };
        let Self::__variant14(value) = slot else { unreachable!() };
        value
    }
    #[inline(always)]
    fn __take__variant15<const KEEP: bool>(
        stack: &mut ::std::vec::Vec<Self>,
    ) -> statement::FunctionName {
        let slot = if KEEP {
            ::std::mem::replace(stack.last_mut().unwrap(), Self::Empty)
        } else {
            stack.pop().unwrap()
        };
        let Self::__variant15(value) = slot else { unreachable!() };
        value
    }
    #[inline(always)]
    fn __take__variant16<const KEEP: bool>(
        stack: &mut ::std::vec::Vec<Self>,
    ) -> expression::ParameterList {
        let slot = if KEEP {
            ::std::mem::replace(stack.last_mut().unwrap(), Self::Empty)
        } else {
            stack.pop().unwrap()
        };
        let Self::__variant16(value) = slot else { unreachable!() };
        value
    }
    #[inline(always)]
    fn __take__variant17<const KEEP: bool>(
        stack: &mut ::std::vec::Vec<Self>,
    ) -> Vec<Statement> {
        let slot = if KEEP {
            ::std::mem::replace(stack.last_mut().unwrap(), Self::Empty)
        } else {
            stack.pop().unwrap()
        };
        let Self::__variant17(value) = slot else { unreachable!() };
        value
    }
    #[inline(always)]
    fn __take__variant18<const KEEP: bool>(
        stack: &mut ::std::vec::Vec<Self>,
    ) -> Option<statement::ReturnStatement> {
        let slot = if KEEP {
            ::std::mem::replace(stack.last_mut().unwrap(), Self::Empty)
        } else {
            stack.pop().unwrap()
        };
        let Self::__variant18(value) = slot else { unreachable!() };
        value
    }
    #[inline(always)]
    fn __take__variant19<const KEEP: bool>(
        stack: &mut ::std::vec::Vec<Self>,
    ) -> Vec<Expression> {
        let slot = if KEEP {
            ::std::mem::replace(stack.last_mut().unwrap(), Self::Empty)
        } else {
            stack.pop().unwrap()
        };
        let Self::__variant19(value) = slot else { unreachable!() };
        value
    }
    #[inline(always)]
    fn __take__variant20<const KEEP: bool>(
        stack: &mut ::std::vec::Vec<Self>,
    ) -> Vec<statement::StmtElseIf> {
        let slot = if KEEP {
            ::std::mem::replace(stack.last_mut().unwrap(), Self::Empty)
        } else {
            stack.pop().unwrap()
        };
        let Self::__variant20(value) = slot else { unreachable!() };
        value
    }
    #[inline(always)]
    fn __take__variant21<const KEEP: bool>(
        stack: &mut ::std::vec::Vec<Self>,
    ) -> Option<statement::Block> {
        let slot = if KEEP {
            ::std::mem::replace(stack.last_mut().unwrap(), Self::Empty)
        } else {
            stack.pop().unwrap()
        };
        let Self::__variant21(value) = slot else { unreachable!() };
        value
    }
    #[inline(always)]
    fn __take__variant22<const KEEP: bool>(
        stack: &mut ::std::vec::Vec<Self>,
    ) -> Option<Expression> {
        let slot = if KEEP {
            ::std::mem::replace(stack.last_mut().unwrap(), Self::Empty)
        } else {
            stack.pop().unwrap()
        };
        let Self::__variant22(value) = slot else { unreachable!() };
        value
    }
    #[inline(always)]
    fn __take__variant23<const KEEP: bool>(
        stack: &mut ::std::vec::Vec<Self>,
    ) -> Vec<statement::AttName> {
        let slot = if KEEP {
            ::std::mem::replace(stack.last_mut().unwrap(), Self::Empty)
        } else {
            stack.pop().unwrap()
        };
        let Self::__variant23(value) = slot else { unreachable!() };
        value
    }
    #[inline(always)]
    fn __take__variant24<const KEEP: bool>(
        stack: &mut ::std::vec::Vec<Self>,
    ) -> Option<Vec<Expression>> {
        let slot = if KEEP {
            ::std::mem::replace(stack.last_mut().unwrap(), Self::Empty)
        } else {
            stack.pop().unwrap()
        };
        let Self::__variant24(value) = slot else { unreachable!() };
        value
    }
    #[inline(always)]
    fn __take__variant25<const KEEP: bool>(
        stack: &mut ::std::vec::Vec<Self>,
    ) -> Option<Token> {
        let slot = if KEEP {
            ::std::mem::replace(stack.last_mut().unwrap(), Self::Empty)
        } else {
            stack.pop().unwrap()
        };
        let Self::__variant25(value) = slot else { unreachable!() };
        value
    }
    #[inline(always)]
    fn __take__variant26<const KEEP: bool>(
        stack: &mut ::std::vec::Vec<Self>,
    ) -> SpannedString {
        let slot = if KEEP {
            ::std::mem::replace(stack.last_mut().unwrap(), Self::Empty)
        } else {
            stack.pop().unwrap()
        };
        let Self::__variant26(value) = slot else { unreachable!() };
        value
    }
    #[inline(always)]
    fn __take__variant27<const KEEP: bool>(
        stack: &mut ::std::vec::Vec<Self>,
    ) -> Option<SpannedString> {
        let slot = if KEEP {
            ::std::mem::replace(stack.last_mut().unwrap(), Self::Empty)
        } else {
            stack.pop().unwrap()
        };
        let Self::__variant27(value) = slot else { unreachable!() };
        value
    }
    #[inline(always)]
    fn __take__variant28<const KEEP: bool>(
        stack: &mut ::std::vec::Vec<Self>,
    ) -> Vec<SpannedString> {
        let slot = if KEEP {
            ::std::mem::replace(stack.last_mut().unwrap(), Self::Empty)
        } else {
            stack.pop().unwrap()
        };
        let Self::__variant28(value) = slot else { unreachable!() };
        value
    }
    #[inline(always)]
    fn __take__variant29<const KEEP: bool>(
        stack: &mut ::std::vec::Vec<Self>,
    ) -> Option<statement::Attrib> {
        let slot = if KEEP {
            ::std::mem::replace(stack.last_mut().unwrap(), Self::Empty)
        } else {
            stack.pop().unwrap()
        };
        let Self::__variant29(value) = slot else { unreachable!() };
        value
    }
    #[inline(always)]
    fn __take__variant30<const KEEP: bool>(
        stack: &mut ::std::vec::Vec<Self>,
    ) -> Option<Vec<expression::TableField>> {
        let slot = if KEEP {
            ::std::mem::replace(stack.last_mut().unwrap(), Self::Empty)
        } else {
            stack.pop().unwrap()
        };
        let Self::__variant30(value) = slot else { unreachable!() };
        value
    }
    #[inline(always)]
    fn __take__variant31<const KEEP: bool>(
        stack: &mut ::std::vec::Vec<Self>,
    ) -> Option<expression::ParameterList> {
        let slot = if KEEP {
            ::std::mem::replace(stack.last_mut().unwrap(), Self::Empty)
        } else {
            stack.pop().unwrap()
        };
        let Self::__variant31(value) = slot else { unreachable!() };
        value
    }
    ///ChunkOrExpressions -> Block
    #[inline]
    fn reduce_ChunkOrExpressions_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.pop();
        }
        let mut Block = Self::__take__variant2::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = { ChunkOrExpressions::Chunk(Block) };
        *__data_stack.last_mut().unwrap() = Self::__variant1(__res);
        Ok(())
    }
    ///ChunkOrExpressions -> $sep(Exp, comma, +)
    #[inline]
    fn reduce_ChunkOrExpressions_1(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.pop();
        }
        let mut ExpList = Self::__take__variant19::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = { ChunkOrExpressions::Expressions(ExpList) };
        *__data_stack.last_mut().unwrap() = Self::__variant1(__res);
        Ok(())
    }
    ///Block -> Statement* ReturnStatement?
    #[inline]
    fn reduce_Block_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant18(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::__variant17(_)))
            );
        }
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.truncate(__location_stack.len() - 2);
        }
        let mut ret = Self::__take__variant18::<false>(__data_stack);
        let mut stmts = Self::__take__variant17::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = {
            let first = stmts
                .first()
                .map(Statement::span)
                .unwrap_or_else(Span::new_none);
            let last = ret
                .as_ref()
                .map(statement::ReturnStatement::span)
                .or_else(|| stmts.last().map(Statement::span))
                .unwrap_or_else(Span::new_none);
            statement::Block::new(stmts, ret, first.merge_ordered(&last))
        };
        *__data_stack.last_mut().unwrap() = Self::__variant2(__res);
        Ok(())
    }
    ///Statement -> semicolon
    #[inline]
    fn reduce_Statement_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.pop();
        }
        let mut semicolon = Self::__take__terminals::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = { Statement::None(statement::StmtNone::new(semicolon.span())) };
        *__data_stack.last_mut().unwrap() = Self::__variant3(__res);
        Ok(())
    }
    ///Statement -> $sep(Var, comma, +) equal $sep(Exp, comma, +)
    #[inline]
    fn reduce_Statement_1(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::__terminals(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 2usize), Some(&
                Data::__variant19(_)))
            );
        }
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.truncate(__location_stack.len() - 3);
        }
        let mut ExpList = Self::__take__variant19::<false>(__data_stack);
        let mut equal = Self::__take__terminals::<false>(__data_stack);
        let mut vars = Self::__take__variant19::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = {
            let span = vars
                .first()
                .unwrap()
                .span()
                .merge_ordered(&ExpList.last().unwrap().span());
            Statement::Assignment(
                statement::StmtAssignment::new(vars, ExpList, span, equal.span()),
            )
        };
        *__data_stack.last_mut().unwrap() = Self::__variant3(__res);
        Ok(())
    }
    ///Statement -> FunctionCall
    #[inline]
    fn reduce_Statement_2(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.pop();
        }
        let mut FunctionCall = Self::__take__variant7::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = { Statement::FunctionCall(FunctionCall) };
        *__data_stack.last_mut().unwrap() = Self::__variant3(__res);
        Ok(())
    }
    ///Statement -> coloncolon ident coloncolon
    #[inline]
    fn reduce_Statement_3(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.truncate(__location_stack.len() - 3);
        }
        let mut __rustylr_data_2 = Self::__take__terminals::<false>(__data_stack);
        let mut __rustylr_data_1 = Self::__take__terminals::<false>(__data_stack);
        let mut __rustylr_data_0 = Self::__take__terminals::<true>(__data_stack);
        let __rustylr_data_1 = Self::custom_reduce_action_0(
            __rustylr_data_1,
            data,
            __rustylr_location0,
        )?;
        let mut Name = __rustylr_data_1;
        debug_assert!(__push_data);
        let __res = {
            let span = __rustylr_data_0.span().merge_ordered(&__rustylr_data_2.span());
            Statement::Label(statement::StmtLabel::new(Name, span))
        };
        *__data_stack.last_mut().unwrap() = Self::__variant3(__res);
        Ok(())
    }
    ///Statement -> break_
    #[inline]
    fn reduce_Statement_4(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.pop();
        }
        let mut break_ = Self::__take__terminals::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = { Statement::Break(statement::StmtBreak::new(break_.span())) };
        *__data_stack.last_mut().unwrap() = Self::__variant3(__res);
        Ok(())
    }
    ///Statement -> goto_ ident
    #[inline]
    fn reduce_Statement_5(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.truncate(__location_stack.len() - 2);
        }
        let mut __rustylr_data_1 = Self::__take__terminals::<false>(__data_stack);
        let mut goto_ = Self::__take__terminals::<true>(__data_stack);
        let __rustylr_data_1 = Self::custom_reduce_action_0(
            __rustylr_data_1,
            data,
            __rustylr_location0,
        )?;
        let mut Name = __rustylr_data_1;
        debug_assert!(__push_data);
        let __res = {
            let span = goto_.span().merge_ordered(&Name.span());
            Statement::Goto(statement::StmtGoto::new(Name, span))
        };
        *__data_stack.last_mut().unwrap() = Self::__variant3(__res);
        Ok(())
    }
    ///Statement -> do_ Block end_
    #[inline]
    fn reduce_Statement_6(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.truncate(__location_stack.len() - 3);
        }
        let mut end_ = Self::__take__terminals::<false>(__data_stack);
        let mut Block = Self::__take__variant2::<false>(__data_stack);
        let mut do_ = Self::__take__terminals::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = {
            let span = do_.span().merge_ordered(&end_.span());
            Statement::Do(statement::StmtDo::new(Block, span))
        };
        *__data_stack.last_mut().unwrap() = Self::__variant3(__res);
        Ok(())
    }
    ///Statement -> while_ Exp do_ Block end_
    #[inline]
    fn reduce_Statement_7(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
                Data::__terminals(_) | & Data::Empty))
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
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.truncate(__location_stack.len() - 5);
        }
        let mut end_ = Self::__take__terminals::<false>(__data_stack);
        let mut Block = Self::__take__variant2::<false>(__data_stack);
        __data_stack.truncate(__data_stack.len() - 1);
        let mut Exp = Self::__take__variant6::<false>(__data_stack);
        let mut while_ = Self::__take__terminals::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = {
            let span = while_.span().merge_ordered(&end_.span());
            Statement::While(statement::StmtWhile::new(Exp, Block, span))
        };
        *__data_stack.last_mut().unwrap() = Self::__variant3(__res);
        Ok(())
    }
    ///Statement -> repeat_ Block until_ Exp
    #[inline]
    fn reduce_Statement_8(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.truncate(__location_stack.len() - 4);
        }
        let mut Exp = Self::__take__variant6::<false>(__data_stack);
        __data_stack.truncate(__data_stack.len() - 1);
        let mut Block = Self::__take__variant2::<false>(__data_stack);
        let mut repeat_ = Self::__take__terminals::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = {
            let span = repeat_.span().merge_ordered(&Exp.span());
            Statement::Repeat(statement::StmtRepeat::new(Block, Exp, span))
        };
        *__data_stack.last_mut().unwrap() = Self::__variant3(__res);
        Ok(())
    }
    ///Statement -> if_ Exp then_ Block ElseIf* (else_, Block)? end_
    #[inline]
    fn reduce_Statement_9(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
                Data::__variant21(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 2usize), Some(&
                Data::__variant20(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 3usize), Some(&
                Data::__variant2(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 4usize), Some(&
                Data::__terminals(_) | & Data::Empty))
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
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.truncate(__location_stack.len() - 7);
        }
        let mut end_ = Self::__take__terminals::<false>(__data_stack);
        let mut else_ = Self::__take__variant21::<false>(__data_stack);
        let mut elseifs = Self::__take__variant20::<false>(__data_stack);
        let mut Block = Self::__take__variant2::<false>(__data_stack);
        __data_stack.truncate(__data_stack.len() - 1);
        let mut Exp = Self::__take__variant6::<false>(__data_stack);
        let mut if_ = Self::__take__terminals::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = {
            let span = if_.span().merge_ordered(&end_.span());
            Statement::If(statement::StmtIf::new(Exp, Block, elseifs, else_, span))
        };
        *__data_stack.last_mut().unwrap() = Self::__variant3(__res);
        Ok(())
    }
    ///Statement -> for_ ident equal Exp comma Exp (comma, Exp)? do_ Block end_
    #[inline]
    fn reduce_Statement_10(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
                Data::__terminals(_) | & Data::Empty))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 3usize), Some(&
                Data::__variant22(_)))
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
                Data::__terminals(_) | & Data::Empty))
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
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.truncate(__location_stack.len() - 10);
        }
        let mut end_ = Self::__take__terminals::<false>(__data_stack);
        let mut Block = Self::__take__variant2::<false>(__data_stack);
        __data_stack.truncate(__data_stack.len() - 1);
        let mut step = Self::__take__variant22::<false>(__data_stack);
        let mut end = Self::__take__variant6::<false>(__data_stack);
        __data_stack.truncate(__data_stack.len() - 1);
        let mut start = Self::__take__variant6::<false>(__data_stack);
        __data_stack.truncate(__data_stack.len() - 1);
        let mut __rustylr_data_1 = Self::__take__terminals::<false>(__data_stack);
        let mut for_ = Self::__take__terminals::<true>(__data_stack);
        let __rustylr_data_1 = Self::custom_reduce_action_0(
            __rustylr_data_1,
            data,
            __rustylr_location0,
        )?;
        let mut Name = __rustylr_data_1;
        debug_assert!(__push_data);
        let __res = {
            let span = for_.span().merge_ordered(&end_.span());
            Statement::For(
                statement::StmtFor::new(
                    Name.into(),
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
        *__data_stack.last_mut().unwrap() = Self::__variant3(__res);
        Ok(())
    }
    ///Statement -> for_ $sep(Name, comma, +) in_ $sep(Exp, comma, +) do_ Block end_
    #[inline]
    fn reduce_Statement_11(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
                Data::__terminals(_) | & Data::Empty))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 3usize), Some(&
                Data::__variant19(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 4usize), Some(&
                Data::Empty))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 5usize), Some(&
                Data::__variant28(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 6usize), Some(&
                Data::__terminals(_)))
            );
        }
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.truncate(__location_stack.len() - 7);
        }
        let mut end_ = Self::__take__terminals::<false>(__data_stack);
        let mut Block = Self::__take__variant2::<false>(__data_stack);
        __data_stack.truncate(__data_stack.len() - 1);
        let mut ExpList = Self::__take__variant19::<false>(__data_stack);
        __data_stack.truncate(__data_stack.len() - 1);
        let mut NameList = Self::__take__variant28::<false>(__data_stack);
        let mut for_ = Self::__take__terminals::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = {
            let span = for_.span().merge_ordered(&end_.span());
            Statement::ForGeneric(
                statement::StmtForGeneric::new(NameList, ExpList, Block, span),
            )
        };
        *__data_stack.last_mut().unwrap() = Self::__variant3(__res);
        Ok(())
    }
    ///Statement -> function_ FuncName FuncBody
    #[inline]
    fn reduce_Statement_12(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::__variant15(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 2usize), Some(&
                Data::__terminals(_)))
            );
        }
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.truncate(__location_stack.len() - 3);
        }
        let mut FuncBody = Self::__take__variant14::<false>(__data_stack);
        let mut FuncName = Self::__take__variant15::<false>(__data_stack);
        let mut function_ = Self::__take__terminals::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = {
            let span = function_.span().merge_ordered(&FuncBody.span());
            Statement::FunctionDefinition(
                statement::StmtFunctionDefinition::new(FuncName, FuncBody, span),
            )
        };
        *__data_stack.last_mut().unwrap() = Self::__variant3(__res);
        Ok(())
    }
    ///Statement -> local_ function_ ident FuncBody
    #[inline]
    fn reduce_Statement_13(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::__terminals(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 2usize), Some(&
                Data::__terminals(_) | & Data::Empty))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 3usize), Some(&
                Data::__terminals(_)))
            );
        }
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.truncate(__location_stack.len() - 4);
        }
        let mut FuncBody = Self::__take__variant14::<false>(__data_stack);
        let mut __rustylr_data_2 = Self::__take__terminals::<false>(__data_stack);
        __data_stack.truncate(__data_stack.len() - 1);
        let mut local_ = Self::__take__terminals::<true>(__data_stack);
        let __rustylr_data_2 = Self::custom_reduce_action_0(
            __rustylr_data_2,
            data,
            __rustylr_location0,
        )?;
        let mut Name = __rustylr_data_2;
        debug_assert!(__push_data);
        let __res = {
            let span = local_.span().merge_ordered(&FuncBody.span());
            Statement::FunctionDefinitionLocal(
                statement::StmtFunctionDefinitionLocal::new(Name, FuncBody, span),
            )
        };
        *__data_stack.last_mut().unwrap() = Self::__variant3(__res);
        Ok(())
    }
    ///Statement -> local_ $sep(AttName, comma, +) (equal, ExpList)?
    #[inline]
    fn reduce_Statement_14(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant24(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::__variant23(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 2usize), Some(&
                Data::__terminals(_)))
            );
        }
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.truncate(__location_stack.len() - 3);
        }
        let mut values = Self::__take__variant24::<false>(__data_stack);
        let mut names = Self::__take__variant23::<false>(__data_stack);
        let mut local_ = Self::__take__terminals::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = {
            let span = match &values {
                Some(rhs) => local_.span().merge_ordered(&rhs.last().unwrap().span()),
                None => names.last().unwrap().span(),
            };
            Statement::LocalDeclaration(
                statement::StmtLocalDeclaration::new(names, values, span),
            )
        };
        *__data_stack.last_mut().unwrap() = Self::__variant3(__res);
        Ok(())
    }
    ///ElseIf -> elseif_ Exp then_ Block
    #[inline]
    fn reduce_ElseIf_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.truncate(__location_stack.len() - 4);
        }
        let mut Block = Self::__take__variant2::<false>(__data_stack);
        let mut then_ = Self::__take__terminals::<false>(__data_stack);
        let mut Exp = Self::__take__variant6::<false>(__data_stack);
        let mut elseif_ = Self::__take__terminals::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = {
            let span = if Block.span().is_none() {
                elseif_.span().merge_ordered(&then_.span())
            } else {
                elseif_.span().merge_ordered(&Block.span())
            };
            statement::StmtElseIf::new(Exp, Block, span)
        };
        *__data_stack.last_mut().unwrap() = Self::__variant4(__res);
        Ok(())
    }
    ///ReturnStatement -> return_ $sep(Exp, comma, *) semicolon?
    #[inline]
    fn reduce_ReturnStatement_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
                Data::__variant19(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 2usize), Some(&
                Data::__terminals(_)))
            );
        }
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.truncate(__location_stack.len() - 3);
        }
        let mut semicolon = Self::__take__variant25::<false>(__data_stack);
        let mut values = Self::__take__variant19::<false>(__data_stack);
        let mut return_ = Self::__take__terminals::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = {
            let last = semicolon
                .map(|t| t.span())
                .or_else(|| values.last().map(Expression::span));
            let span = last
                .map_or(return_.span(), |end| return_.span().merge_ordered(&end));
            statement::ReturnStatement::new(values, span)
        };
        *__data_stack.last_mut().unwrap() = Self::__variant5(__res);
        Ok(())
    }
    ///Var -> ident
    #[inline]
    fn reduce_Var_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.pop();
        }
        let mut ident = Self::__take__terminals::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = { Expression::Ident(ident.into()) };
        *__data_stack.last_mut().unwrap() = Self::__variant6(__res);
        Ok(())
    }
    ///Var -> PrefixExp lbracket Exp rbracket
    #[inline]
    fn reduce_Var_1(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
                Data::__terminals(_) | & Data::Empty))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 3usize), Some(&
                Data::__variant6(_)))
            );
        }
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.truncate(__location_stack.len() - 4);
        }
        let mut rbracket = Self::__take__terminals::<false>(__data_stack);
        let mut Exp = Self::__take__variant6::<false>(__data_stack);
        __data_stack.truncate(__data_stack.len() - 1);
        let mut PrefixExp = Self::__take__variant6::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = {
            let span = PrefixExp.span().merge_ordered(&rbracket.span());
            Expression::TableIndex(expression::ExprTableIndex::new(PrefixExp, Exp, span))
        };
        *__data_stack.last_mut().unwrap() = Self::__variant6(__res);
        Ok(())
    }
    ///Var -> PrefixExp dot ident
    #[inline]
    fn reduce_Var_2(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.truncate(__location_stack.len() - 3);
        }
        let mut ident = Self::__take__terminals::<false>(__data_stack);
        __data_stack.truncate(__data_stack.len() - 1);
        let mut PrefixExp = Self::__take__variant6::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = {
            let span = PrefixExp.span().merge_ordered(&ident.span());
            let key = Expression::String(ident.into());
            Expression::TableIndex(expression::ExprTableIndex::new(PrefixExp, key, span))
        };
        *__data_stack.last_mut().unwrap() = Self::__variant6(__res);
        Ok(())
    }
    ///PrefixExp -> FunctionCall
    #[inline]
    fn reduce_PrefixExp_1(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.pop();
        }
        let mut FunctionCall = Self::__take__variant7::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = { Expression::FunctionCall(FunctionCall) };
        *__data_stack.last_mut().unwrap() = Self::__variant6(__res);
        Ok(())
    }
    ///PrefixExp -> lparen Exp rparen
    #[inline]
    fn reduce_PrefixExp_2(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__terminals(_) | & Data::Empty))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::__variant6(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 2usize), Some(&
                Data::__terminals(_) | & Data::Empty))
            );
        }
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.truncate(__location_stack.len() - 3);
        }
        __data_stack.truncate(__data_stack.len() - 1);
        let mut Exp = Self::__take__variant6::<false>(__data_stack);
        __data_stack.truncate(__data_stack.len() - 1);
        debug_assert!(__push_data);
        let __res = Exp;
        __data_stack.push(Self::__variant6(__res));
        Ok(())
    }
    ///FunctionCall -> PrefixExp (colon, Name)? Args
    #[inline]
    fn reduce_FunctionCall_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
                Data::__variant27(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 2usize), Some(&
                Data::__variant6(_)))
            );
        }
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.truncate(__location_stack.len() - 3);
        }
        let mut Args = Self::__take__variant8::<false>(__data_stack);
        let mut method = Self::__take__variant27::<false>(__data_stack);
        let mut PrefixExp = Self::__take__variant6::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = {
            let span = PrefixExp.span().merge_ordered(&Args.span());
            expression::ExprFunctionCall::new(PrefixExp, method, Args, span)
        };
        *__data_stack.last_mut().unwrap() = Self::__variant7(__res);
        Ok(())
    }
    ///Args -> lparen $sep(Exp, comma, *) rparen
    #[inline]
    fn reduce_Args_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
                Data::__variant19(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 2usize), Some(&
                Data::__terminals(_)))
            );
        }
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.truncate(__location_stack.len() - 3);
        }
        let mut rparen = Self::__take__terminals::<false>(__data_stack);
        let mut args = Self::__take__variant19::<false>(__data_stack);
        let mut lparen = Self::__take__terminals::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = {
            let span = lparen.span().merge_ordered(&rparen.span());
            expression::FunctionCallArguments::new(args, span)
        };
        *__data_stack.last_mut().unwrap() = Self::__variant8(__res);
        Ok(())
    }
    ///Args -> TableConstructor
    #[inline]
    fn reduce_Args_1(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.pop();
        }
        let mut TableConstructor = Self::__take__variant11::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = {
            let span = TableConstructor.span();
            expression::FunctionCallArguments::new(
                vec![Expression::Table(TableConstructor)],
                span,
            )
        };
        *__data_stack.last_mut().unwrap() = Self::__variant8(__res);
        Ok(())
    }
    ///Args -> string_literal
    #[inline]
    fn reduce_Args_2(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.pop();
        }
        let mut string_literal = Self::__take__terminals::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = {
            let span = string_literal.span();
            expression::FunctionCallArguments::new(
                vec![Expression::String(string_literal.into())],
                span,
            )
        };
        *__data_stack.last_mut().unwrap() = Self::__variant8(__res);
        Ok(())
    }
    ///AttName -> ident Attrib?
    #[inline]
    fn reduce_AttName_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant29(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::__terminals(_)))
            );
        }
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.truncate(__location_stack.len() - 2);
        }
        let mut Attrib = Self::__take__variant29::<false>(__data_stack);
        let mut __rustylr_data_0 = Self::__take__terminals::<true>(__data_stack);
        let __rustylr_data_0 = Self::custom_reduce_action_0(
            __rustylr_data_0,
            data,
            __rustylr_location0,
        )?;
        let mut Name = __rustylr_data_0;
        debug_assert!(__push_data);
        let __res = {
            let span = Name.span();
            statement::AttName::new(Name, Attrib, span)
        };
        *__data_stack.last_mut().unwrap() = Self::__variant9(__res);
        Ok(())
    }
    ///Attrib -> less ident greater
    #[inline]
    fn reduce_Attrib_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__terminals(_) | & Data::Empty))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::__terminals(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 2usize), Some(&
                Data::__terminals(_) | & Data::Empty))
            );
        }
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.truncate(__location_stack.len() - 3);
        }
        __data_stack.truncate(__data_stack.len() - 1);
        let mut __rustylr_data_1 = Self::__take__terminals::<false>(__data_stack);
        __data_stack.truncate(__data_stack.len() - 1);
        let __rustylr_data_1 = Self::custom_reduce_action_0(
            __rustylr_data_1,
            data,
            __rustylr_location0,
        )?;
        let mut Name = __rustylr_data_1;
        debug_assert!(__push_data);
        let __res = {
            match Name.as_str() {
                "const" => statement::Attrib::Const,
                "close" => statement::Attrib::Close,
                _ => return Err(LuaParseError::UnknownAttribute(Name)),
            }
        };
        __data_stack.push(Self::__variant10(__res));
        Ok(())
    }
    ///Exp -> numeric_literal
    #[inline]
    fn reduce_Exp_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.pop();
        }
        let mut numeric_literal = Self::__take__terminals::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = { Expression::Numeric(numeric_literal.into()) };
        *__data_stack.last_mut().unwrap() = Self::__variant6(__res);
        Ok(())
    }
    ///Exp -> nil
    #[inline]
    fn reduce_Exp_1(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.pop();
        }
        let mut nil = Self::__take__terminals::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = { Expression::Nil(nil.into()) };
        *__data_stack.last_mut().unwrap() = Self::__variant6(__res);
        Ok(())
    }
    ///Exp -> string_literal
    #[inline]
    fn reduce_Exp_2(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.pop();
        }
        let mut string_literal = Self::__take__terminals::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = { Expression::String(string_literal.into()) };
        *__data_stack.last_mut().unwrap() = Self::__variant6(__res);
        Ok(())
    }
    ///Exp -> bool_
    #[inline]
    fn reduce_Exp_3(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.pop();
        }
        let mut bool_ = Self::__take__terminals::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = { Expression::Bool(bool_.into()) };
        *__data_stack.last_mut().unwrap() = Self::__variant6(__res);
        Ok(())
    }
    ///Exp -> dotdotdot
    #[inline]
    fn reduce_Exp_4(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.pop();
        }
        let mut dotdotdot = Self::__take__terminals::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = { Expression::Variadic(dotdotdot.into()) };
        *__data_stack.last_mut().unwrap() = Self::__variant6(__res);
        Ok(())
    }
    ///Exp -> function_ FuncBody
    #[inline]
    fn reduce_Exp_5(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::__terminals(_)))
            );
        }
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.truncate(__location_stack.len() - 2);
        }
        let mut FuncBody = Self::__take__variant14::<false>(__data_stack);
        let mut function_ = Self::__take__terminals::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = {
            FuncBody.span = function_.span().merge_ordered(&FuncBody.span());
            Expression::Function(FuncBody)
        };
        *__data_stack.last_mut().unwrap() = Self::__variant6(__res);
        Ok(())
    }
    ///Exp -> TableConstructor
    #[inline]
    fn reduce_Exp_7(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.pop();
        }
        let mut TableConstructor = Self::__take__variant11::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = { Expression::Table(TableConstructor) };
        *__data_stack.last_mut().unwrap() = Self::__variant6(__res);
        Ok(())
    }
    ///Exp -> not_ Exp
    #[inline]
    fn reduce_Exp_8(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.truncate(__location_stack.len() - 2);
        }
        let mut __rustylr_data_1 = Self::__take__variant6::<false>(__data_stack);
        let mut __rustylr_data_0 = Self::__take__terminals::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = { unary(ExprUnary::LogicalNot, __rustylr_data_0, __rustylr_data_1) };
        *__data_stack.last_mut().unwrap() = Self::__variant6(__res);
        Ok(())
    }
    ///Exp -> hash Exp
    #[inline]
    fn reduce_Exp_9(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.truncate(__location_stack.len() - 2);
        }
        let mut __rustylr_data_1 = Self::__take__variant6::<false>(__data_stack);
        let mut __rustylr_data_0 = Self::__take__terminals::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = { unary(ExprUnary::Length, __rustylr_data_0, __rustylr_data_1) };
        *__data_stack.last_mut().unwrap() = Self::__variant6(__res);
        Ok(())
    }
    ///Exp -> minus Exp
    #[inline]
    fn reduce_Exp_10(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.truncate(__location_stack.len() - 2);
        }
        let mut __rustylr_data_1 = Self::__take__variant6::<false>(__data_stack);
        let mut __rustylr_data_0 = Self::__take__terminals::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = { unary(ExprUnary::Minus, __rustylr_data_0, __rustylr_data_1) };
        *__data_stack.last_mut().unwrap() = Self::__variant6(__res);
        Ok(())
    }
    ///Exp -> plus Exp
    #[inline]
    fn reduce_Exp_11(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.truncate(__location_stack.len() - 2);
        }
        let mut __rustylr_data_1 = Self::__take__variant6::<false>(__data_stack);
        let mut __rustylr_data_0 = Self::__take__terminals::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = { unary(ExprUnary::Plus, __rustylr_data_0, __rustylr_data_1) };
        *__data_stack.last_mut().unwrap() = Self::__variant6(__res);
        Ok(())
    }
    ///Exp -> tilde Exp
    #[inline]
    fn reduce_Exp_12(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.truncate(__location_stack.len() - 2);
        }
        let mut __rustylr_data_1 = Self::__take__variant6::<false>(__data_stack);
        let mut __rustylr_data_0 = Self::__take__terminals::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = { unary(ExprUnary::BitwiseNot, __rustylr_data_0, __rustylr_data_1) };
        *__data_stack.last_mut().unwrap() = Self::__variant6(__res);
        Ok(())
    }
    ///Exp -> Exp asterisk Exp
    #[inline]
    fn reduce_Exp_13(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.truncate(__location_stack.len() - 3);
        }
        let mut __rustylr_data_2 = Self::__take__variant6::<false>(__data_stack);
        let mut __rustylr_data_1 = Self::__take__terminals::<false>(__data_stack);
        let mut __rustylr_data_0 = Self::__take__variant6::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = {
            binary(ExprBinary::Mul, __rustylr_data_0, __rustylr_data_1, __rustylr_data_2)
        };
        *__data_stack.last_mut().unwrap() = Self::__variant6(__res);
        Ok(())
    }
    ///Exp -> Exp slash Exp
    #[inline]
    fn reduce_Exp_14(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.truncate(__location_stack.len() - 3);
        }
        let mut __rustylr_data_2 = Self::__take__variant6::<false>(__data_stack);
        let mut __rustylr_data_1 = Self::__take__terminals::<false>(__data_stack);
        let mut __rustylr_data_0 = Self::__take__variant6::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = {
            binary(ExprBinary::Div, __rustylr_data_0, __rustylr_data_1, __rustylr_data_2)
        };
        *__data_stack.last_mut().unwrap() = Self::__variant6(__res);
        Ok(())
    }
    ///Exp -> Exp slashslash Exp
    #[inline]
    fn reduce_Exp_15(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.truncate(__location_stack.len() - 3);
        }
        let mut __rustylr_data_2 = Self::__take__variant6::<false>(__data_stack);
        let mut __rustylr_data_1 = Self::__take__terminals::<false>(__data_stack);
        let mut __rustylr_data_0 = Self::__take__variant6::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = {
            binary(
                ExprBinary::FloorDiv,
                __rustylr_data_0,
                __rustylr_data_1,
                __rustylr_data_2,
            )
        };
        *__data_stack.last_mut().unwrap() = Self::__variant6(__res);
        Ok(())
    }
    ///Exp -> Exp percent Exp
    #[inline]
    fn reduce_Exp_16(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.truncate(__location_stack.len() - 3);
        }
        let mut __rustylr_data_2 = Self::__take__variant6::<false>(__data_stack);
        let mut __rustylr_data_1 = Self::__take__terminals::<false>(__data_stack);
        let mut __rustylr_data_0 = Self::__take__variant6::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = {
            binary(ExprBinary::Mod, __rustylr_data_0, __rustylr_data_1, __rustylr_data_2)
        };
        *__data_stack.last_mut().unwrap() = Self::__variant6(__res);
        Ok(())
    }
    ///Exp -> Exp plus Exp
    #[inline]
    fn reduce_Exp_17(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.truncate(__location_stack.len() - 3);
        }
        let mut __rustylr_data_2 = Self::__take__variant6::<false>(__data_stack);
        let mut __rustylr_data_1 = Self::__take__terminals::<false>(__data_stack);
        let mut __rustylr_data_0 = Self::__take__variant6::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = {
            binary(ExprBinary::Add, __rustylr_data_0, __rustylr_data_1, __rustylr_data_2)
        };
        *__data_stack.last_mut().unwrap() = Self::__variant6(__res);
        Ok(())
    }
    ///Exp -> Exp minus Exp
    #[inline]
    fn reduce_Exp_18(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.truncate(__location_stack.len() - 3);
        }
        let mut __rustylr_data_2 = Self::__take__variant6::<false>(__data_stack);
        let mut __rustylr_data_1 = Self::__take__terminals::<false>(__data_stack);
        let mut __rustylr_data_0 = Self::__take__variant6::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = {
            binary(ExprBinary::Sub, __rustylr_data_0, __rustylr_data_1, __rustylr_data_2)
        };
        *__data_stack.last_mut().unwrap() = Self::__variant6(__res);
        Ok(())
    }
    ///Exp -> Exp dotdot Exp
    #[inline]
    fn reduce_Exp_19(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.truncate(__location_stack.len() - 3);
        }
        let mut __rustylr_data_2 = Self::__take__variant6::<false>(__data_stack);
        let mut __rustylr_data_1 = Self::__take__terminals::<false>(__data_stack);
        let mut __rustylr_data_0 = Self::__take__variant6::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = {
            binary(
                ExprBinary::Concat,
                __rustylr_data_0,
                __rustylr_data_1,
                __rustylr_data_2,
            )
        };
        *__data_stack.last_mut().unwrap() = Self::__variant6(__res);
        Ok(())
    }
    ///Exp -> Exp lessless Exp
    #[inline]
    fn reduce_Exp_20(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.truncate(__location_stack.len() - 3);
        }
        let mut __rustylr_data_2 = Self::__take__variant6::<false>(__data_stack);
        let mut __rustylr_data_1 = Self::__take__terminals::<false>(__data_stack);
        let mut __rustylr_data_0 = Self::__take__variant6::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = {
            binary(
                ExprBinary::ShiftLeft,
                __rustylr_data_0,
                __rustylr_data_1,
                __rustylr_data_2,
            )
        };
        *__data_stack.last_mut().unwrap() = Self::__variant6(__res);
        Ok(())
    }
    ///Exp -> Exp greatergreater Exp
    #[inline]
    fn reduce_Exp_21(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.truncate(__location_stack.len() - 3);
        }
        let mut __rustylr_data_2 = Self::__take__variant6::<false>(__data_stack);
        let mut __rustylr_data_1 = Self::__take__terminals::<false>(__data_stack);
        let mut __rustylr_data_0 = Self::__take__variant6::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = {
            binary(
                ExprBinary::ShiftRight,
                __rustylr_data_0,
                __rustylr_data_1,
                __rustylr_data_2,
            )
        };
        *__data_stack.last_mut().unwrap() = Self::__variant6(__res);
        Ok(())
    }
    ///Exp -> Exp ampersand Exp
    #[inline]
    fn reduce_Exp_22(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.truncate(__location_stack.len() - 3);
        }
        let mut __rustylr_data_2 = Self::__take__variant6::<false>(__data_stack);
        let mut __rustylr_data_1 = Self::__take__terminals::<false>(__data_stack);
        let mut __rustylr_data_0 = Self::__take__variant6::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = {
            binary(
                ExprBinary::BitwiseAnd,
                __rustylr_data_0,
                __rustylr_data_1,
                __rustylr_data_2,
            )
        };
        *__data_stack.last_mut().unwrap() = Self::__variant6(__res);
        Ok(())
    }
    ///Exp -> Exp tilde Exp
    #[inline]
    fn reduce_Exp_23(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.truncate(__location_stack.len() - 3);
        }
        let mut __rustylr_data_2 = Self::__take__variant6::<false>(__data_stack);
        let mut __rustylr_data_1 = Self::__take__terminals::<false>(__data_stack);
        let mut __rustylr_data_0 = Self::__take__variant6::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = {
            binary(
                ExprBinary::BitwiseXor,
                __rustylr_data_0,
                __rustylr_data_1,
                __rustylr_data_2,
            )
        };
        *__data_stack.last_mut().unwrap() = Self::__variant6(__res);
        Ok(())
    }
    ///Exp -> Exp pipe Exp
    #[inline]
    fn reduce_Exp_24(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.truncate(__location_stack.len() - 3);
        }
        let mut __rustylr_data_2 = Self::__take__variant6::<false>(__data_stack);
        let mut __rustylr_data_1 = Self::__take__terminals::<false>(__data_stack);
        let mut __rustylr_data_0 = Self::__take__variant6::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = {
            binary(
                ExprBinary::BitwiseOr,
                __rustylr_data_0,
                __rustylr_data_1,
                __rustylr_data_2,
            )
        };
        *__data_stack.last_mut().unwrap() = Self::__variant6(__res);
        Ok(())
    }
    ///Exp -> Exp less Exp
    #[inline]
    fn reduce_Exp_25(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.truncate(__location_stack.len() - 3);
        }
        let mut __rustylr_data_2 = Self::__take__variant6::<false>(__data_stack);
        let mut __rustylr_data_1 = Self::__take__terminals::<false>(__data_stack);
        let mut __rustylr_data_0 = Self::__take__variant6::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = {
            binary(
                ExprBinary::LessThan,
                __rustylr_data_0,
                __rustylr_data_1,
                __rustylr_data_2,
            )
        };
        *__data_stack.last_mut().unwrap() = Self::__variant6(__res);
        Ok(())
    }
    ///Exp -> Exp lessequal Exp
    #[inline]
    fn reduce_Exp_26(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.truncate(__location_stack.len() - 3);
        }
        let mut __rustylr_data_2 = Self::__take__variant6::<false>(__data_stack);
        let mut __rustylr_data_1 = Self::__take__terminals::<false>(__data_stack);
        let mut __rustylr_data_0 = Self::__take__variant6::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = {
            binary(
                ExprBinary::LessEqual,
                __rustylr_data_0,
                __rustylr_data_1,
                __rustylr_data_2,
            )
        };
        *__data_stack.last_mut().unwrap() = Self::__variant6(__res);
        Ok(())
    }
    ///Exp -> Exp greater Exp
    #[inline]
    fn reduce_Exp_27(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.truncate(__location_stack.len() - 3);
        }
        let mut __rustylr_data_2 = Self::__take__variant6::<false>(__data_stack);
        let mut __rustylr_data_1 = Self::__take__terminals::<false>(__data_stack);
        let mut __rustylr_data_0 = Self::__take__variant6::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = {
            binary(
                ExprBinary::GreaterThan,
                __rustylr_data_0,
                __rustylr_data_1,
                __rustylr_data_2,
            )
        };
        *__data_stack.last_mut().unwrap() = Self::__variant6(__res);
        Ok(())
    }
    ///Exp -> Exp greaterequal Exp
    #[inline]
    fn reduce_Exp_28(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.truncate(__location_stack.len() - 3);
        }
        let mut __rustylr_data_2 = Self::__take__variant6::<false>(__data_stack);
        let mut __rustylr_data_1 = Self::__take__terminals::<false>(__data_stack);
        let mut __rustylr_data_0 = Self::__take__variant6::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = {
            binary(
                ExprBinary::GreaterEqual,
                __rustylr_data_0,
                __rustylr_data_1,
                __rustylr_data_2,
            )
        };
        *__data_stack.last_mut().unwrap() = Self::__variant6(__res);
        Ok(())
    }
    ///Exp -> Exp tildeequal Exp
    #[inline]
    fn reduce_Exp_29(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.truncate(__location_stack.len() - 3);
        }
        let mut __rustylr_data_2 = Self::__take__variant6::<false>(__data_stack);
        let mut __rustylr_data_1 = Self::__take__terminals::<false>(__data_stack);
        let mut __rustylr_data_0 = Self::__take__variant6::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = {
            binary(
                ExprBinary::NotEqual,
                __rustylr_data_0,
                __rustylr_data_1,
                __rustylr_data_2,
            )
        };
        *__data_stack.last_mut().unwrap() = Self::__variant6(__res);
        Ok(())
    }
    ///Exp -> Exp equalequal Exp
    #[inline]
    fn reduce_Exp_30(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.truncate(__location_stack.len() - 3);
        }
        let mut __rustylr_data_2 = Self::__take__variant6::<false>(__data_stack);
        let mut __rustylr_data_1 = Self::__take__terminals::<false>(__data_stack);
        let mut __rustylr_data_0 = Self::__take__variant6::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = {
            binary(
                ExprBinary::Equal,
                __rustylr_data_0,
                __rustylr_data_1,
                __rustylr_data_2,
            )
        };
        *__data_stack.last_mut().unwrap() = Self::__variant6(__res);
        Ok(())
    }
    ///Exp -> Exp and_ Exp
    #[inline]
    fn reduce_Exp_31(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.truncate(__location_stack.len() - 3);
        }
        let mut __rustylr_data_2 = Self::__take__variant6::<false>(__data_stack);
        let mut __rustylr_data_1 = Self::__take__terminals::<false>(__data_stack);
        let mut __rustylr_data_0 = Self::__take__variant6::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = {
            binary(
                ExprBinary::LogicalAnd,
                __rustylr_data_0,
                __rustylr_data_1,
                __rustylr_data_2,
            )
        };
        *__data_stack.last_mut().unwrap() = Self::__variant6(__res);
        Ok(())
    }
    ///Exp -> Exp or_ Exp
    #[inline]
    fn reduce_Exp_32(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.truncate(__location_stack.len() - 3);
        }
        let mut __rustylr_data_2 = Self::__take__variant6::<false>(__data_stack);
        let mut __rustylr_data_1 = Self::__take__terminals::<false>(__data_stack);
        let mut __rustylr_data_0 = Self::__take__variant6::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = {
            binary(
                ExprBinary::LogicalOr,
                __rustylr_data_0,
                __rustylr_data_1,
                __rustylr_data_2,
            )
        };
        *__data_stack.last_mut().unwrap() = Self::__variant6(__res);
        Ok(())
    }
    ///Exp -> Exp caret Exp
    #[inline]
    fn reduce_Exp_33(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.truncate(__location_stack.len() - 3);
        }
        let mut __rustylr_data_2 = Self::__take__variant6::<false>(__data_stack);
        let mut __rustylr_data_1 = Self::__take__terminals::<false>(__data_stack);
        let mut __rustylr_data_0 = Self::__take__variant6::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = {
            binary(ExprBinary::Pow, __rustylr_data_0, __rustylr_data_1, __rustylr_data_2)
        };
        *__data_stack.last_mut().unwrap() = Self::__variant6(__res);
        Ok(())
    }
    ///TableConstructor -> lbrace (Fields, [comma, semicolon]?)? rbrace
    #[inline]
    fn reduce_TableConstructor_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
                Data::__variant30(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 2usize), Some(&
                Data::__terminals(_)))
            );
        }
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.truncate(__location_stack.len() - 3);
        }
        let mut rbrace = Self::__take__terminals::<false>(__data_stack);
        let mut fields = Self::__take__variant30::<false>(__data_stack);
        let mut lbrace = Self::__take__terminals::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = {
            let span = lbrace.span().merge_ordered(&rbrace.span());
            expression::ExprTable::new(fields.unwrap_or_default(), span)
        };
        *__data_stack.last_mut().unwrap() = Self::__variant11(__res);
        Ok(())
    }
    ///Fields -> Field
    #[inline]
    fn reduce_Fields_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
        }
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.pop();
        }
        let mut Field = Self::__take__variant13::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = { vec![Field] };
        *__data_stack.last_mut().unwrap() = Self::__variant12(__res);
        Ok(())
    }
    ///Fields -> Fields [comma, semicolon] Field
    #[inline]
    fn reduce_Fields_1(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
                Data::Empty))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 2usize), Some(&
                Data::__variant12(_)))
            );
        }
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.truncate(__location_stack.len() - 3);
        }
        let mut Field = Self::__take__variant13::<false>(__data_stack);
        __data_stack.truncate(__data_stack.len() - 1);
        let mut Fields = Self::__take__variant12::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = {
            Fields.push(Field);
            Fields
        };
        *__data_stack.last_mut().unwrap() = Self::__variant12(__res);
        Ok(())
    }
    ///Field -> lbracket Exp rbracket equal Exp
    #[inline]
    fn reduce_Field_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
                Data::__terminals(_) | & Data::Empty))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 2usize), Some(&
                Data::__terminals(_) | & Data::Empty))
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
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.truncate(__location_stack.len() - 5);
        }
        let mut v = Self::__take__variant6::<false>(__data_stack);
        __data_stack.truncate(__data_stack.len() - 2);
        let mut k = Self::__take__variant6::<false>(__data_stack);
        let mut lbracket = Self::__take__terminals::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = {
            let span = lbracket.span().merge_ordered(&v.span());
            expression::TableField::KeyValue(
                expression::TableFieldKeyValue::new(k, v, span),
            )
        };
        *__data_stack.last_mut().unwrap() = Self::__variant13(__res);
        Ok(())
    }
    ///Field -> ident equal Exp
    #[inline]
    fn reduce_Field_1(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
                Data::__terminals(_) | & Data::Empty))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 2usize), Some(&
                Data::__terminals(_)))
            );
        }
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.truncate(__location_stack.len() - 3);
        }
        let mut Exp = Self::__take__variant6::<false>(__data_stack);
        __data_stack.truncate(__data_stack.len() - 1);
        let mut __rustylr_data_0 = Self::__take__terminals::<true>(__data_stack);
        let __rustylr_data_0 = Self::custom_reduce_action_0(
            __rustylr_data_0,
            data,
            __rustylr_location0,
        )?;
        let mut Name = __rustylr_data_0;
        debug_assert!(__push_data);
        let __res = {
            let span = Name.span().merge_ordered(&Exp.span());
            expression::TableField::NameValue(
                expression::TableFieldNameValue::new(Name, Exp, span),
            )
        };
        *__data_stack.last_mut().unwrap() = Self::__variant13(__res);
        Ok(())
    }
    ///Field -> Exp
    #[inline]
    fn reduce_Field_2(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.pop();
        }
        let mut Exp = Self::__take__variant6::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = {
            expression::TableField::Value(expression::TableFieldValue::new(Exp))
        };
        *__data_stack.last_mut().unwrap() = Self::__variant13(__res);
        Ok(())
    }
    ///FuncBody -> lparen ParList? rparen Block end_
    #[inline]
    fn reduce_FuncBody_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
                Data::__terminals(_) | & Data::Empty))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 3usize), Some(&
                Data::__variant31(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 4usize), Some(&
                Data::__terminals(_)))
            );
        }
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.truncate(__location_stack.len() - 5);
        }
        let mut end_ = Self::__take__terminals::<false>(__data_stack);
        let mut Block = Self::__take__variant2::<false>(__data_stack);
        __data_stack.truncate(__data_stack.len() - 1);
        let mut ParList = Self::__take__variant31::<false>(__data_stack);
        let mut lparen = Self::__take__terminals::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = {
            let span = lparen.span().merge_ordered(&end_.span());
            expression::ExprFunction::new(ParList, Block, span)
        };
        *__data_stack.last_mut().unwrap() = Self::__variant14(__res);
        Ok(())
    }
    ///FuncName -> $sep(Name, dot, +) (colon, Name)?
    #[inline]
    fn reduce_FuncName_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant27(_)))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::__variant28(_)))
            );
        }
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.truncate(__location_stack.len() - 2);
        }
        let mut method = Self::__take__variant27::<false>(__data_stack);
        let mut names = Self::__take__variant28::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = {
            let last = method.as_ref().unwrap_or_else(|| names.last().unwrap());
            let span = names.first().unwrap().span().merge_ordered(&last.span());
            statement::FunctionName::new(names, method, span)
        };
        *__data_stack.last_mut().unwrap() = Self::__variant15(__res);
        Ok(())
    }
    ///ParList -> $sep(Name, comma, +) (comma, dotdotdot)?
    #[inline]
    fn reduce_ParList_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
                Data::__variant28(_)))
            );
        }
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.truncate(__location_stack.len() - 2);
        }
        let mut var = Self::__take__variant25::<false>(__data_stack);
        let mut NameList = Self::__take__variant28::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = {
            let first = NameList.first().unwrap().span();
            let span = var.as_ref().map_or(first, |v| first.merge_ordered(&v.span()));
            expression::ParameterList::new(NameList, var.is_some(), span)
        };
        *__data_stack.last_mut().unwrap() = Self::__variant16(__res);
        Ok(())
    }
    ///ParList -> dotdotdot
    #[inline]
    fn reduce_ParList_1(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.pop();
        }
        let mut dotdotdot = Self::__take__terminals::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = {
            expression::ParameterList::new(Vec::new(), true, dotdotdot.span())
        };
        *__data_stack.last_mut().unwrap() = Self::__variant16(__res);
        Ok(())
    }
    ///Statement+ -> Statement
    #[inline]
    fn reduce__StatementPlusInner21_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.pop();
        }
        let mut A = Self::__take__variant3::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = {
            let __first = A;
            let mut __items = ::std::vec::Vec::new();
            __items.push(__first);
            __items
        };
        *__data_stack.last_mut().unwrap() = Self::__variant17(__res);
        Ok(())
    }
    ///Statement+ -> Statement+ Statement
    #[inline]
    fn reduce__StatementPlusInner21_1(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
                Data::__variant17(_)))
            );
        }
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.truncate(__location_stack.len() - 2);
        }
        let mut A = Self::__take__variant3::<false>(__data_stack);
        let __rustylr_slot = __data_stack.last_mut().unwrap();
        match __rustylr_slot {
            Self::__variant17(__rustylr_items) => __rustylr_items.push(A),
            _ => unreachable!(),
        }
        if !__push_data {
            *__rustylr_slot = Self::Empty;
        }
        Ok(())
    }
    ///Statement* ->
    #[inline]
    fn reduce__StatementStar22_1(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)] {}
        debug_assert!(__push_data);
        let __res = vec![];
        __data_stack.push(Self::__variant17(__res));
        Ok(())
    }
    ///ReturnStatement? -> ReturnStatement
    #[inline]
    fn reduce__ReturnStatementQuestion23_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.pop();
        }
        let mut A = Self::__take__variant5::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = Some(A);
        *__data_stack.last_mut().unwrap() = Self::__variant18(__res);
        Ok(())
    }
    ///ReturnStatement? ->
    #[inline]
    fn reduce__ReturnStatementQuestion23_1(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)] {}
        debug_assert!(__push_data);
        let __res = None;
        __data_stack.push(Self::__variant18(__res));
        Ok(())
    }
    ///$sep(Var, comma, +) -> Var
    #[inline]
    fn reduce__VarSepPlusInner24_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.pop();
        }
        let mut __token0 = Self::__take__variant6::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = {
            let __first = __token0;
            let mut __items = ::std::vec::Vec::new();
            __items.push(__first);
            __items
        };
        *__data_stack.last_mut().unwrap() = Self::__variant19(__res);
        Ok(())
    }
    ///$sep(Var, comma, +) -> $sep(Var, comma, +) comma Var
    #[inline]
    fn reduce__VarSepPlusInner24_1(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
                Data::__variant19(_)))
            );
        }
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.truncate(__location_stack.len() - 3);
        }
        let mut __token1 = Self::__take__variant6::<false>(__data_stack);
        __data_stack.truncate(__data_stack.len() - 1);
        let __rustylr_slot = __data_stack.last_mut().unwrap();
        match __rustylr_slot {
            Self::__variant19(__rustylr_items) => __rustylr_items.push(__token1),
            _ => unreachable!(),
        }
        if !__push_data {
            *__rustylr_slot = Self::Empty;
        }
        Ok(())
    }
    ///ElseIf+ -> ElseIf
    #[inline]
    fn reduce__ElseIfPlusInner26_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.pop();
        }
        let mut A = Self::__take__variant4::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = {
            let __first = A;
            let mut __items = ::std::vec::Vec::new();
            __items.push(__first);
            __items
        };
        *__data_stack.last_mut().unwrap() = Self::__variant20(__res);
        Ok(())
    }
    ///ElseIf+ -> ElseIf+ ElseIf
    #[inline]
    fn reduce__ElseIfPlusInner26_1(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
                Data::__variant20(_)))
            );
        }
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.truncate(__location_stack.len() - 2);
        }
        let mut A = Self::__take__variant4::<false>(__data_stack);
        let __rustylr_slot = __data_stack.last_mut().unwrap();
        match __rustylr_slot {
            Self::__variant20(__rustylr_items) => __rustylr_items.push(A),
            _ => unreachable!(),
        }
        if !__push_data {
            *__rustylr_slot = Self::Empty;
        }
        Ok(())
    }
    ///ElseIf* ->
    #[inline]
    fn reduce__ElseIfStar27_1(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)] {}
        debug_assert!(__push_data);
        let __res = vec![];
        __data_stack.push(Self::__variant20(__res));
        Ok(())
    }
    ///(else_, Block) -> else_ Block
    #[inline]
    fn reduce__Group28_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.truncate(__location_stack.len() - 2);
        }
        let mut __token1 = Self::__take__variant2::<false>(__data_stack);
        debug_assert!(__push_data);
        let __res = __token1;
        *__data_stack.last_mut().unwrap() = Self::__variant2(__res);
        Ok(())
    }
    ///(else_, Block)? -> (else_, Block)
    #[inline]
    fn reduce___Group28Question29_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.pop();
        }
        let mut A = Self::__take__variant2::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = Some(A);
        *__data_stack.last_mut().unwrap() = Self::__variant21(__res);
        Ok(())
    }
    ///(else_, Block)? ->
    #[inline]
    fn reduce___Group28Question29_1(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)] {}
        debug_assert!(__push_data);
        let __res = None;
        __data_stack.push(Self::__variant21(__res));
        Ok(())
    }
    ///(comma, Exp) -> comma Exp
    #[inline]
    fn reduce__Group30_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.truncate(__location_stack.len() - 2);
        }
        let mut __token1 = Self::__take__variant6::<false>(__data_stack);
        debug_assert!(__push_data);
        let __res = __token1;
        *__data_stack.last_mut().unwrap() = Self::__variant6(__res);
        Ok(())
    }
    ///(comma, Exp)? -> (comma, Exp)
    #[inline]
    fn reduce___Group30Question31_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.pop();
        }
        let mut A = Self::__take__variant6::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = Some(A);
        *__data_stack.last_mut().unwrap() = Self::__variant22(__res);
        Ok(())
    }
    ///(comma, Exp)? ->
    #[inline]
    fn reduce___Group30Question31_1(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)] {}
        debug_assert!(__push_data);
        let __res = None;
        __data_stack.push(Self::__variant22(__res));
        Ok(())
    }
    ///$sep(AttName, comma, +) -> AttName
    #[inline]
    fn reduce__AttNameSepPlusInner32_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.pop();
        }
        let mut __token0 = Self::__take__variant9::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = {
            let __first = __token0;
            let mut __items = ::std::vec::Vec::new();
            __items.push(__first);
            __items
        };
        *__data_stack.last_mut().unwrap() = Self::__variant23(__res);
        Ok(())
    }
    ///$sep(AttName, comma, +) -> $sep(AttName, comma, +) comma AttName
    #[inline]
    fn reduce__AttNameSepPlusInner32_1(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
                Data::Empty))
            );
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 2usize), Some(&
                Data::__variant23(_)))
            );
        }
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.truncate(__location_stack.len() - 3);
        }
        let mut __token1 = Self::__take__variant9::<false>(__data_stack);
        __data_stack.truncate(__data_stack.len() - 1);
        let __rustylr_slot = __data_stack.last_mut().unwrap();
        match __rustylr_slot {
            Self::__variant23(__rustylr_items) => __rustylr_items.push(__token1),
            _ => unreachable!(),
        }
        if !__push_data {
            *__rustylr_slot = Self::Empty;
        }
        Ok(())
    }
    ///(equal, ExpList) -> equal $sep(Exp, comma, +)
    #[inline]
    fn reduce__Group34_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 1usize), Some(&
                Data::__terminals(_) | & Data::Empty))
            );
        }
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.truncate(__location_stack.len() - 2);
        }
        let mut __token1 = Self::__take__variant19::<false>(__data_stack);
        __data_stack.truncate(__data_stack.len() - 1);
        debug_assert!(__push_data);
        let __res = __token1;
        __data_stack.push(Self::__variant19(__res));
        Ok(())
    }
    ///(equal, ExpList)? -> (equal, ExpList)
    #[inline]
    fn reduce___Group34Question35_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.pop();
        }
        let mut A = Self::__take__variant19::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = Some(A);
        *__data_stack.last_mut().unwrap() = Self::__variant24(__res);
        Ok(())
    }
    ///(equal, ExpList)? ->
    #[inline]
    fn reduce___Group34Question35_1(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)] {}
        debug_assert!(__push_data);
        let __res = None;
        __data_stack.push(Self::__variant24(__res));
        Ok(())
    }
    ///$sep(Exp, comma, +) -> Exp
    #[inline]
    fn reduce__ExpSepPlusInner36_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.pop();
        }
        let mut __token0 = Self::__take__variant6::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = {
            let __first = __token0;
            let mut __items = ::std::vec::Vec::new();
            __items.push(__first);
            __items
        };
        *__data_stack.last_mut().unwrap() = Self::__variant19(__res);
        Ok(())
    }
    ///$sep(Exp, comma, +) -> $sep(Exp, comma, +) comma Exp
    #[inline]
    fn reduce__ExpSepPlusInner36_1(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
                Data::__variant19(_)))
            );
        }
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.truncate(__location_stack.len() - 3);
        }
        let mut __token1 = Self::__take__variant6::<false>(__data_stack);
        __data_stack.truncate(__data_stack.len() - 1);
        let __rustylr_slot = __data_stack.last_mut().unwrap();
        match __rustylr_slot {
            Self::__variant19(__rustylr_items) => __rustylr_items.push(__token1),
            _ => unreachable!(),
        }
        if !__push_data {
            *__rustylr_slot = Self::Empty;
        }
        Ok(())
    }
    ///$sep(Exp, comma, *) ->
    #[inline]
    fn reduce__ExpSepStar37_1(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)] {}
        debug_assert!(__push_data);
        let __res = vec![];
        __data_stack.push(Self::__variant19(__res));
        Ok(())
    }
    ///semicolon? ->
    #[inline]
    fn reduce__semicolonQuestion38_1(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)] {}
        debug_assert!(__push_data);
        let __res = None;
        __data_stack.push(Self::__variant25(__res));
        Ok(())
    }
    ///(colon, Name) -> colon ident
    #[inline]
    fn reduce__Group39_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.truncate(__location_stack.len() - 2);
        }
        let mut __rustylr_data_1 = Self::__take__terminals::<false>(__data_stack);
        let __rustylr_data_1 = Self::custom_reduce_action_0(
            __rustylr_data_1,
            data,
            __rustylr_location0,
        )?;
        let mut __token1 = __rustylr_data_1;
        debug_assert!(__push_data);
        let __res = __token1;
        *__data_stack.last_mut().unwrap() = Self::__variant26(__res);
        Ok(())
    }
    ///(colon, Name)? -> (colon, Name)
    #[inline]
    fn reduce___Group39Question40_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
        }
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.pop();
        }
        let mut A = Self::__take__variant26::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = Some(A);
        *__data_stack.last_mut().unwrap() = Self::__variant27(__res);
        Ok(())
    }
    ///(colon, Name)? ->
    #[inline]
    fn reduce___Group39Question40_1(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)] {}
        debug_assert!(__push_data);
        let __res = None;
        __data_stack.push(Self::__variant27(__res));
        Ok(())
    }
    ///$sep(Name, comma, +) -> ident
    #[inline]
    fn reduce__NameSepPlusInner42_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.pop();
        }
        let mut __rustylr_data_0 = Self::__take__terminals::<true>(__data_stack);
        let __rustylr_data_0 = Self::custom_reduce_action_0(
            __rustylr_data_0,
            data,
            __rustylr_location0,
        )?;
        let mut __token0 = __rustylr_data_0;
        debug_assert!(__push_data);
        let __res = {
            let __first = __token0;
            let mut __items = ::std::vec::Vec::new();
            __items.push(__first);
            __items
        };
        *__data_stack.last_mut().unwrap() = Self::__variant28(__res);
        Ok(())
    }
    ///$sep(Name, comma, +) -> $sep(Name, comma, +) comma ident
    #[inline]
    fn reduce__NameSepPlusInner42_1(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
                Data::__variant28(_)))
            );
        }
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.truncate(__location_stack.len() - 3);
        }
        let mut __rustylr_data_2 = Self::__take__terminals::<false>(__data_stack);
        __data_stack.truncate(__data_stack.len() - 1);
        let mut __token0 = Self::__take__variant28::<true>(__data_stack);
        let __rustylr_data_2 = Self::custom_reduce_action_0(
            __rustylr_data_2,
            data,
            __rustylr_location0,
        )?;
        let mut __token1 = __rustylr_data_2;
        debug_assert!(__push_data);
        let __res = {
            __token0.push(__token1);
            __token0
        };
        *__data_stack.last_mut().unwrap() = Self::__variant28(__res);
        Ok(())
    }
    ///Attrib? -> Attrib
    #[inline]
    fn reduce__AttribQuestion44_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.pop();
        }
        let mut A = Self::__take__variant10::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = Some(A);
        *__data_stack.last_mut().unwrap() = Self::__variant29(__res);
        Ok(())
    }
    ///Attrib? ->
    #[inline]
    fn reduce__AttribQuestion44_1(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)] {}
        debug_assert!(__push_data);
        let __res = None;
        __data_stack.push(Self::__variant29(__res));
        Ok(())
    }
    ///(Fields, [comma, semicolon]?) -> Fields [comma, semicolon]?
    #[inline]
    fn reduce__Group47_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
                Data::__variant12(_)))
            );
        }
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.truncate(__location_stack.len() - 2);
        }
        __data_stack.truncate(__data_stack.len() - 1);
        let mut __token0 = Self::__take__variant12::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = __token0;
        *__data_stack.last_mut().unwrap() = Self::__variant12(__res);
        Ok(())
    }
    ///(Fields, [comma, semicolon]?)? -> (Fields, [comma, semicolon]?)
    #[inline]
    fn reduce___Group47Question48_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                matches!(__data_stack.get(__data_stack.len() - 1 - 0usize), Some(&
                Data::__variant12(_)))
            );
        }
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.pop();
        }
        let mut A = Self::__take__variant12::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = Some(A);
        *__data_stack.last_mut().unwrap() = Self::__variant30(__res);
        Ok(())
    }
    ///(Fields, [comma, semicolon]?)? ->
    #[inline]
    fn reduce___Group47Question48_1(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)] {}
        debug_assert!(__push_data);
        let __res = None;
        __data_stack.push(Self::__variant30(__res));
        Ok(())
    }
    ///ParList? -> ParList
    #[inline]
    fn reduce__ParListQuestion49_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.pop();
        }
        let mut A = Self::__take__variant16::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = Some(A);
        *__data_stack.last_mut().unwrap() = Self::__variant31(__res);
        Ok(())
    }
    ///ParList? ->
    #[inline]
    fn reduce__ParListQuestion49_1(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)] {}
        debug_assert!(__push_data);
        let __res = None;
        __data_stack.push(Self::__variant31(__res));
        Ok(())
    }
    ///$sep(Name, dot, +) -> ident
    #[inline]
    fn reduce__NameSepPlusInner50_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.pop();
        }
        let mut __rustylr_data_0 = Self::__take__terminals::<true>(__data_stack);
        let __rustylr_data_0 = Self::custom_reduce_action_0(
            __rustylr_data_0,
            data,
            __rustylr_location0,
        )?;
        let mut __token0 = __rustylr_data_0;
        debug_assert!(__push_data);
        let __res = {
            let __first = __token0;
            let mut __items = ::std::vec::Vec::new();
            __items.push(__first);
            __items
        };
        *__data_stack.last_mut().unwrap() = Self::__variant28(__res);
        Ok(())
    }
    ///$sep(Name, dot, +) -> $sep(Name, dot, +) dot ident
    #[inline]
    fn reduce__NameSepPlusInner50_1(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
                Data::__variant28(_)))
            );
        }
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.truncate(__location_stack.len() - 3);
        }
        let mut __rustylr_data_2 = Self::__take__terminals::<false>(__data_stack);
        __data_stack.truncate(__data_stack.len() - 1);
        let mut __token0 = Self::__take__variant28::<true>(__data_stack);
        let __rustylr_data_2 = Self::custom_reduce_action_0(
            __rustylr_data_2,
            data,
            __rustylr_location0,
        )?;
        let mut __token1 = __rustylr_data_2;
        debug_assert!(__push_data);
        let __res = {
            __token0.push(__token1);
            __token0
        };
        *__data_stack.last_mut().unwrap() = Self::__variant28(__res);
        Ok(())
    }
    ///(comma, dotdotdot) -> comma dotdotdot
    #[inline]
    fn reduce__Group52_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.truncate(__location_stack.len() - 2);
        }
        let mut __token1 = Self::__take__terminals::<false>(__data_stack);
        debug_assert!(__push_data);
        let __res = __token1;
        *__data_stack.last_mut().unwrap() = Self::__terminals(__res);
        Ok(())
    }
    ///(comma, dotdotdot)? -> (comma, dotdotdot)
    #[inline]
    fn reduce___Group52Question53_0(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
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
        if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
            __location_stack.pop();
        }
        let mut A = Self::__take__terminals::<true>(__data_stack);
        debug_assert!(__push_data);
        let __res = Some(A);
        *__data_stack.last_mut().unwrap() = Self::__variant25(__res);
        Ok(())
    }
    ///(comma, dotdotdot)? ->
    #[inline]
    fn reduce___Group52Question53_1(
        __data_stack: &mut Vec<Self>,
        __location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        __push_data: bool,
        lookahead: &::rusty_lr::TerminalSymbol<Token>,
        data: &mut (),
        __rustylr_location0: &mut ::rusty_lr::DefaultLocation,
    ) -> Result<(), LuaParseError> {
        #[cfg(debug_assertions)] {}
        debug_assert!(__push_data);
        let __res = None;
        __data_stack.push(Self::__variant25(__res));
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
    const ELIDE_NOOP_LOCATION_STACK: bool = <::rusty_lr::DefaultLocation as ::rusty_lr::Location>::IS_NOOP;
    fn new_empty() -> Self {
        Self::Empty
    }
    fn new_terminal(term: Self::Term) -> Self {
        Self::__terminals(term)
    }
    #[inline]
    fn reduce_action(
        data_stack: &mut Vec<Self>,
        location_stack: &mut Vec<::rusty_lr::DefaultLocation>,
        push_data: bool,
        rule_index: usize,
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
                    lookahead,
                    user_data,
                    location0,
                )
            }
            27usize => {
                Self::reduce_Args_0(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            28usize => {
                Self::reduce_Args_1(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            29usize => {
                Self::reduce_Args_2(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            30usize => {
                Self::reduce_AttName_0(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            31usize => {
                Self::reduce_Attrib_0(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            32usize => {
                Self::reduce_Exp_0(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            33usize => {
                Self::reduce_Exp_1(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            34usize => {
                Self::reduce_Exp_2(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            35usize => {
                Self::reduce_Exp_3(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            36usize => {
                Self::reduce_Exp_4(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            37usize => {
                Self::reduce_Exp_5(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            39usize => {
                Self::reduce_Exp_7(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            40usize => {
                Self::reduce_Exp_8(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            41usize => {
                Self::reduce_Exp_9(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            42usize => {
                Self::reduce_Exp_10(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            43usize => {
                Self::reduce_Exp_11(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            44usize => {
                Self::reduce_Exp_12(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            45usize => {
                Self::reduce_Exp_13(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            46usize => {
                Self::reduce_Exp_14(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            47usize => {
                Self::reduce_Exp_15(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            48usize => {
                Self::reduce_Exp_16(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            49usize => {
                Self::reduce_Exp_17(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            50usize => {
                Self::reduce_Exp_18(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            51usize => {
                Self::reduce_Exp_19(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            52usize => {
                Self::reduce_Exp_20(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            53usize => {
                Self::reduce_Exp_21(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            54usize => {
                Self::reduce_Exp_22(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            55usize => {
                Self::reduce_Exp_23(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            56usize => {
                Self::reduce_Exp_24(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            57usize => {
                Self::reduce_Exp_25(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            58usize => {
                Self::reduce_Exp_26(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            59usize => {
                Self::reduce_Exp_27(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            60usize => {
                Self::reduce_Exp_28(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            61usize => {
                Self::reduce_Exp_29(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            62usize => {
                Self::reduce_Exp_30(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            63usize => {
                Self::reduce_Exp_31(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            64usize => {
                Self::reduce_Exp_32(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            65usize => {
                Self::reduce_Exp_33(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            66usize => {
                Self::reduce_TableConstructor_0(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            67usize => {
                Self::reduce_Fields_0(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            68usize => {
                Self::reduce_Fields_1(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            69usize => {
                Self::reduce_Field_0(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            70usize => {
                Self::reduce_Field_1(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            71usize => {
                Self::reduce_Field_2(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            72usize => {
                Self::reduce_FuncBody_0(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            73usize => {
                Self::reduce_FuncName_0(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            74usize => {
                Self::reduce_ParList_0(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            75usize => {
                Self::reduce_ParList_1(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            76usize => {
                Self::reduce__StatementPlusInner21_0(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            77usize => {
                Self::reduce__StatementPlusInner21_1(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            79usize => {
                Self::reduce__StatementStar22_1(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            80usize => {
                Self::reduce__ReturnStatementQuestion23_0(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            81usize => {
                Self::reduce__ReturnStatementQuestion23_1(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            82usize => {
                Self::reduce__VarSepPlusInner24_0(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            83usize => {
                Self::reduce__VarSepPlusInner24_1(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            85usize => {
                Self::reduce__ElseIfPlusInner26_0(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            86usize => {
                Self::reduce__ElseIfPlusInner26_1(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            88usize => {
                Self::reduce__ElseIfStar27_1(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            89usize => {
                Self::reduce__Group28_0(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            90usize => {
                Self::reduce___Group28Question29_0(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            91usize => {
                Self::reduce___Group28Question29_1(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            92usize => {
                Self::reduce__Group30_0(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            93usize => {
                Self::reduce___Group30Question31_0(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            94usize => {
                Self::reduce___Group30Question31_1(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            95usize => {
                Self::reduce__AttNameSepPlusInner32_0(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            96usize => {
                Self::reduce__AttNameSepPlusInner32_1(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            98usize => {
                Self::reduce__Group34_0(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            99usize => {
                Self::reduce___Group34Question35_0(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            100usize => {
                Self::reduce___Group34Question35_1(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            101usize => {
                Self::reduce__ExpSepPlusInner36_0(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            102usize => {
                Self::reduce__ExpSepPlusInner36_1(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            104usize => {
                Self::reduce__ExpSepStar37_1(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            106usize => {
                Self::reduce__semicolonQuestion38_1(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            107usize => {
                Self::reduce__Group39_0(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            108usize => {
                Self::reduce___Group39Question40_0(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            109usize => {
                Self::reduce___Group39Question40_1(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            111usize => {
                Self::reduce__NameSepPlusInner42_0(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            112usize => {
                Self::reduce__NameSepPlusInner42_1(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            114usize => {
                Self::reduce__AttribQuestion44_0(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            115usize => {
                Self::reduce__AttribQuestion44_1(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            120usize => {
                Self::reduce__Group47_0(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            121usize => {
                Self::reduce___Group47Question48_0(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            122usize => {
                Self::reduce___Group47Question48_1(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            123usize => {
                Self::reduce__ParListQuestion49_0(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            124usize => {
                Self::reduce__ParListQuestion49_1(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            125usize => {
                Self::reduce__NameSepPlusInner50_0(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            126usize => {
                Self::reduce__NameSepPlusInner50_1(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            128usize => {
                Self::reduce__Group52_0(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            129usize => {
                Self::reduce___Group52Question53_0(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            130usize => {
                Self::reduce___Group52Question53_1(
                    data_stack,
                    location_stack,
                    push_data,
                    lookahead,
                    user_data,
                    location0,
                )
            }
            23usize | 38usize | 78usize | 84usize | 87usize | 97usize | 103usize
            | 110usize | 113usize | 127usize => {
                if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
                    location_stack.pop();
                }
                if !push_data {
                    *data_stack.last_mut().unwrap() = Self::Empty;
                }
                Ok(())
            }
            119usize => {
                data_stack.push(Self::Empty);
                Ok(())
            }
            118usize => {
                if !<Self as ::rusty_lr::parser::semantic_value::SemanticValue>::ELIDE_NOOP_LOCATION_STACK {
                    location_stack.pop();
                }
                *data_stack.last_mut().unwrap() = Self::Empty;
                Ok(())
            }
            _ => {
                unreachable!("Invalid Rule: {}", rule_index);
            }
        }
    }
    const HAS_LIST_FOLDS: bool = true;
    #[inline(always)]
    fn planned_list_fold(rule_index: usize) -> ::rusty_lr::parser::table::FoldAction {
        match rule_index {
            76usize => ::rusty_lr::parser::table::FoldAction::from_packed(16777292u32),
            77usize => ::rusty_lr::parser::table::FoldAction::from_packed(33554509u32),
            82usize => ::rusty_lr::parser::table::FoldAction::from_packed(16777298u32),
            83usize => ::rusty_lr::parser::table::FoldAction::from_packed(33620051u32),
            85usize => ::rusty_lr::parser::table::FoldAction::from_packed(16777301u32),
            86usize => ::rusty_lr::parser::table::FoldAction::from_packed(33554518u32),
            95usize => ::rusty_lr::parser::table::FoldAction::from_packed(16777311u32),
            96usize => ::rusty_lr::parser::table::FoldAction::from_packed(33620064u32),
            101usize => ::rusty_lr::parser::table::FoldAction::from_packed(16777317u32),
            102usize => ::rusty_lr::parser::table::FoldAction::from_packed(33620070u32),
            _ => ::rusty_lr::parser::table::FoldAction::None,
        }
    }
    #[inline]
    fn fold_init(data_stack: &mut Vec<Self>, rule_index: usize) {
        match rule_index {
            76usize => {
                let slot = data_stack.last_mut().unwrap();
                let __elem = match ::std::mem::replace(slot, Self::Empty) {
                    Self::__variant3(val) => val,
                    _ => unreachable!(),
                };
                let __res = {
                    let __first = __elem;
                    let mut __items = ::std::vec::Vec::new();
                    __items.push(__first);
                    __items
                };
                *slot = Self::__variant17(__res);
            }
            82usize => {
                let slot = data_stack.last_mut().unwrap();
                let __elem = match ::std::mem::replace(slot, Self::Empty) {
                    Self::__variant6(val) => val,
                    _ => unreachable!(),
                };
                let __res = {
                    let __first = __elem;
                    let mut __items = ::std::vec::Vec::new();
                    __items.push(__first);
                    __items
                };
                *slot = Self::__variant19(__res);
            }
            85usize => {
                let slot = data_stack.last_mut().unwrap();
                let __elem = match ::std::mem::replace(slot, Self::Empty) {
                    Self::__variant4(val) => val,
                    _ => unreachable!(),
                };
                let __res = {
                    let __first = __elem;
                    let mut __items = ::std::vec::Vec::new();
                    __items.push(__first);
                    __items
                };
                *slot = Self::__variant20(__res);
            }
            95usize => {
                let slot = data_stack.last_mut().unwrap();
                let __elem = match ::std::mem::replace(slot, Self::Empty) {
                    Self::__variant9(val) => val,
                    _ => unreachable!(),
                };
                let __res = {
                    let __first = __elem;
                    let mut __items = ::std::vec::Vec::new();
                    __items.push(__first);
                    __items
                };
                *slot = Self::__variant23(__res);
            }
            101usize => {
                let slot = data_stack.last_mut().unwrap();
                let __elem = match ::std::mem::replace(slot, Self::Empty) {
                    Self::__variant6(val) => val,
                    _ => unreachable!(),
                };
                let __res = {
                    let __first = __elem;
                    let mut __items = ::std::vec::Vec::new();
                    __items.push(__first);
                    __items
                };
                *slot = Self::__variant19(__res);
            }
            105usize => {
                let slot = data_stack.last_mut().unwrap();
                let __elem = match ::std::mem::replace(slot, Self::Empty) {
                    Self::__terminals(val) => val,
                    _ => unreachable!(),
                };
                let __res = Some(__elem);
                *slot = Self::__variant25(__res);
            }
            _ => unreachable!("Invalid fold_init rule: {}", rule_index),
        }
    }
    #[inline]
    fn fold_append(data_stack: &mut Vec<Self>, rule_index: usize, pop_extra: usize) {
        match rule_index {
            77usize => {
                let __elem = match data_stack.pop().unwrap() {
                    Self::__variant3(val) => val,
                    _ => unreachable!(),
                };
                if pop_extra > 0 {
                    let new_len = data_stack.len() - pop_extra;
                    data_stack.truncate(new_len);
                }
                match data_stack.last_mut().unwrap() {
                    Self::__variant17(__vec) => __vec.push(__elem),
                    _ => unreachable!(),
                }
            }
            83usize => {
                let __elem = match data_stack.pop().unwrap() {
                    Self::__variant6(val) => val,
                    _ => unreachable!(),
                };
                if pop_extra > 0 {
                    let new_len = data_stack.len() - pop_extra;
                    data_stack.truncate(new_len);
                }
                match data_stack.last_mut().unwrap() {
                    Self::__variant19(__vec) => __vec.push(__elem),
                    _ => unreachable!(),
                }
            }
            86usize => {
                let __elem = match data_stack.pop().unwrap() {
                    Self::__variant4(val) => val,
                    _ => unreachable!(),
                };
                if pop_extra > 0 {
                    let new_len = data_stack.len() - pop_extra;
                    data_stack.truncate(new_len);
                }
                match data_stack.last_mut().unwrap() {
                    Self::__variant20(__vec) => __vec.push(__elem),
                    _ => unreachable!(),
                }
            }
            96usize => {
                let __elem = match data_stack.pop().unwrap() {
                    Self::__variant9(val) => val,
                    _ => unreachable!(),
                };
                if pop_extra > 0 {
                    let new_len = data_stack.len() - pop_extra;
                    data_stack.truncate(new_len);
                }
                match data_stack.last_mut().unwrap() {
                    Self::__variant23(__vec) => __vec.push(__elem),
                    _ => unreachable!(),
                }
            }
            102usize => {
                let __elem = match data_stack.pop().unwrap() {
                    Self::__variant6(val) => val,
                    _ => unreachable!(),
                };
                if pop_extra > 0 {
                    let new_len = data_stack.len() - pop_extra;
                    data_stack.truncate(new_len);
                }
                match data_stack.last_mut().unwrap() {
                    Self::__variant19(__vec) => __vec.push(__elem),
                    _ => unreachable!(),
                }
            }
            _ => unreachable!("Invalid fold_append rule: {}", rule_index),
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
impl Parser {
    const __ROWS: ::rusty_lr::parser::table::SerializedRows = ::rusty_lr::parser::table::SerializedRows {
        rule_names: &[
            0, 0, 1, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 3, 4, 5, 5, 5, 6, 6, 6,
            7, 8, 8, 8, 9, 10, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11,
            11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11,
            11, 12, 13, 13, 14, 14, 14, 15, 16, 17, 17, 18, 18, 19, 19, 20, 20, 21, 21,
            22, 23, 23, 24, 24, 25, 26, 26, 27, 28, 28, 29, 29, 30, 31, 32, 32, 33, 33,
            34, 34, 35, 35, 36, 37, 37, 38, 39, 39, 40, 41, 41, 42, 42, 43, 43, 44, 45,
            45, 46, 46, 47, 47, 48, 49, 50, 50, 51,
        ],
        rule_lengths: &[
            1, 1, 2, 1, 3, 1, 3, 1, 2, 3, 5, 4, 7, 10, 7, 3, 4, 3, 4, 3, 1, 4, 3, 1, 1,
            3, 3, 3, 1, 1, 2, 3, 1, 1, 1, 1, 1, 2, 1, 1, 2, 2, 2, 2, 2, 3, 3, 3, 3, 3, 3,
            3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 1, 3, 5, 3, 1, 5, 2, 2, 1, 1,
            2, 1, 0, 1, 0, 1, 3, 1, 1, 2, 1, 0, 2, 1, 0, 2, 1, 0, 1, 3, 1, 2, 1, 0, 1, 3,
            1, 0, 1, 0, 2, 1, 0, 1, 1, 3, 1, 1, 0, 1, 1, 1, 0, 2, 1, 0, 1, 0, 1, 3, 1, 2,
            1, 0, 3,
        ],
        shift_term_data: &[
            2147516476, 2147549184, 2147581953, 2147614722, 2147647491, 2147680260,
            2147713029, 2147745798, 2147778571, 2147811341, 360473, 2147876891,
            2150137887, 2150203424, 2147975205, 2150236199, 2150268968, 2150301740,
            2154725421, 2150498350, 2150563887, 2151219249, 2148499506, 2151710772,
            2151743544, 2147549184, 2147581953, 2147614722, 2147647491, 2147680260,
            2147713029, 2147745798, 2147778571, 2147811341, 360473, 2147876891,
            2147975205, 2148007981, 2148499506, 2147549184, 2147581953, 2147614722,
            2147647491, 2147680260, 2147713029, 2147745798, 2147778571, 2147811341,
            360473, 2147876891, 2147975205, 2148007981, 2148499506, 2147549184,
            2147581953, 2147614722, 2147647491, 2147680260, 2147713029, 2147745798,
            2147778571, 2147811341, 360473, 2147876891, 2147975205, 2148007981,
            2148499506, 2147549184, 2147581953, 2147614722, 2147647491, 2147680260,
            2147713029, 2147745798, 2147778571, 2147811341, 360473, 2147876891,
            2147975205, 2148007981, 2148499506, 2147549184, 2147581953, 2147614722,
            2147647491, 2147680260, 2147713029, 2147745798, 2147778571, 2147811341,
            360473, 2147876891, 2147975205, 2148007981, 2148499506, 2147909632,
            2147581953, 2147614722, 2147647491, 2147680260, 2147713029, 2147745798,
            2147778571, 2147811341, 360473, 2147876891, 2150105117, 2147975205,
            2148007981, 2148499506, 458776, 2147549184, 2147581953, 2147614722,
            2147647491, 2147680260, 2147713029, 2147745798, 2147778571, 2147811341,
            360473, 2147876891, 2147975205, 2148007981, 2148499506, 2148040729,
            2148073472, 2148106277, 720930, 2148237312, 819234, 2148335653, 983066,
            2147549184, 360473, 2150137887, 2150203424, 2150236199, 2150268968,
            2150301740, 2150400045, 2150498350, 2150563887, 2151219249, 2151710772,
            2151743544, 2147549184, 2147581953, 2147614722, 2147647491, 2147680260,
            2147713029, 2147745798, 2147778571, 2147811341, 360473, 2147876891,
            2147975205, 2148007981, 2148499506, 1081373, 3178529, 3244067, 2147549184,
            2147581953, 2147614722, 2147647491, 2147680260, 2147713029, 2147745798,
            2147778571, 2147811341, 360473, 2147876891, 2147975205, 2148007981,
            2148499506, 2148663301, 2149089286, 2148728839, 2148892680, 2148958217,
            2148794378, 2149154828, 2149416973, 2149482510, 2149220367, 2149351440,
            2149023761, 2149548050, 2149613587, 2149679124, 2149744661, 2149810198,
            2149875735, 2457626, 2149285924, 2149974054, 2150039603, 2147549184,
            2147581953, 2147614722, 2147647491, 2147680260, 2147713029, 2147745798,
            2147778571, 2147811341, 360473, 2147876891, 2147975205, 2148007981,
            2148499506, 2148728839, 2148892680, 2148958217, 2148794378, 2149023761,
            2147549184, 2147581953, 2147614722, 2147647491, 2147680260, 2147713029,
            2147745798, 2147778571, 2147811341, 360473, 2147876891, 2147975205,
            2148007981, 2148499506, 2148794378, 2147549184, 2147581953, 2147614722,
            2147647491, 2147680260, 2147713029, 2147745798, 2147778571, 2147811341,
            360473, 2147876891, 2147975205, 2148007981, 2148499506, 2148794378,
            2147549184, 2147581953, 2147614722, 2147647491, 2147680260, 2147713029,
            2147745798, 2147778571, 2147811341, 360473, 2147876891, 2147975205,
            2148007981, 2148499506, 2148794378, 2147549184, 2147581953, 2147614722,
            2147647491, 2147680260, 2147713029, 2147745798, 2147778571, 2147811341,
            360473, 2147876891, 2147975205, 2148007981, 2148499506, 2148794378,
            2147549184, 2147581953, 2147614722, 2147647491, 2147680260, 2147713029,
            2147745798, 2147778571, 2147811341, 360473, 2147876891, 2147975205,
            2148007981, 2148499506, 2148794378, 2147549184, 2147581953, 2147614722,
            2147647491, 2147680260, 2147713029, 2147745798, 2147778571, 2147811341,
            360473, 2147876891, 2147975205, 2148007981, 2148499506, 2148728839,
            2148892680, 2148958217, 2148794378, 2149023761, 2147549184, 2147581953,
            2147614722, 2147647491, 2147680260, 2147713029, 2147745798, 2147778571,
            2147811341, 360473, 2147876891, 2147975205, 2148007981, 2148499506,
            2148663301, 2149089286, 2148728839, 2148892680, 2148958217, 2148794378,
            2149220367, 2149351440, 2149023761, 2149285924, 2147549184, 2147581953,
            2147614722, 2147647491, 2147680260, 2147713029, 2147745798, 2147778571,
            2147811341, 360473, 2147876891, 2147975205, 2148007981, 2148499506,
            2148663301, 2149089286, 2148728839, 2148892680, 2148958217, 2148794378,
            2149023761, 2149285924, 2147549184, 2147581953, 2147614722, 2147647491,
            2147680260, 2147713029, 2147745798, 2147778571, 2147811341, 360473,
            2147876891, 2147975205, 2148007981, 2148499506, 2148663301, 2149089286,
            2148728839, 2148892680, 2148958217, 2148794378, 2149023761, 2149285924,
            2147549184, 2147581953, 2147614722, 2147647491, 2147680260, 2147713029,
            2147745798, 2147778571, 2147811341, 360473, 2147876891, 2147975205,
            2148007981, 2148499506, 2148663301, 2149089286, 2148728839, 2148892680,
            2148958217, 2148794378, 2149023761, 2149285924, 2147549184, 2147581953,
            2147614722, 2147647491, 2147680260, 2147713029, 2147745798, 2147778571,
            2147811341, 360473, 2147876891, 2147975205, 2148007981, 2148499506,
            2148663301, 2149089286, 2148728839, 2148892680, 2148958217, 2148794378,
            2149154828, 2149220367, 2149351440, 2149023761, 2149285924, 2147549184,
            2147581953, 2147614722, 2147647491, 2147680260, 2147713029, 2147745798,
            2147778571, 2147811341, 360473, 2147876891, 2147975205, 2148007981,
            2148499506, 2148663301, 2149089286, 2148728839, 2148892680, 2148958217,
            2148794378, 2149154828, 2149416973, 2149220367, 2149351440, 2149023761,
            2149285924, 2147549184, 2147581953, 2147614722, 2147647491, 2147680260,
            2147713029, 2147745798, 2147778571, 2147811341, 360473, 2147876891,
            2147975205, 2148007981, 2148499506, 2148663301, 2149089286, 2148728839,
            2148892680, 2148958217, 2148794378, 2149154828, 2149416973, 2149482510,
            2149220367, 2149351440, 2149023761, 2149285924, 2147549184, 2147581953,
            2147614722, 2147647491, 2147680260, 2147713029, 2147745798, 2147778571,
            2147811341, 360473, 2147876891, 2147975205, 2148007981, 2148499506,
            2148663301, 2149089286, 2148728839, 2148892680, 2148958217, 2148794378,
            2149154828, 2149416973, 2149482510, 2149220367, 2149351440, 2149023761,
            2149285924, 2147549184, 2147581953, 2147614722, 2147647491, 2147680260,
            2147713029, 2147745798, 2147778571, 2147811341, 360473, 2147876891,
            2147975205, 2148007981, 2148499506, 2148663301, 2149089286, 2148728839,
            2148892680, 2148958217, 2148794378, 2149154828, 2149416973, 2149482510,
            2149220367, 2149351440, 2149023761, 2149285924, 2147549184, 2147581953,
            2147614722, 2147647491, 2147680260, 2147713029, 2147745798, 2147778571,
            2147811341, 360473, 2147876891, 2147975205, 2148007981, 2148499506,
            2148663301, 2149089286, 2148728839, 2148892680, 2148958217, 2148794378,
            2149154828, 2149416973, 2149482510, 2149220367, 2149351440, 2149023761,
            2149285924, 2147549184, 2147581953, 2147614722, 2147647491, 2147680260,
            2147713029, 2147745798, 2147778571, 2147811341, 360473, 2147876891,
            2147975205, 2148007981, 2148499506, 2148663301, 2149089286, 2148728839,
            2148892680, 2148958217, 2148794378, 2149154828, 2149416973, 2149482510,
            2149220367, 2149351440, 2149023761, 2149285924, 2147549184, 2147581953,
            2147614722, 2147647491, 2147680260, 2147713029, 2147745798, 2147778571,
            2147811341, 360473, 2147876891, 2147975205, 2148007981, 2148499506,
            2148663301, 2149089286, 2148728839, 2148892680, 2148958217, 2148794378,
            2149154828, 2149416973, 2149482510, 2149220367, 2149351440, 2149023761,
            2149285924, 2147549184, 2147581953, 2147614722, 2147647491, 2147680260,
            2147713029, 2147745798, 2147778571, 2147811341, 360473, 2147876891,
            2147975205, 2148007981, 2148499506, 2148663301, 2149089286, 2148728839,
            2148892680, 2148958217, 2148794378, 2149154828, 2149416973, 2149482510,
            2149220367, 2149351440, 2149023761, 2149548050, 2149613587, 2149679124,
            2149744661, 2149810198, 2149875735, 2149285924, 2147549184, 2147581953,
            2147614722, 2147647491, 2147680260, 2147713029, 2147745798, 2147778571,
            2147811341, 360473, 2147876891, 2147975205, 2148007981, 2148499506,
            2148663301, 2149089286, 2148728839, 2148892680, 2148958217, 2148794378,
            2149154828, 2149416973, 2149482510, 2149220367, 2149351440, 2149023761,
            2149548050, 2149613587, 2149679124, 2149744661, 2149810198, 2149875735,
            2149285924, 2149974054, 2147549184, 2147581953, 2147614722, 2147647491,
            2147680260, 2147713029, 2147745798, 2147778571, 2147811341, 360473,
            2147876891, 2147975205, 2148007981, 2148499506, 2147549184, 360473,
            2150137887, 2150203424, 2150236199, 2150268968, 2150301740, 2150400045,
            2150498350, 2150563887, 2151219249, 2151710772, 2151743544, 2150334464,
            2883608, 2147549184, 2147581953, 2147614722, 2147647491, 2147680260,
            2147713029, 2147745798, 2147778571, 2147811341, 360473, 2147876891,
            2147975205, 2148007981, 2148499506, 2150432768, 2148040729, 2150531072,
            2147549184, 2147581953, 2147614722, 2147647491, 2147680260, 2147713029,
            2147745798, 2147778571, 2147811341, 360473, 2147876891, 2147975205,
            2148007981, 2148499506, 2148663301, 2149089286, 2148728839, 2148892680,
            2148958217, 2148794378, 2149154828, 2149416973, 2149482510, 2149220367,
            2149351440, 2149023761, 2149548050, 2149613587, 2149679124, 2149744661,
            2149810198, 2149875735, 2150629406, 2149285924, 2149974054, 2150039603,
            2150694912, 2150760448, 2150858753, 2150891545, 2147876891, 2147549184,
            2147581953, 2147614722, 2147647491, 2147680260, 2147713029, 2147745798,
            2147778571, 2147811341, 360473, 2147876891, 2147975205, 2148007981,
            2148499506, 2148663301, 2149089286, 2148728839, 2148892680, 2148958217,
            2148794378, 2149154828, 2149416973, 2149482510, 2149220367, 2149351440,
            2149023761, 2149548050, 2149613587, 2149679124, 2149744661, 2149810198,
            2149875735, 2149285924, 2149974054, 2150039603, 3506208, 3506210, 2147909632,
            2147581953, 2147614722, 2147647491, 2147680260, 2147713029, 2147745798,
            2147778571, 2147811341, 360473, 2147876891, 2150105117, 2147975205,
            2148007981, 2148499506, 2151186460, 2151251968, 3932205, 3801110, 2151448576,
            2148040729, 4096034, 2151251968, 4194328, 2147549184, 2147581953, 2147614722,
            2147647491, 2147680260, 2147713029, 2147745798, 2147778571, 2147811341,
            360473, 2147876891, 2147975205, 2148007981, 2148499506, 2147549184, 360473,
            2150137887, 2150203424, 2150236199, 2150268968, 2150301740, 2150400045,
            2150498350, 2150563887, 2151219249, 2151710772, 2151743544, 2147549184,
            2147581953, 2147614722, 2147647491, 2147680260, 2147713029, 2147745798,
            2147778571, 2147811341, 360473, 2147876891, 2147975205, 2148007981,
            2148499506, 2151809067, 1081373, 3178529, 3244067, 2148663301, 2149089286,
            2148728839, 2148892680, 2148958217, 2148794378, 2149154828, 2149416973,
            2149482510, 2149220367, 2149351440, 2149023761, 2149548050, 2149613587,
            2149679124, 2149744661, 2149810198, 2149875735, 2149285924, 2149974054,
            2150039603, 4522018, 2147549184, 2147581953, 2147614722, 2147647491,
            2147680260, 2147713029, 2147745798, 2147778571, 2147811341, 360473,
            2147876891, 2147975205, 2148007981, 2148499506, 2148663301, 2149089286,
            2148728839, 2148892680, 2148958217, 2148794378, 2149154828, 2149416973,
            2149482510, 2149220367, 2149351440, 2149023761, 2149548050, 2149613587,
            2149679124, 2149744661, 2149810198, 2149875735, 2149285924, 2149974054,
            2150039603, 2152103962, 2147549184, 360473, 2150137887, 2150203424,
            2150236199, 2150268968, 2150301740, 2150400045, 2150498350, 2150563887,
            2151219249, 2151710772, 2151743544, 4882466, 2147549184, 360473, 2152464408,
            2147549184, 2147581953, 2147614722, 2147647491, 2147680260, 2147713029,
            2147745798, 2147778571, 2147811341, 360473, 2147876891, 2147975205,
            2148007981, 2148499506, 4522018, 2152595509, 2147549184, 2147581953,
            2147614722, 2147647491, 2147680260, 2147713029, 2147745798, 2147778571,
            2147811341, 360473, 2147876891, 2147975205, 2148007981, 2148499506,
            2152824864, 2148663301, 2149089286, 2148728839, 2148892680, 2148958217,
            2148794378, 2149154828, 2149416973, 2149482510, 2149220367, 2149351440,
            2149023761, 2149548050, 2149613587, 2149679124, 2149744661, 2149810198,
            2149875735, 2149285924, 2149974054, 5472296, 2150039603, 2147549184, 360473,
            2150137887, 2150203424, 2150236199, 2150268968, 2150301740, 2150400045,
            2150498350, 2150563887, 2151219249, 2151710772, 2151743544, 2153021483,
            2153087019, 2148663301, 2149089286, 2148728839, 2148892680, 2148958217,
            2148794378, 2149154828, 2149416973, 2149482510, 2149220367, 2149351440,
            2149023761, 2149548050, 2149613587, 2149679124, 2149744661, 2149810198,
            2149875735, 5668898, 2149285924, 2149974054, 2150039603, 2147549184,
            2147581953, 2147614722, 2147647491, 2147680260, 2147713029, 2147745798,
            2147778571, 2147811341, 360473, 2147876891, 2147975205, 2148007981,
            2148499506, 2148663301, 2149089286, 2148728839, 2148892680, 2148958217,
            2148794378, 2149154828, 2149416973, 2149482510, 2149220367, 2149351440,
            2149023761, 2149548050, 2149613587, 2149679124, 2149744661, 2149810198,
            2149875735, 5734434, 2149285924, 2149974054, 2150039603, 2147549184,
            2147581953, 2147614722, 2147647491, 2147680260, 2147713029, 2147745798,
            2147778571, 2147811341, 360473, 2147876891, 2147975205, 2148007981,
            2148499506, 2148663301, 2149089286, 2148728839, 2148892680, 2148958217,
            2148794378, 2149154828, 2149416973, 2149482510, 2149220367, 2149351440,
            2149023761, 2149548050, 2149613587, 2149679124, 2149744661, 2149810198,
            2149875735, 2149285924, 2149974054, 2150039603, 5865512, 2147549184, 360473,
            2150137887, 2150203424, 2150236199, 2150268968, 2150301740, 2150400045,
            2150498350, 2150563887, 2151219249, 2151710772, 2151743544, 2153414699,
            5996592, 2147549184, 2147581953, 2147614722, 2147647491, 2147680260,
            2147713029, 2147745798, 2147778571, 2147811341, 360473, 2147876891,
            2147975205, 2148007981, 2148499506, 6062120, 2147549184, 360473, 2150137887,
            2150203424, 2150236199, 2150268968, 2150301740, 2150400045, 2150498350,
            2150563887, 2151219249, 2151710772, 2151743544, 2153611307, 6225955,
            2153742336, 3178529, 2148663301, 2149089286, 2148728839, 2148892680,
            2148958217, 2148794378, 2149154828, 2149416973, 2149482510, 2149220367,
            2149351440, 2149023761, 2149548050, 2149613587, 2149679124, 2149744661,
            2149810198, 2149875735, 2149285924, 2149974054, 2150039603, 6389814,
            2147549184, 360473, 2150137887, 2150203424, 2150236199, 2150268968,
            2150301740, 2150400045, 2150498350, 2150563887, 2151219249, 2151710772,
            2151743544, 6553655, 2147549184, 2147581953, 2147614722, 2147647491,
            2147680260, 2147713029, 2147745798, 2147778571, 2147811341, 360473,
            2147876891, 2147975205, 2148007981, 2148499506, 2148663301, 2149089286,
            2148728839, 2148892680, 2148958217, 2148794378, 2149154828, 2149416973,
            2149482510, 2149220367, 2149351440, 2149023761, 2149548050, 2149613587,
            2149679124, 2149744661, 2149810198, 2149875735, 2149285924, 2149974054,
            2150039603, 2154135594, 2147549184, 2147581953, 2147614722, 2147647491,
            2147680260, 2147713029, 2147745798, 2147778571, 2147811341, 360473,
            2147876891, 2147975205, 2148007981, 2148499506, 2148663301, 2149089286,
            2148728839, 2148892680, 2148958217, 2148794378, 2149154828, 2149416973,
            2149482510, 2149220367, 2149351440, 2149023761, 2149548050, 2149613587,
            2149679124, 2149744661, 2149810198, 2149875735, 2149285924, 2149974054,
            2150039603, 2154201142, 2147549184, 360473, 2150137887, 2150203424,
            2150236199, 2150268968, 2150301740, 2150400045, 2150498350, 2150563887,
            2151219249, 2151710772, 2151743544, 2154135594, 6914089, 2147549184, 360473,
            2150137887, 2150203424, 2150236199, 2150268968, 2150301740, 2150400045,
            2150498350, 2150563887, 2151219249, 2151710772, 2151743544, 2154528811,
            2148663301, 2149089286, 2148728839, 2148892680, 2148958217, 2148794378,
            2149154828, 2149416973, 2149482510, 2149220367, 2149351440, 2149023761,
            2149548050, 2149613587, 2149679124, 2149744661, 2149810198, 2149875735,
            7110686, 2149285924, 2149974054, 2150039603, 7143448, 2147549184, 2147581953,
            2147614722, 2147647491, 2147680260, 2147713029, 2147745798, 2147778571,
            2147811341, 360473, 2147876891, 2147975205, 2148007981, 2148499506,
            2148663301, 2149089286, 2148728839, 2148892680, 2148958217, 2148794378,
            2149154828, 2149416973, 2149482510, 2149220367, 2149351440, 2149023761,
            2149548050, 2149613587, 2149679124, 2149744661, 2149810198, 2149875735,
            2149285924, 2149974054, 2150039603, 2148663301, 2149089286, 2148728839,
            2148892680, 2148958217, 2148794378, 2149154828, 2149416973, 2149482510,
            2149220367, 2149351440, 2149023761, 2149548050, 2149613587, 2149679124,
            2149744661, 2149810198, 2149875735, 2149285924, 2149974054, 2150039603,
            2150432768, 2148040729, 2154790971,
        ],
        shift_term_offsets: &[
            0, 1, 25, 25, 25, 25, 25, 25, 39, 53, 67, 81, 95, 110, 111, 125, 125, 126,
            128, 128, 128, 128, 129, 130, 130, 131, 132, 132, 132, 132, 133, 146, 160,
            163, 177, 177, 199, 213, 218, 232, 233, 247, 248, 248, 262, 263, 277, 278,
            292, 293, 307, 312, 326, 336, 350, 358, 372, 380, 394, 402, 416, 427, 441,
            453, 467, 480, 494, 507, 521, 534, 548, 561, 575, 588, 602, 615, 615, 629,
            648, 662, 682, 696, 696, 696, 696, 696, 709, 710, 711, 725, 726, 726, 727,
            728, 728, 742, 764, 764, 765, 765, 766, 766, 766, 769, 769, 783, 804, 806,
            821, 821, 821, 821, 821, 822, 822, 824, 825, 825, 825, 825, 825, 826, 827,
            827, 827, 828, 829, 829, 830, 844, 857, 871, 872, 872, 872, 872, 875, 896,
            897, 911, 932, 933, 933, 933, 933, 933, 933, 946, 946, 947, 949, 949, 950,
            964, 965, 965, 966, 980, 980, 980, 980, 980, 980, 981, 981, 981, 981, 1003,
            1016, 1017, 1017, 1018, 1018, 1040, 1054, 1076, 1090, 1111, 1111, 1112, 1125,
            1126, 1126, 1127, 1141, 1142, 1155, 1156, 1156, 1156, 1157, 1158, 1158, 1159,
            1159, 1181, 1194, 1194, 1194, 1194, 1195, 1209, 1230, 1231, 1245, 1267, 1280,
            1280, 1280, 1281, 1281, 1282, 1295, 1295, 1295, 1296, 1296, 1318, 1319, 1333,
            1354, 1375, 1377, 1378, 1378, 1378, 1378,
        ],
        shift_term_folds: &[980, 16777321],
        shift_nonterm_data: &[
            2154758144, 2154823681, 2151841794, 2151874565, 2148532230, 2152235015,
            2151940107, 2148859916, 2152267794, 2152562707, 2152333333, 2152431638,
            2152497185, 2154856486, 2148532229, 2148532230, 2148597767, 2152759307,
            2148859916, 2148532229, 2148532230, 2148597767, 2152726539, 2148859916,
            2148532229, 2148532230, 2148597767, 2152693771, 2148859916, 2148532229,
            2148532230, 2148597767, 2152661003, 2148859916, 2148532229, 2148532230,
            2148597767, 2148630539, 2148859916, 2148532229, 2148532230, 2148597767,
            2150924299, 2148859916, 2150957069, 2151088142, 2151120940, 2151153709,
            2148532229, 2148532230, 2148597767, 2154692619, 2148859916, 2152628239,
            2148139025, 2148171815, 2148270120, 2148433966, 2148368433, 2148401202,
            2151776257, 2151841794, 2151874565, 2151907334, 2152235015, 2152267794,
            2152562707, 2152333333, 2152431638, 2148532229, 2148532230, 2148597767,
            2152202251, 2148859916, 2150793252, 2150826021, 2148532229, 2148532230,
            2148597767, 2150596619, 2148859916, 2148532229, 2148532230, 2148597767,
            2148696075, 2148859916, 2148532229, 2148532230, 2148597767, 2148761611,
            2148859916, 2148532229, 2148532230, 2148597767, 2148827147, 2148859916,
            2148532229, 2148532230, 2148597767, 2148925451, 2148859916, 2148532229,
            2148532230, 2148597767, 2148990987, 2148859916, 2148532229, 2148532230,
            2148597767, 2149056523, 2148859916, 2148532229, 2148532230, 2148597767,
            2149122059, 2148859916, 2148532229, 2148532230, 2148597767, 2149187595,
            2148859916, 2148532229, 2148532230, 2148597767, 2149253131, 2148859916,
            2148532229, 2148532230, 2148597767, 2149318667, 2148859916, 2148532229,
            2148532230, 2148597767, 2149384203, 2148859916, 2148532229, 2148532230,
            2148597767, 2149449739, 2148859916, 2148532229, 2148532230, 2148597767,
            2149515275, 2148859916, 2148532229, 2148532230, 2148597767, 2149580811,
            2148859916, 2148532229, 2148532230, 2148597767, 2149646347, 2148859916,
            2148532229, 2148532230, 2148597767, 2149711883, 2148859916, 2148532229,
            2148532230, 2148597767, 2149777419, 2148859916, 2148532229, 2148532230,
            2148597767, 2149842955, 2148859916, 2148532229, 2148532230, 2148597767,
            2149908491, 2148859916, 2148532229, 2148532230, 2148597767, 2150006795,
            2148859916, 2148532229, 2148532230, 2148597767, 2150072331, 2148859916,
            2148532229, 2148532230, 2148597767, 2154561547, 2148859916, 2153054209,
            2151841794, 2151874565, 2151907334, 2152235015, 2152267794, 2152562707,
            2152333333, 2152431638, 2148171815, 2153447464, 2148532229, 2148532230,
            2148597767, 2153119755, 2148859916, 2150465552, 2153676847, 2153775152,
            2153644047, 2148532229, 2148532230, 2148597767, 2153840651, 2148859916,
            2152136712, 2152169484, 2148532229, 2148532230, 2148597767, 2151940107,
            2148859916, 2151972897, 2152071202, 2150989866, 2151055403, 2148532229,
            2148532230, 2148597767, 2150924299, 2148859916, 2151022606, 2151514121,
            2151546909, 2151645214, 2151350282, 2151383081, 2151481359, 2151612425,
            2153938975, 2153971744, 2148532229, 2148532230, 2148597767, 2151940107,
            2148859916, 2152497185, 2153906214, 2154004481, 2151841794, 2151874565,
            2151907334, 2152235015, 2152267794, 2152562707, 2152333333, 2152431638,
            2148532229, 2148532230, 2148597767, 2152923147, 2148859916, 2150793252,
            2150826021, 2148532229, 2148532230, 2148597767, 2152038411, 2148859916,
            2152300546, 2151874565, 2151907334, 2152235015, 2152333333, 2152431638,
            2152398853, 2151907334, 2148597767, 2148532229, 2148532230, 2148597767,
            2151940107, 2148859916, 2152497185, 2152529958, 2152857604, 2152890388,
            2148532229, 2148532230, 2148597767, 2151940107, 2148859916, 2151972897,
            2152792098, 2152824867, 2152988673, 2151841794, 2151874565, 2151907334,
            2152235015, 2152267794, 2152562707, 2152333333, 2152431638, 2148532229,
            2148532230, 2148597767, 2153185291, 2148859916, 2153283611, 2153316380,
            2148532229, 2148532230, 2148597767, 2153250827, 2148859916, 2153381889,
            2151841794, 2151874565, 2151907334, 2152235015, 2152267794, 2152562707,
            2152333333, 2152431638, 2148532229, 2148532230, 2148597767, 2151940107,
            2148859916, 2152497185, 2153512998, 2153578497, 2151841794, 2151874565,
            2151907334, 2152235015, 2152267794, 2152562707, 2152333333, 2152431638,
            2150793252, 2153807909, 2154102785, 2151841794, 2151874565, 2151907334,
            2152235015, 2152267794, 2152562707, 2152333333, 2152431638, 2148532229,
            2148532230, 2148597767, 2154070027, 2148859916, 2154266627, 2154299415,
            2154364952, 2148532229, 2148532230, 2148597767, 2154168331, 2148859916,
            2154233857, 2151841794, 2151874565, 2151907334, 2152235015, 2152267794,
            2152562707, 2152333333, 2152431638, 2154332163, 2154463257, 2154496026,
            2154430465, 2151841794, 2151874565, 2151907334, 2152235015, 2152267794,
            2152562707, 2152333333, 2152431638, 2148532229, 2148532230, 2148597767,
            2154659851, 2148859916, 2152628239, 2150465552, 2153676847, 2153775152,
        ],
        shift_nonterm_offsets: &[
            0, 0, 14, 14, 14, 14, 14, 14, 19, 24, 29, 34, 39, 48, 48, 53, 53, 54, 58, 58,
            58, 58, 58, 58, 58, 60, 60, 60, 60, 60, 60, 69, 74, 76, 81, 81, 81, 86, 86,
            91, 91, 96, 96, 96, 101, 101, 106, 106, 111, 111, 116, 116, 121, 121, 126,
            126, 131, 131, 136, 136, 141, 141, 146, 146, 151, 151, 156, 156, 161, 161,
            166, 166, 171, 171, 176, 176, 176, 181, 181, 186, 186, 191, 191, 191, 191,
            191, 200, 202, 202, 207, 210, 210, 211, 211, 211, 216, 216, 216, 216, 216,
            216, 216, 216, 218, 218, 225, 225, 227, 233, 233, 233, 233, 233, 233, 233,
            236, 238, 238, 238, 238, 238, 238, 239, 239, 239, 239, 240, 240, 242, 249,
            258, 263, 263, 263, 263, 263, 265, 265, 265, 270, 270, 270, 270, 270, 270,
            270, 270, 276, 276, 276, 279, 279, 279, 286, 286, 286, 288, 295, 295, 295,
            295, 295, 295, 296, 296, 296, 296, 296, 305, 305, 305, 305, 305, 305, 310,
            312, 317, 317, 317, 317, 326, 326, 326, 326, 333, 333, 342, 342, 342, 342,
            342, 342, 342, 344, 344, 344, 353, 353, 353, 353, 353, 358, 358, 361, 366,
            366, 375, 375, 375, 376, 376, 378, 387, 387, 387, 387, 387, 387, 387, 392,
            392, 392, 396, 396, 396, 396, 396,
        ],
        reduce_data: &[
            53, 1, 79, 59, 1, 79, 0, 1, 20, 1, 1, 20, 5, 1, 20, 6, 1, 20, 7, 1, 20, 8, 1,
            20, 9, 1, 20, 10, 1, 20, 12, 1, 20, 13, 1, 20, 14, 1, 20, 15, 1, 20, 16, 1,
            20, 17, 1, 20, 18, 1, 20, 19, 1, 20, 20, 1, 20, 21, 1, 20, 22, 1, 20, 23, 1,
            20, 24, 1, 20, 25, 1, 20, 26, 1, 20, 27, 1, 20, 28, 1, 20, 29, 1, 20, 30, 1,
            20, 31, 1, 20, 32, 1, 20, 33, 1, 20, 34, 1, 20, 35, 1, 20, 36, 1, 20, 38, 1,
            20, 39, 1, 20, 40, 1, 20, 41, 1, 20, 42, 1, 20, 43, 1, 20, 44, 1, 20, 45, 1,
            20, 46, 1, 20, 47, 1, 20, 49, 1, 20, 51, 1, 20, 52, 1, 20, 53, 1, 20, 54, 1,
            20, 55, 1, 20, 56, 1, 20, 59, 1, 20, 0, 1, 34, 5, 1, 34, 6, 1, 34, 7, 1, 34,
            8, 1, 34, 9, 1, 34, 10, 1, 34, 12, 1, 34, 13, 1, 34, 14, 1, 34, 15, 1, 34,
            16, 1, 34, 17, 1, 34, 18, 1, 34, 19, 1, 34, 20, 1, 34, 21, 1, 34, 22, 1, 34,
            23, 1, 34, 25, 1, 34, 26, 1, 34, 28, 1, 34, 30, 1, 34, 31, 1, 34, 32, 1, 34,
            34, 1, 34, 36, 1, 34, 38, 1, 34, 39, 1, 34, 40, 1, 34, 41, 1, 34, 42, 1, 34,
            43, 1, 34, 44, 1, 34, 45, 1, 34, 46, 1, 34, 47, 1, 34, 49, 1, 34, 51, 1, 34,
            52, 1, 34, 53, 1, 34, 54, 1, 34, 55, 1, 34, 56, 1, 34, 59, 1, 34, 0, 1, 32,
            5, 1, 32, 6, 1, 32, 7, 1, 32, 8, 1, 32, 9, 1, 32, 10, 1, 32, 12, 1, 32, 13,
            1, 32, 14, 1, 32, 15, 1, 32, 16, 1, 32, 17, 1, 32, 18, 1, 32, 19, 1, 32, 20,
            1, 32, 21, 1, 32, 22, 1, 32, 23, 1, 32, 25, 1, 32, 26, 1, 32, 28, 1, 32, 30,
            1, 32, 31, 1, 32, 32, 1, 32, 34, 1, 32, 36, 1, 32, 38, 1, 32, 39, 1, 32, 40,
            1, 32, 41, 1, 32, 42, 1, 32, 43, 1, 32, 44, 1, 32, 45, 1, 32, 46, 1, 32, 47,
            1, 32, 49, 1, 32, 51, 1, 32, 52, 1, 32, 53, 1, 32, 54, 1, 32, 55, 1, 32, 56,
            1, 32, 59, 1, 32, 0, 1, 33, 5, 1, 33, 6, 1, 33, 7, 1, 33, 8, 1, 33, 9, 1, 33,
            10, 1, 33, 12, 1, 33, 13, 1, 33, 14, 1, 33, 15, 1, 33, 16, 1, 33, 17, 1, 33,
            18, 1, 33, 19, 1, 33, 20, 1, 33, 21, 1, 33, 22, 1, 33, 23, 1, 33, 25, 1, 33,
            26, 1, 33, 28, 1, 33, 30, 1, 33, 31, 1, 33, 32, 1, 33, 34, 1, 33, 36, 1, 33,
            38, 1, 33, 39, 1, 33, 40, 1, 33, 41, 1, 33, 42, 1, 33, 43, 1, 33, 44, 1, 33,
            45, 1, 33, 46, 1, 33, 47, 1, 33, 49, 1, 33, 51, 1, 33, 52, 1, 33, 53, 1, 33,
            54, 1, 33, 55, 1, 33, 56, 1, 33, 59, 1, 33, 0, 1, 35, 5, 1, 35, 6, 1, 35, 7,
            1, 35, 8, 1, 35, 9, 1, 35, 10, 1, 35, 12, 1, 35, 13, 1, 35, 14, 1, 35, 15, 1,
            35, 16, 1, 35, 17, 1, 35, 18, 1, 35, 19, 1, 35, 20, 1, 35, 21, 1, 35, 22, 1,
            35, 23, 1, 35, 25, 1, 35, 26, 1, 35, 28, 1, 35, 30, 1, 35, 31, 1, 35, 32, 1,
            35, 34, 1, 35, 36, 1, 35, 38, 1, 35, 39, 1, 35, 40, 1, 35, 41, 1, 35, 42, 1,
            35, 43, 1, 35, 44, 1, 35, 45, 1, 35, 46, 1, 35, 47, 1, 35, 49, 1, 35, 51, 1,
            35, 52, 1, 35, 53, 1, 35, 54, 1, 35, 55, 1, 35, 56, 1, 35, 59, 1, 35, 28, 1,
            122, 1, 1, 20, 5, 1, 20, 6, 1, 20, 7, 1, 20, 8, 1, 20, 9, 1, 20, 10, 1, 20,
            12, 1, 20, 13, 1, 20, 14, 1, 20, 15, 1, 20, 16, 1, 20, 17, 1, 20, 18, 1, 20,
            19, 1, 20, 20, 1, 20, 21, 1, 20, 22, 1, 20, 23, 1, 20, 25, 1, 20, 27, 1, 20,
            28, 1, 20, 29, 1, 20, 32, 1, 20, 33, 1, 20, 34, 1, 20, 35, 1, 20, 36, 1, 20,
            38, 1, 20, 51, 1, 20, 0, 1, 36, 5, 1, 36, 6, 1, 36, 7, 1, 36, 8, 1, 36, 9, 1,
            36, 10, 1, 36, 12, 1, 36, 13, 1, 36, 14, 1, 36, 15, 1, 36, 16, 1, 36, 17, 1,
            36, 18, 1, 36, 19, 1, 36, 20, 1, 36, 21, 1, 36, 22, 1, 36, 23, 1, 36, 25, 1,
            36, 26, 1, 36, 28, 1, 36, 30, 1, 36, 31, 1, 36, 32, 1, 36, 34, 1, 36, 36, 1,
            36, 38, 1, 36, 39, 1, 36, 40, 1, 36, 41, 1, 36, 42, 1, 36, 43, 1, 36, 44, 1,
            36, 45, 1, 36, 46, 1, 36, 47, 1, 36, 49, 1, 36, 51, 1, 36, 52, 1, 36, 53, 1,
            36, 54, 1, 36, 55, 1, 36, 56, 1, 36, 59, 1, 36, 26, 1, 124, 26, 1, 111, 34,
            1, 111, 26, 1, 75, 26, 1, 123, 26, 1, 113, 2147483682, 1, 113, 48, 1, 113,
            26, 1, 112, 34, 1, 112, 48, 1, 112, 26, 1, 130, 26, 1, 128, 26, 1, 129, 26,
            1, 74, 43, 1, 79, 53, 1, 79, 0, 1, 38, 1, 1, 109, 5, 1, 38, 6, 1, 38, 7, 1,
            38, 8, 1, 38, 9, 1, 38, 10, 1, 38, 12, 1, 38, 13, 1, 38, 14, 1, 38, 15, 1,
            38, 16, 1, 38, 17, 1, 38, 18, 1, 38, 19, 1, 38, 20, 1, 38, 21, 1, 38, 22, 1,
            38, 23, 1, 38, 25, 2, 38, 109, 26, 1, 38, 27, 1, 109, 28, 1, 38, 30, 1, 38,
            31, 1, 38, 32, 1, 38, 34, 1, 38, 36, 1, 38, 38, 1, 38, 39, 1, 38, 40, 1, 38,
            41, 1, 38, 42, 1, 38, 43, 1, 38, 44, 1, 38, 45, 1, 38, 46, 1, 38, 47, 1, 38,
            49, 1, 38, 51, 1, 38, 52, 1, 38, 53, 1, 38, 54, 1, 38, 55, 1, 38, 56, 1, 38,
            59, 1, 38, 0, 1, 24, 1, 1, 24, 5, 1, 24, 6, 1, 24, 7, 1, 24, 8, 1, 24, 9, 1,
            24, 10, 1, 24, 12, 1, 24, 13, 1, 24, 14, 1, 24, 15, 1, 24, 16, 1, 24, 17, 1,
            24, 18, 1, 24, 19, 1, 24, 20, 1, 24, 21, 1, 24, 22, 1, 24, 23, 1, 24, 25, 1,
            24, 26, 1, 24, 27, 1, 24, 28, 1, 24, 29, 1, 24, 30, 1, 24, 31, 1, 24, 32, 1,
            24, 33, 1, 24, 34, 1, 24, 35, 1, 24, 36, 1, 24, 38, 1, 24, 39, 1, 24, 40, 1,
            24, 41, 1, 24, 42, 1, 24, 43, 1, 24, 44, 1, 24, 45, 1, 24, 46, 1, 24, 47, 1,
            24, 49, 1, 24, 51, 1, 24, 52, 1, 24, 53, 1, 24, 54, 1, 24, 55, 1, 24, 56, 1,
            24, 59, 1, 24, 0, 1, 49, 5, 1, 49, 6, 1, 49, 12, 1, 49, 13, 1, 49, 14, 1, 49,
            15, 1, 49, 16, 1, 49, 18, 1, 49, 19, 1, 49, 20, 1, 49, 21, 1, 49, 22, 1, 49,
            23, 1, 49, 25, 1, 49, 26, 1, 49, 28, 1, 49, 30, 1, 49, 31, 1, 49, 32, 1, 49,
            34, 1, 49, 36, 1, 49, 38, 1, 49, 39, 1, 49, 40, 1, 49, 41, 1, 49, 42, 1, 49,
            43, 1, 49, 44, 1, 49, 45, 1, 49, 46, 1, 49, 47, 1, 49, 49, 1, 49, 51, 1, 49,
            52, 1, 49, 53, 1, 49, 54, 1, 49, 55, 1, 49, 56, 1, 49, 59, 1, 49, 0, 1, 45,
            5, 1, 45, 6, 1, 45, 7, 1, 45, 8, 1, 45, 9, 1, 45, 12, 1, 45, 13, 1, 45, 14,
            1, 45, 15, 1, 45, 16, 1, 45, 17, 1, 45, 18, 1, 45, 19, 1, 45, 20, 1, 45, 21,
            1, 45, 22, 1, 45, 23, 1, 45, 25, 1, 45, 26, 1, 45, 28, 1, 45, 30, 1, 45, 31,
            1, 45, 32, 1, 45, 34, 1, 45, 36, 1, 45, 38, 1, 45, 39, 1, 45, 40, 1, 45, 41,
            1, 45, 42, 1, 45, 43, 1, 45, 44, 1, 45, 45, 1, 45, 46, 1, 45, 47, 1, 45, 49,
            1, 45, 51, 1, 45, 52, 1, 45, 53, 1, 45, 54, 1, 45, 55, 1, 45, 56, 1, 45, 59,
            1, 45, 0, 1, 65, 5, 1, 65, 6, 1, 65, 7, 1, 65, 8, 1, 65, 9, 1, 65, 12, 1, 65,
            13, 1, 65, 14, 1, 65, 15, 1, 65, 16, 1, 65, 17, 1, 65, 18, 1, 65, 19, 1, 65,
            20, 1, 65, 21, 1, 65, 22, 1, 65, 23, 1, 65, 25, 1, 65, 26, 1, 65, 28, 1, 65,
            30, 1, 65, 31, 1, 65, 32, 1, 65, 34, 1, 65, 36, 1, 65, 38, 1, 65, 39, 1, 65,
            40, 1, 65, 41, 1, 65, 42, 1, 65, 43, 1, 65, 44, 1, 65, 45, 1, 65, 46, 1, 65,
            47, 1, 65, 49, 1, 65, 51, 1, 65, 52, 1, 65, 53, 1, 65, 54, 1, 65, 55, 1, 65,
            56, 1, 65, 59, 1, 65, 0, 1, 39, 5, 1, 39, 6, 1, 39, 7, 1, 39, 8, 1, 39, 9, 1,
            39, 10, 1, 39, 12, 1, 39, 13, 1, 39, 14, 1, 39, 15, 1, 39, 16, 1, 39, 17, 1,
            39, 18, 1, 39, 19, 1, 39, 20, 1, 39, 21, 1, 39, 22, 1, 39, 23, 1, 39, 25, 1,
            39, 26, 1, 39, 28, 1, 39, 30, 1, 39, 31, 1, 39, 32, 1, 39, 34, 1, 39, 36, 1,
            39, 38, 1, 39, 39, 1, 39, 40, 1, 39, 41, 1, 39, 42, 1, 39, 43, 1, 39, 44, 1,
            39, 45, 1, 39, 46, 1, 39, 47, 1, 39, 49, 1, 39, 51, 1, 39, 52, 1, 39, 53, 1,
            39, 54, 1, 39, 55, 1, 39, 56, 1, 39, 59, 1, 39, 0, 1, 46, 5, 1, 46, 6, 1, 46,
            7, 1, 46, 8, 1, 46, 9, 1, 46, 12, 1, 46, 13, 1, 46, 14, 1, 46, 15, 1, 46, 16,
            1, 46, 17, 1, 46, 18, 1, 46, 19, 1, 46, 20, 1, 46, 21, 1, 46, 22, 1, 46, 23,
            1, 46, 25, 1, 46, 26, 1, 46, 28, 1, 46, 30, 1, 46, 31, 1, 46, 32, 1, 46, 34,
            1, 46, 36, 1, 46, 38, 1, 46, 39, 1, 46, 40, 1, 46, 41, 1, 46, 42, 1, 46, 43,
            1, 46, 44, 1, 46, 45, 1, 46, 46, 1, 46, 47, 1, 46, 49, 1, 46, 51, 1, 46, 52,
            1, 46, 53, 1, 46, 54, 1, 46, 55, 1, 46, 56, 1, 46, 59, 1, 46, 0, 1, 48, 5, 1,
            48, 6, 1, 48, 7, 1, 48, 8, 1, 48, 9, 1, 48, 12, 1, 48, 13, 1, 48, 14, 1, 48,
            15, 1, 48, 16, 1, 48, 17, 1, 48, 18, 1, 48, 19, 1, 48, 20, 1, 48, 21, 1, 48,
            22, 1, 48, 23, 1, 48, 25, 1, 48, 26, 1, 48, 28, 1, 48, 30, 1, 48, 31, 1, 48,
            32, 1, 48, 34, 1, 48, 36, 1, 48, 38, 1, 48, 39, 1, 48, 40, 1, 48, 41, 1, 48,
            42, 1, 48, 43, 1, 48, 44, 1, 48, 45, 1, 48, 46, 1, 48, 47, 1, 48, 49, 1, 48,
            51, 1, 48, 52, 1, 48, 53, 1, 48, 54, 1, 48, 55, 1, 48, 56, 1, 48, 59, 1, 48,
            0, 1, 47, 5, 1, 47, 6, 1, 47, 7, 1, 47, 8, 1, 47, 9, 1, 47, 12, 1, 47, 13, 1,
            47, 14, 1, 47, 15, 1, 47, 16, 1, 47, 17, 1, 47, 18, 1, 47, 19, 1, 47, 20, 1,
            47, 21, 1, 47, 22, 1, 47, 23, 1, 47, 25, 1, 47, 26, 1, 47, 28, 1, 47, 30, 1,
            47, 31, 1, 47, 32, 1, 47, 34, 1, 47, 36, 1, 47, 38, 1, 47, 39, 1, 47, 40, 1,
            47, 41, 1, 47, 42, 1, 47, 43, 1, 47, 44, 1, 47, 45, 1, 47, 46, 1, 47, 47, 1,
            47, 49, 1, 47, 51, 1, 47, 52, 1, 47, 53, 1, 47, 54, 1, 47, 55, 1, 47, 56, 1,
            47, 59, 1, 47, 0, 1, 50, 5, 1, 50, 6, 1, 50, 12, 1, 50, 13, 1, 50, 14, 1, 50,
            15, 1, 50, 16, 1, 50, 18, 1, 50, 19, 1, 50, 20, 1, 50, 21, 1, 50, 22, 1, 50,
            23, 1, 50, 25, 1, 50, 26, 1, 50, 28, 1, 50, 30, 1, 50, 31, 1, 50, 32, 1, 50,
            34, 1, 50, 36, 1, 50, 38, 1, 50, 39, 1, 50, 40, 1, 50, 41, 1, 50, 42, 1, 50,
            43, 1, 50, 44, 1, 50, 45, 1, 50, 46, 1, 50, 47, 1, 50, 49, 1, 50, 51, 1, 50,
            52, 1, 50, 53, 1, 50, 54, 1, 50, 55, 1, 50, 56, 1, 50, 59, 1, 50, 0, 1, 54,
            12, 1, 54, 13, 1, 54, 14, 1, 54, 18, 1, 54, 19, 1, 54, 20, 1, 54, 21, 1, 54,
            22, 1, 54, 23, 1, 54, 25, 1, 54, 26, 1, 54, 28, 1, 54, 30, 1, 54, 31, 1, 54,
            32, 1, 54, 34, 1, 54, 38, 1, 54, 39, 1, 54, 40, 1, 54, 41, 1, 54, 42, 1, 54,
            43, 1, 54, 44, 1, 54, 45, 1, 54, 46, 1, 54, 47, 1, 54, 49, 1, 54, 51, 1, 54,
            52, 1, 54, 53, 1, 54, 54, 1, 54, 55, 1, 54, 56, 1, 54, 59, 1, 54, 0, 1, 52,
            12, 1, 52, 13, 1, 52, 14, 1, 52, 15, 1, 52, 16, 1, 52, 18, 1, 52, 19, 1, 52,
            20, 1, 52, 21, 1, 52, 22, 1, 52, 23, 1, 52, 25, 1, 52, 26, 1, 52, 28, 1, 52,
            30, 1, 52, 31, 1, 52, 32, 1, 52, 34, 1, 52, 38, 1, 52, 39, 1, 52, 40, 1, 52,
            41, 1, 52, 42, 1, 52, 43, 1, 52, 44, 1, 52, 45, 1, 52, 46, 1, 52, 47, 1, 52,
            49, 1, 52, 51, 1, 52, 52, 1, 52, 53, 1, 52, 54, 1, 52, 55, 1, 52, 56, 1, 52,
            59, 1, 52, 0, 1, 51, 12, 1, 51, 13, 1, 51, 14, 1, 51, 15, 1, 51, 16, 1, 51,
            18, 1, 51, 19, 1, 51, 20, 1, 51, 21, 1, 51, 22, 1, 51, 23, 1, 51, 25, 1, 51,
            26, 1, 51, 28, 1, 51, 30, 1, 51, 31, 1, 51, 32, 1, 51, 34, 1, 51, 38, 1, 51,
            39, 1, 51, 40, 1, 51, 41, 1, 51, 42, 1, 51, 43, 1, 51, 44, 1, 51, 45, 1, 51,
            46, 1, 51, 47, 1, 51, 49, 1, 51, 51, 1, 51, 52, 1, 51, 53, 1, 51, 54, 1, 51,
            55, 1, 51, 56, 1, 51, 59, 1, 51, 0, 1, 53, 12, 1, 53, 13, 1, 53, 14, 1, 53,
            15, 1, 53, 16, 1, 53, 18, 1, 53, 19, 1, 53, 20, 1, 53, 21, 1, 53, 22, 1, 53,
            23, 1, 53, 25, 1, 53, 26, 1, 53, 28, 1, 53, 30, 1, 53, 31, 1, 53, 32, 1, 53,
            34, 1, 53, 38, 1, 53, 39, 1, 53, 40, 1, 53, 41, 1, 53, 42, 1, 53, 43, 1, 53,
            44, 1, 53, 45, 1, 53, 46, 1, 53, 47, 1, 53, 49, 1, 53, 51, 1, 53, 52, 1, 53,
            53, 1, 53, 54, 1, 53, 55, 1, 53, 56, 1, 53, 59, 1, 53, 0, 1, 55, 13, 1, 55,
            14, 1, 55, 18, 1, 55, 19, 1, 55, 20, 1, 55, 21, 1, 55, 22, 1, 55, 23, 1, 55,
            25, 1, 55, 26, 1, 55, 28, 1, 55, 30, 1, 55, 31, 1, 55, 32, 1, 55, 34, 1, 55,
            38, 1, 55, 39, 1, 55, 40, 1, 55, 41, 1, 55, 42, 1, 55, 43, 1, 55, 44, 1, 55,
            45, 1, 55, 46, 1, 55, 47, 1, 55, 49, 1, 55, 51, 1, 55, 52, 1, 55, 53, 1, 55,
            54, 1, 55, 55, 1, 55, 56, 1, 55, 59, 1, 55, 0, 1, 56, 14, 1, 56, 18, 1, 56,
            19, 1, 56, 20, 1, 56, 21, 1, 56, 22, 1, 56, 23, 1, 56, 25, 1, 56, 26, 1, 56,
            28, 1, 56, 30, 1, 56, 31, 1, 56, 32, 1, 56, 34, 1, 56, 38, 1, 56, 39, 1, 56,
            40, 1, 56, 41, 1, 56, 42, 1, 56, 43, 1, 56, 44, 1, 56, 45, 1, 56, 46, 1, 56,
            47, 1, 56, 49, 1, 56, 51, 1, 56, 52, 1, 56, 53, 1, 56, 54, 1, 56, 55, 1, 56,
            56, 1, 56, 59, 1, 56, 0, 1, 62, 18, 1, 62, 19, 1, 62, 20, 1, 62, 21, 1, 62,
            22, 1, 62, 23, 1, 62, 25, 1, 62, 26, 1, 62, 28, 1, 62, 30, 1, 62, 31, 1, 62,
            32, 1, 62, 34, 1, 62, 38, 1, 62, 39, 1, 62, 40, 1, 62, 41, 1, 62, 42, 1, 62,
            43, 1, 62, 44, 1, 62, 45, 1, 62, 46, 1, 62, 47, 1, 62, 49, 1, 62, 51, 1, 62,
            52, 1, 62, 53, 1, 62, 54, 1, 62, 55, 1, 62, 56, 1, 62, 59, 1, 62, 0, 1, 61,
            18, 1, 61, 19, 1, 61, 20, 1, 61, 21, 1, 61, 22, 1, 61, 23, 1, 61, 25, 1, 61,
            26, 1, 61, 28, 1, 61, 30, 1, 61, 31, 1, 61, 32, 1, 61, 34, 1, 61, 38, 1, 61,
            39, 1, 61, 40, 1, 61, 41, 1, 61, 42, 1, 61, 43, 1, 61, 44, 1, 61, 45, 1, 61,
            46, 1, 61, 47, 1, 61, 49, 1, 61, 51, 1, 61, 52, 1, 61, 53, 1, 61, 54, 1, 61,
            55, 1, 61, 56, 1, 61, 59, 1, 61, 0, 1, 58, 18, 1, 58, 19, 1, 58, 20, 1, 58,
            21, 1, 58, 22, 1, 58, 23, 1, 58, 25, 1, 58, 26, 1, 58, 28, 1, 58, 30, 1, 58,
            31, 1, 58, 32, 1, 58, 34, 1, 58, 38, 1, 58, 39, 1, 58, 40, 1, 58, 41, 1, 58,
            42, 1, 58, 43, 1, 58, 44, 1, 58, 45, 1, 58, 46, 1, 58, 47, 1, 58, 49, 1, 58,
            51, 1, 58, 52, 1, 58, 53, 1, 58, 54, 1, 58, 55, 1, 58, 56, 1, 58, 59, 1, 58,
            0, 1, 60, 18, 1, 60, 19, 1, 60, 20, 1, 60, 21, 1, 60, 22, 1, 60, 23, 1, 60,
            25, 1, 60, 26, 1, 60, 28, 1, 60, 30, 1, 60, 31, 1, 60, 32, 1, 60, 34, 1, 60,
            38, 1, 60, 39, 1, 60, 40, 1, 60, 41, 1, 60, 42, 1, 60, 43, 1, 60, 44, 1, 60,
            45, 1, 60, 46, 1, 60, 47, 1, 60, 49, 1, 60, 51, 1, 60, 52, 1, 60, 53, 1, 60,
            54, 1, 60, 55, 1, 60, 56, 1, 60, 59, 1, 60, 0, 1, 57, 18, 1, 57, 19, 1, 57,
            20, 1, 57, 21, 1, 57, 22, 1, 57, 23, 1, 57, 25, 1, 57, 26, 1, 57, 28, 1, 57,
            30, 1, 57, 31, 1, 57, 32, 1, 57, 34, 1, 57, 38, 1, 57, 39, 1, 57, 40, 1, 57,
            41, 1, 57, 42, 1, 57, 43, 1, 57, 44, 1, 57, 45, 1, 57, 46, 1, 57, 47, 1, 57,
            49, 1, 57, 51, 1, 57, 52, 1, 57, 53, 1, 57, 54, 1, 57, 55, 1, 57, 56, 1, 57,
            59, 1, 57, 0, 1, 59, 18, 1, 59, 19, 1, 59, 20, 1, 59, 21, 1, 59, 22, 1, 59,
            23, 1, 59, 25, 1, 59, 26, 1, 59, 28, 1, 59, 30, 1, 59, 31, 1, 59, 32, 1, 59,
            34, 1, 59, 38, 1, 59, 39, 1, 59, 40, 1, 59, 41, 1, 59, 42, 1, 59, 43, 1, 59,
            44, 1, 59, 45, 1, 59, 46, 1, 59, 47, 1, 59, 49, 1, 59, 51, 1, 59, 52, 1, 59,
            53, 1, 59, 54, 1, 59, 55, 1, 59, 56, 1, 59, 59, 1, 59, 0, 1, 25, 1, 1, 25, 5,
            1, 25, 6, 1, 25, 7, 1, 25, 8, 1, 25, 9, 1, 25, 10, 1, 25, 12, 1, 25, 13, 1,
            25, 14, 1, 25, 15, 1, 25, 16, 1, 25, 17, 1, 25, 18, 1, 25, 19, 1, 25, 20, 1,
            25, 21, 1, 25, 22, 1, 25, 23, 1, 25, 25, 1, 25, 26, 1, 25, 27, 1, 25, 28, 1,
            25, 29, 1, 25, 30, 1, 25, 31, 1, 25, 32, 1, 25, 33, 1, 25, 34, 1, 25, 35, 1,
            25, 36, 1, 25, 38, 1, 25, 39, 1, 25, 40, 1, 25, 41, 1, 25, 42, 1, 25, 43, 1,
            25, 44, 1, 25, 45, 1, 25, 46, 1, 25, 47, 1, 25, 49, 1, 25, 51, 1, 25, 52, 1,
            25, 53, 1, 25, 54, 1, 25, 55, 1, 25, 56, 1, 25, 59, 1, 25, 0, 1, 63, 25, 1,
            63, 26, 1, 63, 28, 1, 63, 30, 1, 63, 31, 1, 63, 32, 1, 63, 34, 1, 63, 38, 1,
            63, 39, 1, 63, 40, 1, 63, 41, 1, 63, 42, 1, 63, 43, 1, 63, 44, 1, 63, 45, 1,
            63, 46, 1, 63, 47, 1, 63, 49, 1, 63, 51, 1, 63, 52, 1, 63, 53, 1, 63, 54, 1,
            63, 55, 1, 63, 56, 1, 63, 59, 1, 63, 0, 1, 64, 25, 1, 64, 26, 1, 64, 28, 1,
            64, 30, 1, 64, 31, 1, 64, 32, 1, 64, 34, 1, 64, 39, 1, 64, 40, 1, 64, 41, 1,
            64, 42, 1, 64, 43, 1, 64, 44, 1, 64, 45, 1, 64, 46, 1, 64, 47, 1, 64, 49, 1,
            64, 51, 1, 64, 52, 1, 64, 53, 1, 64, 54, 1, 64, 55, 1, 64, 56, 1, 64, 59, 1,
            64, 0, 1, 6, 25, 1, 6, 31, 1, 6, 32, 1, 6, 39, 1, 6, 40, 1, 6, 41, 1, 6, 42,
            1, 6, 43, 1, 6, 44, 1, 6, 45, 1, 6, 46, 1, 6, 47, 1, 6, 49, 1, 6, 52, 1, 6,
            53, 1, 6, 55, 1, 6, 56, 1, 6, 59, 1, 6, 0, 1, 3, 25, 1, 3, 31, 1, 3, 32, 1,
            3, 39, 1, 3, 40, 1, 3, 41, 1, 3, 42, 1, 3, 43, 1, 3, 44, 1, 3, 45, 1, 3, 46,
            1, 3, 47, 1, 3, 49, 1, 3, 52, 1, 3, 53, 1, 3, 55, 1, 3, 56, 1, 3, 59, 1, 3,
            0, 1, 7, 25, 1, 7, 31, 1, 7, 32, 1, 7, 39, 1, 7, 40, 1, 7, 41, 1, 7, 42, 1,
            7, 43, 1, 7, 44, 1, 7, 45, 1, 7, 46, 1, 7, 47, 1, 7, 49, 1, 7, 52, 1, 7, 53,
            1, 7, 55, 1, 7, 56, 1, 7, 59, 1, 7, 43, 1, 79, 53, 1, 79, 34, 1, 111, 48, 1,
            111, 25, 1, 125, 33, 1, 125, 35, 1, 125, 0, 1, 8, 25, 1, 8, 31, 1, 8, 32, 1,
            8, 39, 1, 8, 40, 1, 8, 41, 1, 8, 42, 1, 8, 43, 1, 8, 44, 1, 8, 45, 1, 8, 46,
            1, 8, 47, 1, 8, 49, 1, 8, 52, 1, 8, 53, 1, 8, 55, 1, 8, 56, 1, 8, 59, 1, 8,
            0, 1, 21, 1, 1, 21, 5, 1, 21, 6, 1, 21, 7, 1, 21, 8, 1, 21, 9, 1, 21, 10, 1,
            21, 12, 1, 21, 13, 1, 21, 14, 1, 21, 15, 1, 21, 16, 1, 21, 17, 1, 21, 18, 1,
            21, 19, 1, 21, 20, 1, 21, 21, 1, 21, 22, 1, 21, 23, 1, 21, 24, 1, 21, 25, 1,
            21, 26, 1, 21, 27, 1, 21, 28, 1, 21, 29, 1, 21, 30, 1, 21, 31, 1, 21, 32, 1,
            21, 33, 1, 21, 34, 1, 21, 35, 1, 21, 36, 1, 21, 38, 1, 21, 39, 1, 21, 40, 1,
            21, 41, 1, 21, 42, 1, 21, 43, 1, 21, 44, 1, 21, 45, 1, 21, 46, 1, 21, 47, 1,
            21, 49, 1, 21, 51, 1, 21, 52, 1, 21, 53, 1, 21, 54, 1, 21, 55, 1, 21, 56, 1,
            21, 59, 1, 21, 1, 1, 107, 25, 1, 107, 27, 1, 107, 0, 1, 22, 1, 1, 22, 5, 1,
            22, 6, 1, 22, 7, 1, 22, 8, 1, 22, 9, 1, 22, 10, 1, 22, 12, 1, 22, 13, 1, 22,
            14, 1, 22, 15, 1, 22, 16, 1, 22, 17, 1, 22, 18, 1, 22, 19, 1, 22, 20, 1, 22,
            21, 1, 22, 22, 1, 22, 23, 1, 22, 24, 1, 22, 25, 1, 22, 26, 1, 22, 27, 1, 22,
            28, 1, 22, 29, 1, 22, 30, 1, 22, 31, 1, 22, 32, 1, 22, 33, 1, 22, 34, 1, 22,
            35, 1, 22, 36, 1, 22, 38, 1, 22, 39, 1, 22, 40, 1, 22, 41, 1, 22, 42, 1, 22,
            43, 1, 22, 44, 1, 22, 45, 1, 22, 46, 1, 22, 47, 1, 22, 49, 1, 22, 51, 1, 22,
            52, 1, 22, 53, 1, 22, 54, 1, 22, 55, 1, 22, 56, 1, 22, 59, 1, 22, 1, 1, 108,
            25, 1, 108, 27, 1, 108, 0, 1, 29, 1, 1, 29, 5, 1, 29, 6, 1, 29, 7, 1, 29, 8,
            1, 29, 9, 1, 29, 10, 1, 29, 12, 1, 29, 13, 1, 29, 14, 1, 29, 15, 1, 29, 16,
            1, 29, 17, 1, 29, 18, 1, 29, 19, 1, 29, 20, 1, 29, 21, 1, 29, 22, 1, 29, 23,
            1, 29, 25, 1, 29, 26, 1, 29, 27, 1, 29, 28, 1, 29, 29, 1, 29, 30, 1, 29, 31,
            1, 29, 32, 1, 29, 33, 1, 29, 34, 1, 29, 35, 1, 29, 36, 1, 29, 38, 1, 29, 39,
            1, 29, 40, 1, 29, 41, 1, 29, 42, 1, 29, 43, 1, 29, 44, 1, 29, 45, 1, 29, 46,
            1, 29, 47, 1, 29, 49, 1, 29, 51, 1, 29, 52, 1, 29, 53, 1, 29, 54, 1, 29, 55,
            1, 29, 56, 1, 29, 59, 1, 29, 26, 1, 104, 28, 1, 71, 32, 1, 71, 34, 1, 71, 28,
            1, 119, 28, 1, 118, 28, 1, 68, 32, 1, 68, 34, 1, 68, 28, 1, 120, 28, 1, 67,
            32, 1, 67, 34, 1, 67, 28, 1, 121, 0, 1, 66, 1, 1, 66, 5, 1, 66, 6, 1, 66, 7,
            1, 66, 8, 1, 66, 9, 1, 66, 10, 1, 66, 12, 1, 66, 13, 1, 66, 14, 1, 66, 15, 1,
            66, 16, 1, 66, 17, 1, 66, 18, 1, 66, 19, 1, 66, 20, 1, 66, 21, 1, 66, 22, 1,
            66, 23, 1, 66, 25, 1, 66, 26, 1, 66, 27, 1, 66, 28, 1, 66, 29, 1, 66, 30, 1,
            66, 31, 1, 66, 32, 1, 66, 33, 1, 66, 34, 1, 66, 35, 1, 66, 36, 1, 66, 38, 1,
            66, 39, 1, 66, 40, 1, 66, 41, 1, 66, 42, 1, 66, 43, 1, 66, 44, 1, 66, 45, 1,
            66, 46, 1, 66, 47, 1, 66, 49, 1, 66, 51, 1, 66, 52, 1, 66, 53, 1, 66, 54, 1,
            66, 55, 1, 66, 56, 1, 66, 59, 1, 66, 0, 1, 115, 24, 1, 115, 25, 1, 115, 31,
            1, 115, 32, 1, 115, 34, 1, 115, 39, 1, 115, 40, 1, 115, 41, 1, 115, 42, 1,
            115, 43, 1, 115, 44, 1, 115, 45, 1, 115, 46, 1, 115, 47, 1, 115, 49, 1, 115,
            52, 1, 115, 53, 1, 115, 55, 1, 115, 56, 1, 115, 59, 1, 115, 0, 1, 31, 24, 1,
            31, 25, 1, 31, 31, 1, 31, 32, 1, 31, 34, 1, 31, 39, 1, 31, 40, 1, 31, 41, 1,
            31, 42, 1, 31, 43, 1, 31, 44, 1, 31, 45, 1, 31, 46, 1, 31, 47, 1, 31, 49, 1,
            31, 52, 1, 31, 53, 1, 31, 55, 1, 31, 56, 1, 31, 59, 1, 31, 0, 1, 114, 24, 1,
            114, 25, 1, 114, 31, 1, 114, 32, 1, 114, 34, 1, 114, 39, 1, 114, 40, 1, 114,
            41, 1, 114, 42, 1, 114, 43, 1, 114, 44, 1, 114, 45, 1, 114, 46, 1, 114, 47,
            1, 114, 49, 1, 114, 52, 1, 114, 53, 1, 114, 55, 1, 114, 56, 1, 114, 59, 1,
            114, 0, 1, 30, 24, 1, 30, 25, 1, 30, 31, 1, 30, 32, 1, 30, 34, 1, 30, 39, 1,
            30, 40, 1, 30, 41, 1, 30, 42, 1, 30, 43, 1, 30, 44, 1, 30, 45, 1, 30, 46, 1,
            30, 47, 1, 30, 49, 1, 30, 52, 1, 30, 53, 1, 30, 55, 1, 30, 56, 1, 30, 59, 1,
            30, 0, 1, 16, 25, 1, 16, 31, 1, 16, 32, 1, 16, 39, 1, 16, 40, 1, 16, 41, 1,
            16, 42, 1, 16, 43, 1, 16, 44, 1, 16, 45, 1, 16, 46, 1, 16, 47, 1, 16, 49, 1,
            16, 52, 1, 16, 53, 1, 16, 55, 1, 16, 56, 1, 16, 59, 1, 16, 0, 1, 95, 24, 1,
            95, 25, 1, 95, 31, 1, 95, 32, 1, 95, 34, 1, 95, 39, 1, 95, 40, 1, 95, 41, 1,
            95, 42, 1, 95, 43, 1, 95, 44, 1, 95, 45, 1, 95, 46, 1, 95, 47, 1, 95, 49, 1,
            95, 52, 1, 95, 53, 1, 95, 55, 1, 95, 56, 1, 95, 59, 1, 95, 0, 1, 97, 24, 1,
            97, 25, 1, 97, 31, 1, 97, 32, 1, 97, 39, 1, 97, 40, 1, 97, 41, 1, 97, 42, 1,
            97, 43, 1, 97, 44, 1, 97, 45, 1, 97, 46, 1, 97, 47, 1, 97, 49, 1, 97, 52, 1,
            97, 53, 1, 97, 55, 1, 97, 56, 1, 97, 59, 1, 97, 0, 1, 96, 24, 1, 96, 25, 1,
            96, 31, 1, 96, 32, 1, 96, 34, 1, 96, 39, 1, 96, 40, 1, 96, 41, 1, 96, 42, 1,
            96, 43, 1, 96, 44, 1, 96, 45, 1, 96, 46, 1, 96, 47, 1, 96, 49, 1, 96, 52, 1,
            96, 53, 1, 96, 55, 1, 96, 56, 1, 96, 59, 1, 96, 0, 1, 100, 25, 1, 100, 31, 1,
            100, 32, 1, 100, 39, 1, 100, 40, 1, 100, 41, 1, 100, 42, 1, 100, 43, 1, 100,
            44, 1, 100, 45, 1, 100, 46, 1, 100, 47, 1, 100, 49, 1, 100, 52, 1, 100, 53,
            1, 100, 55, 1, 100, 56, 1, 100, 59, 1, 100, 53, 1, 79, 55, 1, 79, 0, 1, 72,
            5, 1, 72, 6, 1, 72, 7, 1, 72, 8, 1, 72, 9, 1, 72, 10, 1, 72, 12, 1, 72, 13,
            1, 72, 14, 1, 72, 15, 1, 72, 16, 1, 72, 17, 1, 72, 18, 1, 72, 19, 1, 72, 20,
            1, 72, 21, 1, 72, 22, 1, 72, 23, 1, 72, 25, 1, 72, 26, 1, 72, 28, 1, 72, 30,
            1, 72, 31, 1, 72, 32, 1, 72, 34, 1, 72, 36, 1, 72, 38, 1, 72, 39, 1, 72, 40,
            1, 72, 41, 1, 72, 42, 1, 72, 43, 1, 72, 44, 1, 72, 45, 1, 72, 46, 1, 72, 47,
            1, 72, 49, 1, 72, 51, 1, 72, 52, 1, 72, 53, 1, 72, 54, 1, 72, 55, 1, 72, 56,
            1, 72, 59, 1, 72, 0, 1, 76, 25, 1, 76, 31, 1, 76, 32, 1, 76, 39, 1, 76, 40,
            1, 76, 41, 1, 76, 42, 1, 76, 43, 1, 76, 44, 1, 76, 45, 1, 76, 46, 1, 76, 47,
            1, 76, 49, 1, 76, 52, 1, 76, 53, 1, 76, 55, 1, 76, 56, 1, 76, 59, 1, 76, 1,
            1, 23, 5, 1, 23, 6, 1, 23, 7, 1, 23, 8, 1, 23, 9, 1, 23, 10, 1, 23, 12, 1,
            23, 13, 1, 23, 14, 1, 23, 15, 1, 23, 16, 1, 23, 17, 1, 23, 18, 1, 23, 19, 1,
            23, 20, 1, 23, 21, 1, 23, 22, 1, 23, 23, 1, 23, 24, 1, 82, 25, 1, 23, 27, 1,
            23, 29, 1, 23, 33, 1, 23, 34, 2, 23, 82, 35, 1, 23, 36, 1, 23, 38, 1, 23, 51,
            1, 23, 59, 1, 23, 1, 1, 109, 25, 1, 109, 27, 1, 109, 0, 1, 101, 25, 1, 101,
            26, 1, 101, 31, 1, 101, 32, 1, 101, 34, 1, 101, 39, 1, 101, 40, 1, 101, 41,
            1, 101, 42, 1, 101, 43, 1, 101, 44, 1, 101, 45, 1, 101, 46, 1, 101, 47, 1,
            101, 49, 1, 101, 52, 1, 101, 53, 1, 101, 55, 1, 101, 56, 1, 101, 59, 1, 101,
            26, 1, 103, 32, 1, 103, 41, 1, 103, 42, 1, 103, 43, 1, 103, 55, 1, 103, 59,
            1, 103, 0, 1, 102, 25, 1, 102, 26, 1, 102, 31, 1, 102, 32, 1, 102, 34, 1,
            102, 39, 1, 102, 40, 1, 102, 41, 1, 102, 42, 1, 102, 43, 1, 102, 44, 1, 102,
            45, 1, 102, 46, 1, 102, 47, 1, 102, 49, 1, 102, 52, 1, 102, 53, 1, 102, 55,
            1, 102, 56, 1, 102, 59, 1, 102, 0, 1, 27, 1, 1, 27, 5, 1, 27, 6, 1, 27, 7, 1,
            27, 8, 1, 27, 9, 1, 27, 10, 1, 27, 12, 1, 27, 13, 1, 27, 14, 1, 27, 15, 1,
            27, 16, 1, 27, 17, 1, 27, 18, 1, 27, 19, 1, 27, 20, 1, 27, 21, 1, 27, 22, 1,
            27, 23, 1, 27, 25, 1, 27, 26, 1, 27, 27, 1, 27, 28, 1, 27, 29, 1, 27, 30, 1,
            27, 31, 1, 27, 32, 1, 27, 33, 1, 27, 34, 1, 27, 35, 1, 27, 36, 1, 27, 38, 1,
            27, 39, 1, 27, 40, 1, 27, 41, 1, 27, 42, 1, 27, 43, 1, 27, 44, 1, 27, 45, 1,
            27, 46, 1, 27, 47, 1, 27, 49, 1, 27, 51, 1, 27, 52, 1, 27, 53, 1, 27, 54, 1,
            27, 55, 1, 27, 56, 1, 27, 59, 1, 27, 0, 1, 26, 1, 1, 26, 5, 1, 26, 6, 1, 26,
            7, 1, 26, 8, 1, 26, 9, 1, 26, 10, 1, 26, 12, 1, 26, 13, 1, 26, 14, 1, 26, 15,
            1, 26, 16, 1, 26, 17, 1, 26, 18, 1, 26, 19, 1, 26, 20, 1, 26, 21, 1, 26, 22,
            1, 26, 23, 1, 26, 25, 1, 26, 26, 1, 26, 27, 1, 26, 28, 1, 26, 29, 1, 26, 30,
            1, 26, 31, 1, 26, 32, 1, 26, 33, 1, 26, 34, 1, 26, 35, 1, 26, 36, 1, 26, 38,
            1, 26, 39, 1, 26, 40, 1, 26, 41, 1, 26, 42, 1, 26, 43, 1, 26, 44, 1, 26, 45,
            1, 26, 46, 1, 26, 47, 1, 26, 49, 1, 26, 51, 1, 26, 52, 1, 26, 53, 1, 26, 54,
            1, 26, 55, 1, 26, 56, 1, 26, 59, 1, 26, 0, 1, 28, 1, 1, 28, 5, 1, 28, 6, 1,
            28, 7, 1, 28, 8, 1, 28, 9, 1, 28, 10, 1, 28, 12, 1, 28, 13, 1, 28, 14, 1, 28,
            15, 1, 28, 16, 1, 28, 17, 1, 28, 18, 1, 28, 19, 1, 28, 20, 1, 28, 21, 1, 28,
            22, 1, 28, 23, 1, 28, 25, 1, 28, 26, 1, 28, 27, 1, 28, 28, 1, 28, 29, 1, 28,
            30, 1, 28, 31, 1, 28, 32, 1, 28, 33, 1, 28, 34, 1, 28, 35, 1, 28, 36, 1, 28,
            38, 1, 28, 39, 1, 28, 40, 1, 28, 41, 1, 28, 42, 1, 28, 43, 1, 28, 44, 1, 28,
            45, 1, 28, 46, 1, 28, 47, 1, 28, 49, 1, 28, 51, 1, 28, 52, 1, 28, 53, 1, 28,
            54, 1, 28, 55, 1, 28, 56, 1, 28, 59, 1, 28, 0, 1, 40, 5, 1, 40, 6, 1, 40, 7,
            1, 40, 8, 1, 40, 9, 1, 40, 10, 1, 40, 12, 1, 40, 13, 1, 40, 14, 1, 40, 15, 1,
            40, 16, 1, 40, 17, 1, 40, 18, 1, 40, 19, 1, 40, 20, 1, 40, 21, 1, 40, 22, 1,
            40, 23, 1, 40, 25, 1, 40, 26, 1, 40, 28, 1, 40, 30, 1, 40, 31, 1, 40, 32, 1,
            40, 34, 1, 40, 36, 1, 40, 38, 1, 40, 39, 1, 40, 40, 1, 40, 41, 1, 40, 42, 1,
            40, 43, 1, 40, 44, 1, 40, 45, 1, 40, 46, 1, 40, 47, 1, 40, 49, 1, 40, 51, 1,
            40, 52, 1, 40, 53, 1, 40, 54, 1, 40, 55, 1, 40, 56, 1, 40, 59, 1, 40, 0, 1,
            5, 1, 1, 24, 5, 1, 24, 6, 1, 24, 7, 1, 24, 8, 1, 24, 9, 1, 24, 10, 1, 24, 12,
            1, 24, 13, 1, 24, 14, 1, 24, 15, 1, 24, 16, 1, 24, 17, 1, 24, 18, 1, 24, 19,
            1, 24, 20, 1, 24, 21, 1, 24, 22, 1, 24, 23, 1, 24, 25, 2, 5, 24, 27, 1, 24,
            29, 1, 24, 31, 1, 5, 32, 1, 5, 33, 1, 24, 34, 1, 24, 35, 1, 24, 36, 1, 24,
            38, 1, 24, 39, 1, 5, 40, 1, 5, 41, 1, 5, 42, 1, 5, 43, 1, 5, 44, 1, 5, 45, 1,
            5, 46, 1, 5, 47, 1, 5, 49, 1, 5, 51, 1, 24, 52, 1, 5, 53, 1, 5, 55, 1, 5, 56,
            1, 5, 59, 2, 5, 24, 41, 1, 78, 42, 1, 78, 43, 1, 78, 53, 1, 78, 55, 1, 78,
            59, 1, 78, 0, 1, 77, 25, 1, 77, 31, 1, 77, 32, 1, 77, 39, 1, 77, 40, 1, 77,
            41, 1, 77, 42, 1, 77, 43, 1, 77, 44, 1, 77, 45, 1, 77, 46, 1, 77, 47, 1, 77,
            49, 1, 77, 52, 1, 77, 53, 1, 77, 55, 1, 77, 56, 1, 77, 59, 1, 77, 24, 1, 84,
            1, 1, 23, 24, 1, 83, 25, 1, 23, 27, 1, 23, 29, 1, 23, 33, 1, 23, 34, 1, 83,
            35, 1, 23, 0, 1, 110, 25, 1, 110, 31, 1, 110, 32, 1, 110, 39, 1, 110, 40, 1,
            110, 41, 1, 110, 42, 1, 110, 43, 1, 110, 44, 1, 110, 45, 1, 110, 46, 1, 110,
            47, 1, 110, 49, 1, 110, 52, 1, 110, 53, 1, 110, 55, 1, 110, 56, 1, 110, 59,
            1, 110, 0, 1, 4, 25, 1, 4, 31, 1, 4, 32, 1, 4, 39, 1, 4, 40, 1, 4, 41, 1, 4,
            42, 1, 4, 43, 1, 4, 44, 1, 4, 45, 1, 4, 46, 1, 4, 47, 1, 4, 49, 1, 4, 52, 1,
            4, 53, 1, 4, 55, 1, 4, 56, 1, 4, 59, 1, 4, 41, 1, 81, 42, 1, 81, 43, 1, 81,
            55, 1, 81, 59, 1, 81, 32, 1, 104, 41, 1, 104, 42, 1, 104, 43, 1, 104, 55, 1,
            104, 59, 1, 104, 0, 1, 37, 5, 1, 37, 6, 1, 37, 7, 1, 37, 8, 1, 37, 9, 1, 37,
            10, 1, 37, 12, 1, 37, 13, 1, 37, 14, 1, 37, 15, 1, 37, 16, 1, 37, 17, 1, 37,
            18, 1, 37, 19, 1, 37, 20, 1, 37, 21, 1, 37, 22, 1, 37, 23, 1, 37, 25, 1, 37,
            26, 1, 37, 28, 1, 37, 30, 1, 37, 31, 1, 37, 32, 1, 37, 34, 1, 37, 36, 1, 37,
            38, 1, 37, 39, 1, 37, 40, 1, 37, 41, 1, 37, 42, 1, 37, 43, 1, 37, 44, 1, 37,
            45, 1, 37, 46, 1, 37, 47, 1, 37, 49, 1, 37, 51, 1, 37, 52, 1, 37, 53, 1, 37,
            54, 1, 37, 55, 1, 37, 56, 1, 37, 59, 1, 37, 0, 1, 44, 5, 1, 44, 6, 1, 44, 7,
            1, 44, 8, 1, 44, 9, 1, 44, 10, 1, 44, 12, 1, 44, 13, 1, 44, 14, 1, 44, 15, 1,
            44, 16, 1, 44, 17, 1, 44, 18, 1, 44, 19, 1, 44, 20, 1, 44, 21, 1, 44, 22, 1,
            44, 23, 1, 44, 25, 1, 44, 26, 1, 44, 28, 1, 44, 30, 1, 44, 31, 1, 44, 32, 1,
            44, 34, 1, 44, 36, 1, 44, 38, 1, 44, 39, 1, 44, 40, 1, 44, 41, 1, 44, 42, 1,
            44, 43, 1, 44, 44, 1, 44, 45, 1, 44, 46, 1, 44, 47, 1, 44, 49, 1, 44, 51, 1,
            44, 52, 1, 44, 53, 1, 44, 54, 1, 44, 55, 1, 44, 56, 1, 44, 59, 1, 44, 0, 1,
            41, 5, 1, 41, 6, 1, 41, 7, 1, 41, 8, 1, 41, 9, 1, 41, 10, 1, 41, 12, 1, 41,
            13, 1, 41, 14, 1, 41, 15, 1, 41, 16, 1, 41, 17, 1, 41, 18, 1, 41, 19, 1, 41,
            20, 1, 41, 21, 1, 41, 22, 1, 41, 23, 1, 41, 25, 1, 41, 26, 1, 41, 28, 1, 41,
            30, 1, 41, 31, 1, 41, 32, 1, 41, 34, 1, 41, 36, 1, 41, 38, 1, 41, 39, 1, 41,
            40, 1, 41, 41, 1, 41, 42, 1, 41, 43, 1, 41, 44, 1, 41, 45, 1, 41, 46, 1, 41,
            47, 1, 41, 49, 1, 41, 51, 1, 41, 52, 1, 41, 53, 1, 41, 54, 1, 41, 55, 1, 41,
            56, 1, 41, 59, 1, 41, 0, 1, 42, 5, 1, 42, 6, 1, 42, 7, 1, 42, 8, 1, 42, 9, 1,
            42, 10, 1, 42, 12, 1, 42, 13, 1, 42, 14, 1, 42, 15, 1, 42, 16, 1, 42, 17, 1,
            42, 18, 1, 42, 19, 1, 42, 20, 1, 42, 21, 1, 42, 22, 1, 42, 23, 1, 42, 25, 1,
            42, 26, 1, 42, 28, 1, 42, 30, 1, 42, 31, 1, 42, 32, 1, 42, 34, 1, 42, 36, 1,
            42, 38, 1, 42, 39, 1, 42, 40, 1, 42, 41, 1, 42, 42, 1, 42, 43, 1, 42, 44, 1,
            42, 45, 1, 42, 46, 1, 42, 47, 1, 42, 49, 1, 42, 51, 1, 42, 52, 1, 42, 53, 1,
            42, 54, 1, 42, 55, 1, 42, 56, 1, 42, 59, 1, 42, 0, 1, 43, 5, 1, 43, 6, 1, 43,
            7, 1, 43, 8, 1, 43, 9, 1, 43, 10, 1, 43, 12, 1, 43, 13, 1, 43, 14, 1, 43, 15,
            1, 43, 16, 1, 43, 17, 1, 43, 18, 1, 43, 19, 1, 43, 20, 1, 43, 21, 1, 43, 22,
            1, 43, 23, 1, 43, 25, 1, 43, 26, 1, 43, 28, 1, 43, 30, 1, 43, 31, 1, 43, 32,
            1, 43, 34, 1, 43, 36, 1, 43, 38, 1, 43, 39, 1, 43, 40, 1, 43, 41, 1, 43, 42,
            1, 43, 43, 1, 43, 44, 1, 43, 45, 1, 43, 46, 1, 43, 47, 1, 43, 49, 1, 43, 51,
            1, 43, 52, 1, 43, 53, 1, 43, 54, 1, 43, 55, 1, 43, 56, 1, 43, 59, 1, 43, 41,
            1, 106, 42, 1, 106, 43, 1, 106, 55, 1, 106, 59, 1, 106, 41, 1, 19, 42, 1, 19,
            43, 1, 19, 55, 1, 19, 59, 1, 19, 41, 1, 80, 42, 1, 80, 43, 1, 80, 55, 1, 80,
            59, 1, 80, 41, 1, 2, 42, 1, 2, 43, 1, 2, 55, 1, 2, 59, 1, 2, 43, 1, 79, 53,
            1, 79, 0, 1, 10, 25, 1, 10, 31, 1, 10, 32, 1, 10, 39, 1, 10, 40, 1, 10, 41,
            1, 10, 42, 1, 10, 43, 1, 10, 44, 1, 10, 45, 1, 10, 46, 1, 10, 47, 1, 10, 49,
            1, 10, 52, 1, 10, 53, 1, 10, 55, 1, 10, 56, 1, 10, 59, 1, 10, 0, 1, 9, 25, 1,
            9, 31, 1, 9, 32, 1, 9, 39, 1, 9, 40, 1, 9, 41, 1, 9, 42, 1, 9, 43, 1, 9, 44,
            1, 9, 45, 1, 9, 46, 1, 9, 47, 1, 9, 49, 1, 9, 52, 1, 9, 53, 1, 9, 55, 1, 9,
            56, 1, 9, 59, 1, 9, 40, 1, 94, 40, 1, 92, 40, 1, 93, 43, 1, 79, 53, 1, 79, 0,
            1, 13, 25, 1, 13, 31, 1, 13, 32, 1, 13, 39, 1, 13, 40, 1, 13, 41, 1, 13, 42,
            1, 13, 43, 1, 13, 44, 1, 13, 45, 1, 13, 46, 1, 13, 47, 1, 13, 49, 1, 13, 52,
            1, 13, 53, 1, 13, 55, 1, 13, 56, 1, 13, 59, 1, 13, 43, 1, 79, 53, 1, 79, 0,
            1, 14, 25, 1, 14, 31, 1, 14, 32, 1, 14, 39, 1, 14, 40, 1, 14, 41, 1, 14, 42,
            1, 14, 43, 1, 14, 44, 1, 14, 45, 1, 14, 46, 1, 14, 47, 1, 14, 49, 1, 14, 52,
            1, 14, 53, 1, 14, 55, 1, 14, 56, 1, 14, 59, 1, 14, 0, 1, 15, 25, 1, 15, 31,
            1, 15, 32, 1, 15, 39, 1, 15, 40, 1, 15, 41, 1, 15, 42, 1, 15, 43, 1, 15, 44,
            1, 15, 45, 1, 15, 46, 1, 15, 47, 1, 15, 49, 1, 15, 52, 1, 15, 53, 1, 15, 55,
            1, 15, 56, 1, 15, 59, 1, 15, 25, 1, 127, 33, 1, 127, 25, 1, 126, 33, 1, 126,
            35, 1, 126, 25, 1, 109, 25, 1, 73, 41, 1, 79, 42, 1, 79, 43, 1, 79, 53, 1,
            79, 0, 1, 98, 25, 1, 98, 31, 1, 98, 32, 1, 98, 39, 1, 98, 40, 1, 98, 41, 1,
            98, 42, 1, 98, 43, 1, 98, 44, 1, 98, 45, 1, 98, 46, 1, 98, 47, 1, 98, 49, 1,
            98, 52, 1, 98, 53, 1, 98, 55, 1, 98, 56, 1, 98, 59, 1, 98, 0, 1, 99, 25, 1,
            99, 31, 1, 99, 32, 1, 99, 39, 1, 99, 40, 1, 99, 41, 1, 99, 42, 1, 99, 43, 1,
            99, 44, 1, 99, 45, 1, 99, 46, 1, 99, 47, 1, 99, 49, 1, 99, 52, 1, 99, 53, 1,
            99, 55, 1, 99, 56, 1, 99, 59, 1, 99, 0, 1, 17, 25, 1, 17, 31, 1, 17, 32, 1,
            17, 39, 1, 17, 40, 1, 17, 41, 1, 17, 42, 1, 17, 43, 1, 17, 44, 1, 17, 45, 1,
            17, 46, 1, 17, 47, 1, 17, 49, 1, 17, 52, 1, 17, 53, 1, 17, 55, 1, 17, 56, 1,
            17, 59, 1, 17, 0, 1, 11, 25, 1, 11, 31, 1, 11, 32, 1, 11, 39, 1, 11, 40, 1,
            11, 41, 1, 11, 42, 1, 11, 43, 1, 11, 44, 1, 11, 45, 1, 11, 46, 1, 11, 47, 1,
            11, 49, 1, 11, 52, 1, 11, 53, 1, 11, 55, 1, 11, 56, 1, 11, 59, 1, 11, 41, 1,
            88, 43, 1, 88, 41, 1, 79, 42, 1, 79, 43, 1, 79, 53, 1, 79, 41, 1, 18, 42, 1,
            18, 43, 1, 18, 41, 1, 85, 42, 1, 85, 43, 1, 85, 41, 1, 87, 43, 1, 87, 41, 1,
            86, 42, 1, 86, 43, 1, 86, 43, 1, 91, 43, 1, 79, 53, 1, 79, 43, 1, 89, 43, 1,
            90, 0, 1, 12, 25, 1, 12, 31, 1, 12, 32, 1, 12, 39, 1, 12, 40, 1, 12, 41, 1,
            12, 42, 1, 12, 43, 1, 12, 44, 1, 12, 45, 1, 12, 46, 1, 12, 47, 1, 12, 49, 1,
            12, 52, 1, 12, 53, 1, 12, 55, 1, 12, 56, 1, 12, 59, 1, 12, 28, 1, 69, 32, 1,
            69, 34, 1, 69, 28, 1, 70, 32, 1, 70, 34, 1, 70, 59, 1, 0, 59, 1, 1,
        ],
        reduce_offsets: &[
            0, 0, 6, 159, 294, 429, 564, 699, 699, 699, 699, 699, 699, 702, 792, 792,
            927, 927, 930, 936, 939, 942, 951, 951, 960, 963, 963, 966, 969, 972, 972,
            978, 978, 1120, 1120, 1270, 1270, 1270, 1390, 1390, 1522, 1522, 1654, 1789,
            1789, 1921, 1921, 2053, 2053, 2185, 2185, 2305, 2305, 2410, 2410, 2521, 2521,
            2632, 2632, 2743, 2743, 2845, 2845, 2944, 2944, 3040, 3040, 3136, 3136, 3232,
            3232, 3328, 3328, 3424, 3424, 3520, 3670, 3670, 3748, 3748, 3823, 3823, 3823,
            3880, 3937, 3994, 4000, 4000, 4006, 4006, 4006, 4015, 4015, 4015, 4072, 4072,
            4072, 4225, 4225, 4234, 4234, 4387, 4396, 4396, 4546, 4549, 4558, 4561, 4564,
            4573, 4576, 4585, 4588, 4588, 4738, 4738, 4801, 4801, 4864, 4927, 4990, 4990,
            4990, 5047, 5110, 5170, 5170, 5233, 5290, 5290, 5296, 5296, 5296, 5431, 5488,
            5579, 5588, 5651, 5672, 5672, 5735, 5735, 5885, 6035, 6185, 6320, 6460, 6478,
            6535, 6538, 6538, 6562, 6562, 6562, 6619, 6676, 6691, 6709, 6844, 6979, 7114,
            7249, 7384, 7399, 7414, 7429, 7444, 7444, 7450, 7450, 7507, 7507, 7564, 7564,
            7564, 7567, 7567, 7570, 7573, 7573, 7579, 7579, 7636, 7636, 7636, 7636, 7642,
            7642, 7699, 7756, 7762, 7762, 7771, 7774, 7777, 7777, 7789, 7846, 7903, 7960,
            7960, 7960, 8017, 8023, 8023, 8023, 8035, 8044, 8053, 8059, 8068, 8071, 8077,
            8080, 8083, 8083, 8140, 8140, 8140, 8140, 8149, 8158, 8158, 8158, 8158, 8161,
            8164,
        ],
    };
}
#[rustfmt::skip]
impl ::rusty_lr::parser::Parser for Parser {
    type Term = Token;
    type TermClass = TerminalClasses;
    type NonTerm = NonTerminals;
    type StateIndex = u8;
    type ReduceRules = ::rusty_lr::parser::table::ArrayVec<u8, 2usize>;
    type Tables = Tables;
    const ERROR_USED: bool = false;
    const HAS_CONFLICTS: bool = true;
    const HAS_CHAINS: bool = true;
    const HAS_TERMINAL_FOLDS: bool = true;
    fn get_tables() -> &'static Tables {
        static TABLES: std::sync::OnceLock<Tables> = std::sync::OnceLock::new();
        TABLES
            .get_or_init(|| {
                let rows = &Self::__ROWS;
                const SHIFT_TERM_FOLDS: &[u32] = Parser::__ROWS.shift_term_folds;
                let mut shift_term_fold_cursor = 0usize;
                let num_rules = 132usize;
                let mut rules = Vec::with_capacity(num_rules);
                for i in 0..num_rules {
                    let lhs = NonTerminals::from_usize(rows.rule_names[i] as usize);
                    rules
                        .push(::rusty_lr::parser::table::RuleInfo {
                            lhs,
                            len: rows.rule_lengths[i] as usize,
                        });
                }
                let num_states = 226usize;
                let mut state_rows = Vec::with_capacity(num_states);
                for i in 0..num_states {
                    let term_start = rows.shift_term_offsets[i] as usize;
                    let term_end = rows.shift_term_offsets[i + 1] as usize;
                    let mut shift_goto_map_term = Vec::with_capacity(
                        term_end - term_start,
                    );
                    for idx in term_start..term_end {
                        let val = rows.shift_term_data[idx];
                        let term_class = TerminalClasses::from_usize(
                            (val & 0x7fff) as usize,
                        );
                        let state = ((val >> 15) & 0xffff) as usize;
                        let push = (val >> 31) != 0;
                        let fold = if shift_term_fold_cursor < SHIFT_TERM_FOLDS.len()
                            && SHIFT_TERM_FOLDS[shift_term_fold_cursor] as usize == idx
                        {
                            let packed = SHIFT_TERM_FOLDS[shift_term_fold_cursor + 1];
                            shift_term_fold_cursor += 2;
                            ::rusty_lr::parser::table::FoldAction::from_packed(packed)
                        } else {
                            ::rusty_lr::parser::table::FoldAction::None
                        };
                        shift_goto_map_term
                            .push((
                                term_class,
                                ::rusty_lr::parser::table::IntermediateShift::with_fold(
                                    state,
                                    push,
                                    fold,
                                ),
                            ));
                    }
                    let nonterm_start = rows.shift_nonterm_offsets[i] as usize;
                    let nonterm_end = rows.shift_nonterm_offsets[i + 1] as usize;
                    let mut shift_goto_map_nonterm = Vec::with_capacity(
                        nonterm_end - nonterm_start,
                    );
                    for idx in nonterm_start..nonterm_end {
                        let val = rows.shift_nonterm_data[idx];
                        let nonterm = NonTerminals::from_usize((val & 0x7fff) as usize);
                        let state = ((val >> 15) & 0xffff) as usize;
                        let push = (val >> 31) != 0;
                        shift_goto_map_nonterm
                            .push((
                                nonterm,
                                ::rusty_lr::parser::table::IntermediateShift::new(
                                    state,
                                    push,
                                ),
                            ));
                    }
                    let reduce_start = rows.reduce_offsets[i] as usize;
                    let reduce_end = rows.reduce_offsets[i + 1] as usize;
                    let mut reduce_map = Vec::new();
                    let mut shift_first_terms = Vec::new();
                    let mut idx = reduce_start;
                    while idx < reduce_end {
                        let term_val = rows.reduce_data[idx];
                        let term_class = TerminalClasses::from_usize(
                            (term_val & 0x7fff) as usize,
                        );
                        if (term_val >> 31) != 0 {
                            shift_first_terms.push(term_class);
                        }
                        let len = rows.reduce_data[idx + 1] as usize;
                        let mut rules = Vec::with_capacity(len);
                        for r_idx in 0..len {
                            rules.push(rows.reduce_data[idx + 2 + r_idx] as usize);
                        }
                        reduce_map.push((term_class, rules));
                        idx += 2 + len;
                    }
                    let intermediate = ::rusty_lr::parser::state::IntermediateState {
                        shift_goto_map_term,
                        shift_goto_map_nonterm,
                        reduce_map,
                        shift_first_terms,
                        chain: None,
                        ruleset: Vec::new(),
                    };
                    state_rows.push(intermediate);
                }
                debug_assert_eq!(shift_term_fold_cursor, SHIFT_TERM_FOLDS.len());
                static CHAIN_STATE_META: &[u16] = &[81, 82, 2, 116, 117, 2];
                static CHAIN_STEPS: &[u16] = &[32768, 32799, 32768, 23];
                let mut chain_step_cursor = 0usize;
                for meta in CHAIN_STATE_META.chunks_exact(3) {
                    let state_idx = meta[0] as usize;
                    let target = meta[1] as usize;
                    let len = meta[2] as usize;
                    let mut steps = Vec::with_capacity(len);
                    for &raw in &CHAIN_STEPS[chain_step_cursor..chain_step_cursor + len]
                    {
                        let term_class = TerminalClasses::from_usize(
                            (raw & 0x7fff) as usize,
                        );
                        let push = (raw >> 15) != 0;
                        steps.push((term_class, push));
                    }
                    chain_step_cursor += len;
                    state_rows[state_idx].chain = Some(::rusty_lr::parser::state::IntermediateChain {
                        steps,
                        target,
                    });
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
        (5, 0, 0)
    }
    #[doc(hidden)]
    fn __rustylr_version() -> (usize, usize, usize) {
        (2, 0, 0)
    }
    #[doc(hidden)]
    fn __rusty_lr_version() -> (usize, usize, usize) {
        (5, 0, 0)
    }
}

// ==============================Generated Codes End===============================

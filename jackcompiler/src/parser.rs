use crate::tokenizer::*;
use std::{iter::Peekable, usize};

fn single_xml(code: &mut String, token: &Tokens) {
    match token {
        Tokens::Keyword(token) => *code = format!("{code}<keyword> {token} </keyword>\n"),
        Tokens::Symbol(token) => *code = format!("{code}<symbol> {token} </symbol>\n"),
        Tokens::IntegerConstant(token) => {
            *code = format!("{code}<integerConstant> {token} </integerConstant>\n")
        }
        Tokens::StringConstant(token) => {
            *code = format!("{code}<stringConstant> {token} </stringConstant>\n")
        }
        Tokens::Identifier(token) => *code = format!("{code}<identifier> {token} </identifier>\n"),
    }
}
pub struct ClassSyn {
    kw: Tokens,
    id: Tokens,
    st_class: Tokens,
    class_var_dec: Vec<ClassVarDec>,
    subroutin_dec: Vec<SubroutinDec>,
    end_class: Tokens,
}
impl ClassSyn {
    pub fn print(&self, code: &mut String) {
        //let mut code = String::new();
        *code = format!("{}<class>\n", code);
        single_xml(code, &self.kw);
        single_xml(code, &self.id);
        single_xml(code, &self.st_class);
        for ii in &self.class_var_dec {
            let classvardec = ii.clone();
            classvardec.print(code);
        }
        for subroutindec in &self.subroutin_dec {
            //let mut subroutindec = ii.clone();
            subroutindec.print(code);
        }
        single_xml(code, &self.end_class);
        *code = format!("{}</class>\n", code);
        //code = format!("{}{}\n",code);
    }
}
#[derive(Clone)]
pub enum CVDName {
    Static(Tokens),
    Field(Tokens),
}
impl CVDName {
    pub fn print(&self, code: &mut String) {
        match self {
            Self::Static(token) => single_xml(code, token),
            Self::Field(token) => single_xml(code, token),
        }
    }
}
#[derive(Clone)]
pub enum CVDType {
    Int(Tokens),
    Char(Tokens),
    Boolean(Tokens),
    ClassName(Tokens),
}
impl CVDType {
    pub fn print(&self, code: &mut String) {
        match self {
            Self::Int(token) => single_xml(code, token),
            Self::Char(token) => single_xml(code, token),
            Self::Boolean(token) => single_xml(code, token),
            Self::ClassName(token) => single_xml(code, token),
        }
    }
}
#[derive(Clone)]
pub struct ClassVarDec {
    static_or_field: CVDName,
    types: CVDType,
    name: Tokens,
    additional_name: Vec<(Tokens /*, */, Tokens /*name */)>,
    semi: Tokens,
}
impl ClassVarDec {
    pub fn print(&self, code: &mut String) {
        *code = format!("{}<classVarDec>\n", code);
        self.static_or_field.print(code);
        self.types.print(code);
        single_xml(code, &self.name);

        for ii in &self.additional_name {
            single_xml(code, &ii.0);
            single_xml(code, &ii.1);
        }
        single_xml(code, &self.semi);
        *code = format!("{}</classVarDec>\n", code);

        //code = format!("{}{}\n",code);
    }
}
#[derive(Clone)]
pub enum SubDName {
    Constructor(Tokens),
    Function(Tokens),
    Method(Tokens),
}

impl SubDName {
    pub fn print(&self, code: &mut String) {
        match self {
            Self::Constructor(token) => single_xml(code, token),
            Self::Function(token) => single_xml(code, token),
            Self::Method(token) => single_xml(code, token),
        }
    }
}
#[derive(Clone)]
pub enum SubDType {
    Void(Tokens),
    Type(CVDType),
}
impl SubDType {
    pub fn print(&self, code: &mut String) {
        match self {
            Self::Void(token) => single_xml(code, token),
            Self::Type(token) => {
                let cvdtype = token.clone();
                cvdtype.print(code);
            }
        }
    }
}
#[derive(Clone)]
pub struct SubroutinDec {
    c_f_m: SubDName,
    types: SubDType,
    subroutin_name: Tokens,
    param_open: Tokens,

    param: Option<(CVDType, Tokens)>,
    additional_param: Vec<(Tokens /*, */, CVDType, Tokens /*name */)>,
    param_close: Tokens,
    sub_body: SubroutinBody,
}
impl SubroutinDec {
    pub fn print(&self, code: &mut String) {
        *code = format!("{}<subroutineDec>\n", code);
        self.c_f_m.print(code);
        self.types.print(code);
        single_xml(code, &self.subroutin_name);
        single_xml(code, &self.param_open);
        *code = format!("{}<parameterList>\n", code);
        if let Some(param) = self.param.clone() {
            param.0.print(code);
            single_xml(code, &param.1);
        }
        for ii in &self.additional_param {
            let params = ii.clone();
            single_xml(code, &params.0);
            params.1.print(code);
            single_xml(code, &params.2);
        }
        *code = format!("{}</parameterList>\n", code);
        single_xml(code, &self.param_close);
        self.sub_body.print(code);
        *code = format!("{}</subroutineDec>\n", code);
    }
}
#[derive(Clone)]
pub struct SubroutinBody {
    starts: Tokens,
    class_var_dec: Vec<VarDec>,
    statements: Statements,
    ends: Tokens,
}
impl SubroutinBody {
    pub fn print(&self, code: &mut String) {
        *code = format!("{}<subroutineBody>\n", code);
        single_xml(code, &self.starts);
        for vardec in &self.class_var_dec {
            //let mut vardec = ii.clone();
            vardec.print(code);
        }
        self.statements.print(code);
        single_xml(code, &self.ends);
        *code = format!("{}</subroutineBody>\n", code);
    }
}
#[derive(Clone)]
pub struct VarDec {
    start_var: Tokens,
    types: CVDType,
    varname: Tokens,
    additional_name: Vec<(Tokens /*, */, Tokens /*name */)>,
    semi: Tokens,
}
impl VarDec {
    pub fn print(&self, code: &mut String) {
        *code = format!("{}<varDec>\n", code);
        single_xml(code, &self.start_var);
        self.types.print(code);
        single_xml(code, &self.varname);

        for ii in &self.additional_name {
            let params = ii.clone();
            single_xml(code, &params.0);
            single_xml(code, &params.1);
        }
        single_xml(code, &self.semi);
        *code = format!("{}</varDec>\n", code);
    }
}
#[derive(Clone)]
pub struct LetStatement {
    start_let: Tokens,
    varname: Tokens,
    index: Option<(Tokens, Expression, Tokens)>, //VarName 뒤에 []
    equal: Tokens,
    exp: Expression,
    semi: Tokens,
} //보류
impl LetStatement {
    pub fn print(&self, code: &mut String) {
        *code = format!("{}<letStatement>\n", code);
        single_xml(code, &self.start_let);
        single_xml(code, &self.varname);
        if let Some(indexs) = &self.index {
            //let mut express = indexs.1.clone();
            single_xml(code, &indexs.0);
            indexs.1.print(code);
            single_xml(code, &indexs.2);
        }
        single_xml(code, &self.equal);
        self.exp.print(code);
        single_xml(code, &self.semi);
        *code = format!("{}</letStatement>\n", code);
    }
}
#[derive(Clone)]
pub struct IfStatement {
    start_if: Tokens,
    st_exp: Tokens, //(
    exp: Expression,
    end_exp: Tokens,    //)
    st_if_rout: Tokens, //{
    if_rout: Vec<Statements>,
    end_if_rout: Tokens, //}
    else_rout: Option<ElseState>,
}
impl IfStatement {
    pub fn print(&self, code: &mut String) {
        *code = format!("{}<ifStatement>\n", code);
        single_xml(code, &self.start_if);
        single_xml(code, &self.st_exp);
        self.exp.print(code);
        single_xml(code, &self.end_exp);
        single_xml(code, &self.st_if_rout);
        for ifstate in &self.if_rout {
            //let mut ifstate = ii.clone();
            ifstate.print(code);
        }
        single_xml(code, &self.end_if_rout);
        if let Some(elsing) = &self.else_rout {
            let elsing = elsing.clone();
            elsing.print(code);
        }
        *code = format!("{}</ifStatement>\n", code);
    }
}
#[derive(Clone)]
pub struct ElseState {
    st_else: Tokens,
    st_else_rout: Tokens, //{
    else_rout: Vec<Statements>,
    end_else_rout: Tokens, //}
}
impl ElseState {
    pub fn print(&self, code: &mut String) {
        single_xml(code, &self.st_else);
        single_xml(code, &self.st_else_rout);
        for elsestate in &self.else_rout {
            //let mut elsestate = ii.clone();
            elsestate.print(code);
        }
        single_xml(code, &self.end_else_rout);
    }
}
#[derive(Clone)]
pub struct WhileStatement {
    start_while: Tokens,
    st_exp: Tokens, //(
    exp: Expression,
    end_exp: Tokens,       //)
    st_while_rout: Tokens, //{
    while_rout: Vec<Statements>,
    end_while_rout: Tokens, //}
}
impl WhileStatement {
    pub fn print(&self, code: &mut String) {
        *code = format!("{}<whileStatement>\n", code);
        single_xml(code, &self.start_while);
        single_xml(code, &self.st_exp);
        self.exp.print(code);
        single_xml(code, &self.end_exp);
        single_xml(code, &self.st_while_rout);
        for whilestate in &self.while_rout {
            //let mut whilestate = ii.clone();
            whilestate.print(code);
        }
        single_xml(code, &self.end_while_rout);
        *code = format!("{}</whileStatement>\n", code);
    }
}
#[derive(Clone)]
pub struct DoStatement {
    start_do: Tokens,
    subcall: SubroutinCall,
    semi: Tokens,
}
impl DoStatement {
    pub fn print(&self, code: &mut String) {
        *code = format!("{}<doStatement>\n", code);
        single_xml(code, &self.start_do);
        self.subcall.print(code);
        single_xml(code, &self.semi);
        *code = format!("{}</doStatement>\n", code);
    }
}
#[derive(Clone)]
pub struct ReturnStatement {
    start_return: Tokens,
    exp: Option<Expression>,
    semi: Tokens,
}
impl ReturnStatement {
    pub fn print(&self, code: &mut String) {
        *code = format!("{}<returnStatement>\n", code);
        single_xml(code, &self.start_return);
        if let Some(returning) = &self.exp {
            //let mut returning = returning.clone();
            returning.print(code);
        }
        single_xml(code, &self.semi);
        *code = format!("{}</returnStatement>\n", code);
    }
}
#[derive(Clone)]
pub struct Statements(Vec<Statement>);

impl Statements {
    pub fn print(&self, code: &mut String) {
        *code = format!("{}<statements>\n", code);
        let statements = self.0.clone();
        for state in statements {
            //let mut state = ii;
            state.print(code);
        }
        *code = format!("{}</statements>\n", code);
    }
}

#[derive(Clone)]
pub enum Statement {
    LetStatement(LetStatement),
    IfStatement(IfStatement),
    WhileStatement(WhileStatement),
    DoStatement(DoStatement),
    ReturnStatement(ReturnStatement),
}
impl Statement {
    pub fn print(&self, code: &mut String) {
        match self {
            Self::IfStatement(statement) => {
                statement.print(code);
            }
            Self::LetStatement(statement) => {
                statement.print(code);
            }
            Self::WhileStatement(statement) => {
                statement.print(code);
            }
            Self::DoStatement(statement) => {
                statement.print(code);
            }
            Self::ReturnStatement(statement) => {
                statement.print(code);
            }
        }
    }
}

#[derive(Clone)]
pub struct ExpressionList {
    expression: Option<Expression>,
    add_exp: Vec<(Tokens /*, */, Expression)>,
}
impl ExpressionList {
    pub fn print(&self, code: &mut String) {
        *code = format!("{}<expressionList>\n", code);

        if let Some(expression) = &self.expression {
            expression.print(code);
        }
        for ii in &self.add_exp {
            //let aa = ii.clone();
            single_xml(code, &ii.0);
            ii.1.print(code);
        }
        *code = format!("{}</expressionList>\n", code);
    }
}
#[derive(Clone)]
pub struct Expression {
    term: Term,
    additional_term: Vec<(Op /*, */, Term /*name */)>,
}
impl Expression {
    pub fn print(&self, code: &mut String) {
        *code = format!("{}<expression>\n", code);
        self.term.print(code);
        //let addition = self.additional_term.clone();
        for aa in &self.additional_term {
            aa.0.print(code);
            aa.1.print(code);
        }
        *code = format!("{}</expression>\n", code);
    }
}
#[derive(Clone)]
pub enum Term {
    IntegerConstant(Tokens),
    StringConstant(Tokens),
    KeywordConstant(Tokens),
    VarName(Tokens),
    VarNameExp(Box<VarNameExp>),
    SubroutinCall(Box<SubroutinCall>),
    IndexExp(Box<IndexExp>),
    UnaryOp(Tokens, Box<Term>),
}
impl Term {
    pub fn print(&self, code: &mut String) {
        *code = format!("{}<term>\n", code);
        match self {
            Self::IntegerConstant(token) => single_xml(code, token),
            Self::StringConstant(token) => single_xml(code, token),
            Self::KeywordConstant(token) => single_xml(code, token),
            Self::VarName(token) => single_xml(code, token),
            Self::VarNameExp(token) => {
                //let mut varnameexp = *token.clone();
                token.print(code);
            }
            Self::SubroutinCall(token) => {
                //let mut subcall = *token.clone();
                token.print(code);
            }
            Self::IndexExp(token) => {
                //let mut indexexp = *token.clone();
                token.print(code);
            }
            Self::UnaryOp(token, terms) => {
                single_xml(code, token);
                //let term = *terms.clone();
                terms.print(code);
            }
        }
        *code = format!("{}</term>\n", code);
    }
}
#[derive(Clone)]
pub struct Op(Tokens);
impl Op {
    pub fn print(&self, code: &mut String) {
        let token = &self.0;
        single_xml(code, token);
    }
}
// Plus(Tokens),
// Minus(Tokens),
// Mult(Tokens),
// Div(Tokens),
// And(Tokens),
// Or(Tokens),
// Bigger(Tokens),
// Smaller(Tokens),
// Equal(Tokens),

// pub enum UnaryOp {
//     Not(Tokens),
//     Minus(Tokens),
// }
#[derive(Clone)]
pub struct VarNameExp {
    varname: Tokens,
    st_index: Tokens,
    index: Expression,
    end_index: Tokens,
}
impl VarNameExp {
    pub fn print(&self, code: &mut String) {
        single_xml(code, &self.varname);
        single_xml(code, &self.st_index);
        self.index.print(code);
        single_xml(code, &self.end_index);
    }
}
#[derive(Clone)]
pub struct IndexExp {
    st_index: Tokens,
    index: Expression,
    end_index: Tokens,
}
impl IndexExp {
    pub fn print(&self, code: &mut String) {
        single_xml(code, &self.st_index);
        self.index.print(code);
        single_xml(code, &self.end_index);
    }
}
// pub enum KeywordConstant {
//     True(Tokens),
//     False(Tokens),
//     Null(Tokens),
//     This(Tokens),
// }
#[derive(Clone)]
pub enum SubroutinCall {
    NorSubCall(NorSubCall),
    MethodSubCall(MethodSubCall),
}
impl SubroutinCall {
    pub fn print(&self, code: &mut String) {
        //*code = format!("{}<subroutin>\n", code);
        match self {
            Self::NorSubCall(norsubcall) => {
                //let mut subcall = norsubcall.clone();
                norsubcall.print(code);
            }
            Self::MethodSubCall(methodsubcalll) => {
                //let mut subcall = methodsubcalll.clone();
                methodsubcalll.print(code);
            }
        }
    }
}
#[derive(Clone)]
pub struct NorSubCall {
    subname: Tokens,
    st_exp: Tokens, //(
    expression_list: ExpressionList,
    //add_exp: Vec<(Tokens, Expressions)>,
    end_exp: Tokens, //)
}
impl NorSubCall {
    pub fn print(&self, code: &mut String) {
        single_xml(code, &self.subname);
        single_xml(code, &self.st_exp);
        self.expression_list.print(code);
        single_xml(code, &self.end_exp);
    }
}
#[derive(Clone)]
pub struct MethodSubCall {
    name: Tokens,
    dot: Tokens, //.
    subname: Tokens,
    st_exp: Tokens, //(
    expression: ExpressionList,
    end_exp: Tokens, //)
}
impl MethodSubCall {
    pub fn print(&self, code: &mut String) {
        single_xml(code, &self.name);
        single_xml(code, &self.dot);
        single_xml(code, &self.subname);
        single_xml(code, &self.st_exp);
        self.expression.print(code);
        single_xml(code, &self.end_exp);
    }
}

///-------------------------------------------------------------------------------------------------------------------

pub fn parse_class(tokens: &mut Peekable<impl Iterator<Item = Tokens>>, indent: usize) -> ClassSyn {
    let _indent_str = "  ".repeat(indent);
    let token = tokens.peek();
    if let Some(k @ Tokens::Keyword(kw1)) = token
        && kw1 == "class"
    {
        println!("start");
        let kw = k.clone();

        tokens.next();

        let id;
        let token = tokens.peek();
        if let Some(t @ Tokens::Identifier(_)) = token {
            let t = t.clone();
            id = t;
            tokens.next();
        } else {
            panic!();
        }

        let mut class_var_dec = Vec::new();
        let mut subroutin_dec = Vec::new();
        let st_class = tokens.next().unwrap();
        let end_class;
        loop {
            let token = tokens.peek();
            if let Some(Tokens::Keyword(kw)) = token
                && (kw == "static" || kw == "field")
            {
                println!("cvd");
                class_var_dec.push(parse_cvd(tokens, indent + 1));
            } else if let Some(Tokens::Keyword(kw)) = token
                && (kw == "constructor" || kw == "function" || kw == "method")
            {
                subroutin_dec.push(parse_srd(tokens, indent + 1));
            } else if let Some(t @ Tokens::Symbol(end)) = token
                && end == "}"
            {
                let t = t.clone();
                tokens.next();
                end_class = t;

                break;
            }
        }
        let class = ClassSyn {
            kw: kw,
            id: id,
            st_class: st_class,
            class_var_dec: class_var_dec,
            subroutin_dec: subroutin_dec,
            end_class: end_class,
        };

        class

        //parse_identifier(tokens, indent + 1);
    } else {
        unreachable!();
    }
}
pub fn parse_cvd(
    tokens: &mut Peekable<impl Iterator<Item = Tokens>>,
    _indent: usize,
) -> ClassVarDec {
    let token = tokens.peek();
    if let Some(t @ Tokens::Keyword(kw)) = token
        && (kw == "static" || kw == "field")
    {
        println!("111");
        let kw = kw.clone();
        let t = t.clone();

        tokens.next();
        let static_or_field;
        let what_type;
        if kw == "static" {
            static_or_field = CVDName::Static(t);
        } else {
            static_or_field = CVDName::Field(t);
        }

        let token = tokens.peek();
        if let Some(tp @ Tokens::Keyword(types)) = token {
            let tp = tp.clone();
            let types = types.clone();
            tokens.next();
            if types == "int" {
                what_type = CVDType::Int(tp);
            } else if types == "char" {
                what_type = CVDType::Char(tp);
            } else if types == "boolean" {
                what_type = CVDType::Boolean(tp);
            } else {
                panic!();
            }
        } else if let Some(tp @ Tokens::Identifier(_)) = token {
            let tp = tp.clone();
            tokens.next();
            what_type = CVDType::ClassName(tp);
        } else {
            panic!();
        }

        let token = tokens.peek();
        let id_name;
        let mut ad_names = Vec::new();
        let semi;
        println!("222");
        if let Some(name @ Tokens::Identifier(_)) = token {
            id_name = name.clone();
            tokens.next();
            loop {
                println!("333");
                let token = tokens.peek().unwrap();
                if let t @ Tokens::Symbol(point) = token
                    && point == ","
                {
                    let t = t.clone();
                    tokens.next();
                    let add_name = tokens.next().clone().unwrap();
                    let add_name = add_name.clone();
                    ad_names.push((t, add_name));
                } else {
                    break;
                }
            }
            let token = tokens.peek().clone().unwrap();
            if let sem @ Tokens::Symbol(end) = token
                && end == ";"
            {
                semi = Some(sem.clone());
                tokens.next();
            } else {
                panic!();
            }
        } else {
            panic!()
        }
        let semi = semi.unwrap();
        let cvd = ClassVarDec {
            static_or_field: static_or_field,
            types: what_type,
            name: id_name,
            additional_name: ad_names,
            semi: semi,
        };
        cvd
    } else {
        unreachable!()
    }
}

pub fn parse_srd(
    tokens: &mut Peekable<impl Iterator<Item = Tokens>>,
    indent: usize,
) -> SubroutinDec {
    let token = tokens.peek();
    if let Some(t @ Tokens::Keyword(kw)) = token
        && (kw == "constructor" || kw == "function" || kw == "method")
    {
        let kw = kw.clone();
        let t = t.clone();

        tokens.next();
        let subname;
        let what_type;
        if kw == "constructor" {
            subname = SubDName::Constructor(t);
        } else if kw == "function" {
            subname = SubDName::Function(t);
        } else {
            subname = SubDName::Method(t);
        }

        let token = tokens.peek();
        if let Some(tp @ Tokens::Keyword(types)) = token {
            let tp = tp.clone();
            let types = types.clone();
            tokens.next();
            if types == "int" {
                what_type = SubDType::Type(CVDType::Int(tp));
            } else if types == "char" {
                what_type = SubDType::Type(CVDType::Char(tp));
            } else if types == "boolean" {
                what_type = SubDType::Type(CVDType::Boolean(tp));
            } else {
                what_type = SubDType::Void(tp);
            }
        } else if let Some(tp @ Tokens::Identifier(_)) = token {
            let tp = tp.clone();
            tokens.next();
            what_type = SubDType::Type(CVDType::ClassName(tp));
        } else {
            panic!();
        }

        let sub_name;
        let token = tokens.peek();
        if let Some(name @ Tokens::Identifier(_)) = token {
            let name = name.clone();
            tokens.next();
            sub_name = name;
        } else {
            panic!();
        }
        let token = tokens.peek();
        let opener;
        if let Some(open @ Tokens::Symbol(start)) = token
            && start == "("
        {
            let open = open.clone();
            tokens.next();
            opener = open;
        } else {
            panic!();
        }
        let closer;
        let mut param = None;
        let mut ad_params = Vec::new();
        let token = tokens.peek().clone().unwrap();
        if let sem @ Tokens::Symbol(end) = token
            && end == ")"
        {
            closer = sem.clone();
            tokens.next();
        } else {
            let param_type = types(tokens);

            let token = tokens.peek();
            if let Some(name @ Tokens::Identifier(_)) = token {
                param = Some((param_type, name.clone()));
                tokens.next();
                loop {
                    let token = tokens.peek().unwrap();
                    if let t @ Tokens::Symbol(point) = token
                        && point == ","
                    {
                        let t = t.clone();
                        tokens.next();
                        let addparamtype = types(tokens);
                        let add_name = tokens.next().clone().unwrap();
                        let add_name = add_name.clone();
                        ad_params.push((t, addparamtype, add_name));
                        let token = tokens.peek().clone().unwrap();
                        if let sem @ Tokens::Symbol(end) = token
                            && end == ")"
                        {
                            closer = sem.clone();
                            tokens.next();
                            break;
                        }
                    }
                }
            } else {
                panic!();
            }
        }

        let subbody = parse_subbody(tokens, indent);

        let srd = SubroutinDec {
            c_f_m: subname,
            types: what_type,
            subroutin_name: sub_name,
            param_open: opener,
            param: param,
            additional_param: ad_params,
            param_close: closer,
            sub_body: subbody,
        };
        srd
    } else {
        unreachable!()
    }
}
fn types(tokens: &mut Peekable<impl Iterator<Item = Tokens>>) -> CVDType {
    let param_type;
    let token = tokens.peek();
    if let Some(tp @ Tokens::Keyword(types)) = token {
        let tp = tp.clone();
        let types = types.clone();
        tokens.next();
        if types == "int" {
            param_type = CVDType::Int(tp);
        } else if types == "char" {
            param_type = CVDType::Char(tp);
        } else if types == "boolean" {
            param_type = CVDType::Boolean(tp);
        } else {
            panic!();
        }
    } else if let Some(tp @ Tokens::Identifier(_)) = token {
        let tp = tp.clone();
        tokens.next();
        param_type = CVDType::ClassName(tp);
    } else {
        panic!();
    }
    param_type
}
pub fn parse_subbody(
    tokens: &mut Peekable<impl Iterator<Item = Tokens>>,
    indent: usize,
) -> SubroutinBody {
    let st_state;
    let end_state;
    let mut vardecs = Vec::new();
    let token = tokens.peek();
    if let Some(t @ Tokens::Symbol(sym)) = token
        && sym == "{"
    {
        st_state = t.clone();
        tokens.next();
        loop {
            let token = tokens.peek();
            if let Some(Tokens::Keyword(sym)) = token
                && sym == "var"
            {
                vardecs.push(parse_var(tokens, indent));
            } else {
                break;
            }
        }
        let statements = parse_statements(tokens, indent);
        let token = tokens.peek();
        println!("{:?}", token);
        if let Some(t @ Tokens::Symbol(sym)) = token
            && sym == "}"
        {
            end_state = t.clone();
            tokens.next();
        } else {
            panic!()
        }
        let subbody = SubroutinBody {
            starts: st_state,
            class_var_dec: vardecs,
            statements: statements,
            ends: end_state,
        };
        subbody
    } else {
        panic!();
    }
}

pub fn parse_var(tokens: &mut Peekable<impl Iterator<Item = Tokens>>, _indent: usize) -> VarDec {
    let token = tokens.peek();
    if let Some(t @ Tokens::Keyword(kw)) = token
        && (kw == "var")
    {
        //let kw = kw.clone();
        let t = t.clone();

        tokens.next();
        let var = t;
        let what_type;

        let token = tokens.peek();
        if let Some(tp @ Tokens::Keyword(types)) = token {
            let tp = tp.clone();
            let types = types.clone();
            tokens.next();
            if types == "int" {
                what_type = CVDType::Int(tp);
            } else if types == "char" {
                what_type = CVDType::Char(tp);
            } else if types == "boolean" {
                what_type = CVDType::Boolean(tp);
            } else {
                panic!();
            }
        } else if let Some(tp @ Tokens::Identifier(_)) = token {
            let tp = tp.clone();
            tokens.next();
            what_type = CVDType::ClassName(tp);
        } else {
            panic!();
        }

        let token = tokens.peek();
        let id_name;
        let mut ad_names = Vec::new();
        let semi;
        if let Some(name @ Tokens::Identifier(_)) = token {
            id_name = name.clone();
            tokens.next();
            loop {
                let token = tokens.peek().unwrap();
                if let t @ Tokens::Symbol(point) = token
                    && point == ","
                {
                    let t = t.clone();
                    tokens.next();
                    let add_name = tokens.next().clone().unwrap();
                    //let add_name = add_name.clone();
                    ad_names.push((t, add_name));
                } else {
                    break;
                }
            }
            let token = tokens.peek().clone().unwrap();
            if let sem @ Tokens::Symbol(end) = token
                && end == ";"
            {
                semi = sem.clone();
                tokens.next();
            } else {
                panic!();
            }
        } else {
            panic!()
        }
        let vd = VarDec {
            start_var: var,
            types: what_type,
            varname: id_name,
            additional_name: ad_names,
            semi: semi,
        };

        vd
    } else {
        unreachable!();
    }
}

pub fn parse_statements(
    tokens: &mut Peekable<impl Iterator<Item = Tokens>>,
    indent: usize,
) -> Statements {
    let mut statements = Vec::new();
    while let Some(statement) = parse_statement(tokens, indent) {
        statements.push(statement);
    }
    let statements = Statements(statements);
    statements
}

pub fn parse_statement(
    tokens: &mut Peekable<impl Iterator<Item = Tokens>>,
    indent: usize,
) -> Option<Statement> {
    let token = tokens.peek();
    if let Some(Tokens::Keyword(kw)) = token {
        let kw = kw.clone();

        if kw == "let" {
            return Some(Statement::LetStatement(parse_let(tokens, indent)));
        } else if kw == "if" {
            return Some(Statement::IfStatement(parse_if(tokens, indent)));
        } else if kw == "while" {
            return Some(Statement::WhileStatement(parse_while(tokens, indent)));
        } else if kw == "return" {
            return Some(Statement::ReturnStatement(parse_return(tokens, indent)));
        } else if kw == "do" {
            return Some(Statement::DoStatement(parse_do(tokens, indent)));
        }
    }
    None
}
pub fn parse_do(tokens: &mut Peekable<impl Iterator<Item = Tokens>>, indent: usize) -> DoStatement {
    let token = tokens.peek();
    if let Some(t @ Tokens::Keyword(kw)) = token
        && kw == "do"
    {
        let subcall;
        let doing = t.clone();
        tokens.next();
        let token = tokens.peek();
        if let Some(t @ Tokens::Identifier(_)) = token {
            let kw = t.clone();
            tokens.next();
            let token = tokens.peek();
            if let Some(symbol @ Tokens::Symbol(sym)) = token
                && sym == "."
            {
                let symbol = symbol.clone();
                tokens.next();
                let token = tokens.peek();
                if let Some(t @ Tokens::Identifier(_)) = token {
                    let func = t.clone();
                    tokens.next();
                    let token = tokens.peek();
                    if let Some(t @ Tokens::Symbol(sym)) = token {
                        let start = t.clone();
                        let sym = sym.clone();

                        tokens.next();
                        if sym == "(" {
                            let exp = parse_expresslist(tokens, indent);
                            let token = tokens.peek();
                            if let Some(t1 @ Tokens::Symbol(sym)) = token
                                && sym == ")"
                            {
                                let end = t1.clone();
                                tokens.next();
                                let method = MethodSubCall {
                                    name: kw,
                                    dot: symbol.clone(),
                                    subname: func,
                                    st_exp: start,
                                    expression: exp,
                                    end_exp: end,
                                };
                                subcall = SubroutinCall::MethodSubCall(method);
                            } else {
                                panic!();
                            }
                        } else {
                            panic!();
                        }
                    } else {
                        panic!()
                    }
                } else {
                    panic!();
                }
            } else {
                let token = tokens.peek();
                if let Some(t @ Tokens::Symbol(sym)) = token
                    && sym == "("
                {
                    let start = t.clone();
                    //let sym = sym.clone();

                    tokens.next();

                    let exp = parse_expresslist(tokens, indent);
                    let token = tokens.peek();
                    if let Some(t1 @ Tokens::Symbol(sym)) = token
                        && sym == ")"
                    {
                        let end = t1.clone();
                        tokens.next();

                        let method = NorSubCall {
                            subname: kw,

                            st_exp: start,
                            expression_list: exp,
                            end_exp: end,
                        };
                        subcall = SubroutinCall::NorSubCall(method);
                    } else {
                        panic!();
                    }
                } else {
                    panic!()
                }
            }
        } else {
            panic!()
        }
        let token = tokens.peek();
        if let Some(t @ Tokens::Symbol(semi)) = token
            && semi == ";"
        {
            let semi = t.clone();
            tokens.next();
            let dostate = DoStatement {
                start_do: doing,
                subcall: subcall,
                semi: semi,
            };
            return dostate;
        } else {
            panic!()
        }
    } else {
        panic!()
    }
}

pub fn parse_let(
    tokens: &mut Peekable<impl Iterator<Item = Tokens>>,
    indent: usize,
) -> LetStatement {
    let token = tokens.peek();

    if let Some(t @ Tokens::Keyword(kw)) = token
        && (kw == "let")
    {
        let kw = t.clone();
        tokens.next();
        let varname;
        let token = tokens.peek();
        if let Some(name @ Tokens::Identifier(_)) = token {
            varname = name.clone();
            tokens.next();
        } else {
            unreachable!()
        }
        let token = tokens.peek();

        let indexing;
        if let Some(st @ Tokens::Symbol(sym)) = token
            && sym == "["
        {
            let st_index = st.clone();
            tokens.next();
            let index = parse_express(tokens, indent); //expression 함수 호출
            let token = tokens.peek();
            if let Some(end @ Tokens::Symbol(sym)) = token
                && sym == "]"
            {
                let end_index = end.clone();
                tokens.next();
                indexing = Some((st_index, index, end_index));
            } else {
                panic!();
            }
        } else {
            indexing = None;
        }
        let equal;
        let token = tokens.peek();
        if let Some(t @ Tokens::Symbol(equ)) = token
            && equ == "="
        {
            let t = t.clone();
            equal = t;
            tokens.next();
        } else {
            unreachable!()
        }

        let exp = parse_express(tokens, indent); //expression 함수 호출
        let semi;
        let token = tokens.peek();

        if let Some(t @ Tokens::Symbol(equ)) = token
            && equ == ";"
        {
            let t = t.clone();
            semi = t;
            tokens.next();
        } else {
            unreachable!()
        }
        let letstate = LetStatement {
            start_let: kw,
            varname: varname,
            index: indexing,
            equal: equal,
            exp: exp,
            semi: semi,
        };
        letstate
    } else {
        unreachable!();
    }
}

pub fn parse_if(tokens: &mut Peekable<impl Iterator<Item = Tokens>>, indent: usize) -> IfStatement {
    let token = tokens.peek();

    if let Some(t @ Tokens::Keyword(kw)) = token
        && (kw == "if")
    {
        let kw = t.clone();
        let st_exp;
        let end_exp;
        let exp;
        let st_state;
        let end_state;
        let statement;
        let mut if_roots = Vec::new();
        tokens.next();
        let token = tokens.peek();
        if let Some(t @ Tokens::Symbol(sym)) = token
            && sym == "("
        {
            st_exp = t.clone();
            tokens.next();

            exp = parse_express(tokens, indent);
            let token = tokens.peek();
            if let Some(t @ Tokens::Symbol(sym)) = token
                && sym == ")"
            {
                end_exp = t.clone();
                tokens.next();
                let token = tokens.peek();
                if let Some(t @ Tokens::Symbol(sym)) = token
                    && sym == "{"
                {
                    st_state = t.clone();
                    tokens.next();
                    statement = parse_statements(tokens, indent);
                    if_roots.push(statement);
                    //statement 반복
                    let token = tokens.peek();
                    if let Some(t @ Tokens::Symbol(sym)) = token
                        && sym == "}"
                    {
                        end_state = t.clone();
                        tokens.next();
                    } else {
                        panic!()
                    }
                } else {
                    panic!()
                }
            } else {
                panic!()
            }
        } else {
            panic!()
        }
        let else_rout = parse_else(tokens, indent);
        let ifstate = IfStatement {
            start_if: kw,
            st_exp: st_exp,
            exp: exp,
            end_exp: end_exp,
            st_if_rout: st_state,
            if_rout: if_roots,
            end_if_rout: end_state,
            else_rout: else_rout, //else문 만들기
        };
        ifstate
    } else {
        panic!();
    }
}

pub fn parse_else(
    tokens: &mut Peekable<impl Iterator<Item = Tokens>>,
    indent: usize,
) -> Option<ElseState> {
    let token = tokens.peek();
    if let Some(t @ Tokens::Keyword(kw)) = token
        && (kw == "else")
    {
        let kw = t.clone();
        let st_state;
        let statement;
        let end_state;
        let mut else_roots = Vec::new();
        tokens.next();
        let token = tokens.peek();
        if let Some(t @ Tokens::Symbol(sym)) = token
            && sym == "{"
        {
            st_state = t.clone();
            tokens.next();
            statement = parse_statements(tokens, indent);
            else_roots.push(statement);
            //statement 반복
            let token = tokens.peek();
            if let Some(t @ Tokens::Symbol(sym)) = token
                && sym == "}"
            {
                end_state = t.clone();
                tokens.next();
            } else {
                panic!();
            }
        } else {
            panic!();
        }
        let elsestate = ElseState {
            st_else: kw,
            st_else_rout: st_state,
            else_rout: else_roots,
            end_else_rout: end_state,
        };
        Some(elsestate)
    } else {
        None
    }
}

pub fn parse_while(
    tokens: &mut Peekable<impl Iterator<Item = Tokens>>,
    indent: usize,
) -> WhileStatement {
    let token = tokens.peek();

    if let Some(t @ Tokens::Keyword(kw)) = token
        && (kw == "while")
    {
        let kw = t.clone();
        let st_exp;
        let end_exp;
        let exp;
        let st_state;
        let end_state;
        let statement;
        let mut while_roots = Vec::new();
        tokens.next();
        let token = tokens.peek();
        if let Some(t @ Tokens::Symbol(sym)) = token
            && sym == "("
        {
            st_exp = t.clone();
            tokens.next();

            exp = parse_express(tokens, indent);
            let token = tokens.peek();
            if let Some(t @ Tokens::Symbol(sym)) = token
                && sym == ")"
            {
                end_exp = t.clone();
                tokens.next();
                let token = tokens.peek();
                if let Some(t @ Tokens::Symbol(sym)) = token
                    && sym == "{"
                {
                    st_state = t.clone();
                    tokens.next();
                    statement = parse_statements(tokens, indent);
                    while_roots.push(statement);
                    //statement 반복
                    let token = tokens.peek();
                    if let Some(t @ Tokens::Symbol(sym)) = token
                        && sym == "}"
                    {
                        end_state = t.clone();
                        tokens.next();
                    } else {
                        panic!()
                    }
                } else {
                    panic!()
                }
            } else {
                panic!()
            }
        } else {
            panic!()
        }
        let while_state = WhileStatement {
            start_while: kw,
            st_exp: st_exp,
            exp: exp,
            end_exp: end_exp,
            st_while_rout: st_state,
            while_rout: while_roots,
            end_while_rout: end_state,
        };
        while_state
    } else {
        panic!();
    }
}

pub fn parse_return(
    tokens: &mut Peekable<impl Iterator<Item = Tokens>>,
    indent: usize,
) -> ReturnStatement {
    let token = tokens.peek();
    if let Some(t @ Tokens::Keyword(kw)) = token
        && (kw == "return")
    {
        let kw = t.clone();
        let semi;
        tokens.next();
        let exp;
        let token = tokens.peek();
        if let Some(t @ Tokens::Symbol(sym)) = token
            && sym == ";"
        {
            exp = None;
            semi = t.clone();
            tokens.next();
        } else {
            exp = Some(parse_express(tokens, indent));
            let token = tokens.peek();
            if let Some(t @ Tokens::Symbol(sym)) = token
                && sym == ";"
            {
                semi = t.clone();
                tokens.next();
            } else {
                panic!();
            }
        }
        let returnstate = ReturnStatement {
            start_return: kw,
            exp: exp,
            semi: semi,
        };
        returnstate
    } else {
        panic!();
    }
}

pub fn parse_express(
    tokens: &mut Peekable<impl Iterator<Item = Tokens>>,
    indent: usize,
) -> Expression {
    let term = parse_term(tokens, indent);
    let mut terms = Vec::new();
    loop {
        let token = tokens.peek();
        if let Some(t @ Tokens::Symbol(sym)) = token
            && ["+", "-", "*", "/", "&", "|", "<", ">", "="].contains(&sym.as_str())
        {
            let t = t.clone();
            let op = Op(t);
            tokens.next();
            let add_term = parse_term(tokens, indent);
            terms.push((op, add_term));
        } else {
            break;
        }
    }
    let exp = Expression {
        term: term,
        additional_term: terms,
    };
    exp
}

pub fn parse_expresslist(
    tokens: &mut Peekable<impl Iterator<Item = Tokens>>,
    indent: usize,
) -> ExpressionList {
    let token = tokens.peek();
    if let Some(Tokens::Symbol(sym)) = token
        && sym == ")"
    {
        return ExpressionList {
            expression: None,
            add_exp: Vec::new(),
        };
    }
    let exp = parse_express(tokens, indent);
    let mut exps = Vec::new();
    loop {
        let token = tokens.peek();
        if let Some(t @ Tokens::Symbol(sym)) = token
            && sym == ","
        {
            let t = t.clone();

            tokens.next();
            let add_exp = parse_express(tokens, indent);
            exps.push((t, add_exp));
        } else {
            break;
        }
    }
    let exp = ExpressionList {
        expression: Some(exp),
        add_exp: exps,
    };
    exp
}

pub fn parse_term(tokens: &mut Peekable<impl Iterator<Item = Tokens>>, indent: usize) -> Term {
    let token = tokens.peek();
    if let Some(t @ Tokens::IntegerConstant(_)) = token {
        let t = t.clone();
        tokens.next();
        return Term::IntegerConstant(t);
    } else if let Some(t @ Tokens::StringConstant(_)) = token {
        let t = t.clone();
        tokens.next();
        return Term::StringConstant(t);
    } else if let Some(t @ Tokens::Keyword(_)) = token {
        let t = t.clone();
        tokens.next();
        return Term::KeywordConstant(t);
    } else if let Some(t @ Tokens::Identifier(_)) = token {
        //subroutin call, varName, varName[] 3가지 케이스
        let kw = t.clone();
        tokens.next();
        let token = tokens.peek();
        if let Some(symbol @ Tokens::Symbol(sym)) = token {
            //let start = t.clone();
            let symbol = symbol.clone();
            let sym = sym.clone();
            println!("{}", sym);

            if sym == "(" {
                tokens.next();
                let exp = parse_expresslist(tokens, indent);

                let token = tokens.peek();
                if let Some(t @ Tokens::Symbol(sym)) = token
                    && sym == ")"
                {
                    let end = t.clone();
                    tokens.next();
                    let normal = NorSubCall {
                        subname: kw,
                        st_exp: symbol,
                        expression_list: exp,
                        end_exp: end,
                    };
                    let subcall = Box::new(SubroutinCall::NorSubCall(normal));
                    return Term::SubroutinCall(subcall);
                } else {
                    panic!();
                }
            } else if sym == "." {
                tokens.next();
                let token = tokens.peek();
                if let Some(t @ Tokens::Identifier(_)) = token {
                    let func = t.clone();
                    tokens.next();
                    let token = tokens.peek();
                    if let Some(t @ Tokens::Symbol(sym)) = token {
                        let start = t.clone();
                        let sym = sym.clone();

                        tokens.next();
                        if sym == "(" {
                            let exp = parse_expresslist(tokens, indent);
                            let token = tokens.peek();
                            if let Some(t1 @ Tokens::Symbol(sym)) = token
                                && sym == ")"
                            {
                                let end = t1.clone();
                                tokens.next();
                                let method = MethodSubCall {
                                    name: kw,
                                    dot: symbol,
                                    subname: func,
                                    st_exp: start,
                                    expression: exp,
                                    end_exp: end,
                                };
                                let subcall = Box::new(SubroutinCall::MethodSubCall(method));
                                return Term::SubroutinCall(subcall);
                            } else {
                                panic!();
                            }
                        } else {
                            panic!();
                        }
                    } else {
                        panic!()
                    }
                } else {
                    panic!();
                }
            } else if sym == "[" {
                tokens.next();
                let exp = parse_express(tokens, indent);
                let token = tokens.peek();
                if let Some(t @ Tokens::Symbol(sym)) = token
                    && sym == "]"
                {
                    let end = t.clone();
                    tokens.next();
                    let varnameexp = Box::new(VarNameExp {
                        varname: kw,
                        st_index: symbol,
                        index: exp,
                        end_index: end,
                    });
                    return Term::VarNameExp(varnameexp);
                } else {
                    panic!();
                }
            } else {
                return Term::VarName(kw);
            }
        } else {
            return Term::VarName(kw);
        }
    } else if let Some(t @ Tokens::Symbol(sym)) = token {
        let t = t.clone();
        let sym = sym.clone();
        println!("{}", sym);
        tokens.next();
        if ["-", "~"].contains(&sym.as_str()) {
            let term2 = Box::new(parse_term(tokens, indent));

            return Term::UnaryOp(t, term2);
        } else if sym == "(" {
            let exp = parse_express(tokens, indent);
            let token = tokens.peek();
            if let Some(t1 @ Tokens::Symbol(sym2)) = token
                && sym2 == ")"
            {
                let t1 = t1.clone();
                tokens.next();
                let index_exp = Box::new(IndexExp {
                    st_index: t,
                    index: exp,
                    end_index: t1,
                });
                return Term::IndexExp(index_exp);
            } else {
                panic!()
            }
        } else {
            panic!();
        }
        //(expression) ,op, unaryOp
    } else {
        unreachable!();
    }
}

// pub fn parse_op(tokens: &mut Peekable<impl Iterator<Item = Tokens>>,
//     indent: usize,)
// {
//     let token = tokens.peek();
//     if let Some(t @ Tokens::Symbol(sym))= token {
//         let t = t.clone();
//     }
//     // if ["+","-","*","/","&","|","<",">","="].contains(&sym.as_str()) {
//     //         term = parse_op(tokens, indent);

//     //     }
// }

pub fn parser(code: &mut String, tokens: Vec<Tokens>) {
    //let mut tap = Vec::<String>::new();
    let indent = 0;
    let mut tokens = tokens
        .into_iter()
        .inspect(|t| println!("----------{:?}", t))
        .peekable();
    let class = parse_class(&mut tokens, indent);
    class.print(code);
}

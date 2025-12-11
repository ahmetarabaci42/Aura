use chumsky::prelude::*;
use crate::ast::{Expr, Stmt, Function, Program, Op};
use crate::lexer::Token;

pub fn parser() -> impl Parser<Token, Program, Error = Simple<Token>> {
    let ident = select! { Token::Ident(i) => i };
    let int = select! { Token::Int(n) => n };

    let expr = recursive(|expr| {
        let atom = int.map(Expr::Number)
            .or(ident.map(Expr::Variable))
            .or(expr.clone().delimited_by(just(Token::LParen), just(Token::RParen)));
        
        let call = ident
            .then(expr.clone().separated_by(just(Token::Comma)).allow_trailing().delimited_by(just(Token::LParen), just(Token::RParen)))
            .map(|(f, args)| Expr::Call(f, args));
        
        // Priority: Call -> Atom (variable/int)
        // Wait, call needs to verify it handles `ident` correctly. 
        // `ident` matches `Variable`. `ident (...)` matches call.
        // We should try Parse Call first, if fail, parse Variable.
        let atom = call.or(atom);

        let product = atom.clone()
            .then(just(Token::Star).to(Op::Mul).or(just(Token::Slash).to(Op::Div))
                .then(atom)
                .repeated())
            .foldl(|lhs, (op, rhs)| Expr::BinaryOp(Box::new(lhs), op, Box::new(rhs)));

        let sum = product.clone()
            .then(just(Token::Plus).to(Op::Add).or(just(Token::Minus).to(Op::Sub))
                .then(product)
                .repeated())
            .foldl(|lhs, (op, rhs)| Expr::BinaryOp(Box::new(lhs), op, Box::new(rhs)));

        sum
    });

    let stmt = just(Token::Let)
        .ignore_then(ident)
        .then_ignore(just(Token::Eq))
        .then(expr.clone())
        .then_ignore(just(Token::Semi))
        .map(|(name, val)| Stmt::Let(name, val))
        .or(expr.clone().then_ignore(just(Token::Semi)).map(Stmt::Expr));

    let block = stmt.repeated()
        .delimited_by(just(Token::LBrace), just(Token::RBrace));

    let function = just(Token::Fn)
        .ignore_then(ident)
        .then_ignore(just(Token::LParen)) // Currently only empty args support in V1
        .then_ignore(just(Token::RParen))
        .then(block)
        .map(|(name, body)| Function { name, body });

    function.repeated().map(|functions| Program { functions })
        .then_ignore(end())
}

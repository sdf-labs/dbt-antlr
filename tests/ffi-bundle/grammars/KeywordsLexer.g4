// The lexer of KeywordsParser.g4. For `antlr_lex`, it has a second mode, a
// hidden channel and a custom channel, an action that replaces the token
// text, and an action that panics.
lexer grammar KeywordsLexer;

channels { DIRECTIVES }

CLASS  : 'class' ;
LAMBDA : 'lambda' ;
BOOM   : 'boom' ;
// An early end of input: the token has text, but its type is EOF.
END    : 'end' -> type(EOF) ;
ID     : [a-z]+ ;
WS     : [ \t\r\n]+ -> skip ;
COMMENT   : '//' ~[\n]* -> channel(HIDDEN) ;
DIRECTIVE : '#' ~[\n]* -> channel(DIRECTIVES) ;
CRASH  : '!' { panic!("crash"); } ;
OPEN   : '"' -> pushMode(QUOTED) ;

mode QUOTED;
CLOSE  : '"' -> popMode ;
// The text of an escape sequence is the escaped character.
ESCAPE : '\\' . { let text = recog.get_text()[1..].to_owned(); recog.set_text(text); } ;
TEXT   : ~["\\]+ ;

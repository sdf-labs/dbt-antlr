// Witness for the deferred error sync of generated parsers (issue #128). A
// block syncs only on a cold path: a failed prediction, the default arm of an
// LL(1) match, or a skip or loop exit on a token outside the follow set. The
// recovery must match the eager `sync` of ANTLR4 in all parser modes:
// - `loops`: bounded loops delete or skip stray tokens and continue, and
//   rule-trailing loops (`trailStar`, `trailPlus`) never sync. A `(...)+`
//   block syncs at its block start before the first iteration.
// - `blocks`: alternative and optional blocks delete one stray token before
//   the prediction. A prediction that fails after one valid token keeps its
//   no viable alternative error (`dfaAlt` on `a + ;`).
// - `skipped`: a mismatch after a skipped optional subrule expects the tokens
//   of that subrule, also through rules without tokens and nested rules.
grammar DeferredSync;

loops
    : 'L1' ll1Star EOF
    | 'L2' ll1Plus EOF
    | 'L3' trailStar EOF
    | 'L4' trailPlus EOF
    | 'L5' dfaStar EOF
    | 'L6' dfaPlus EOF
    | 'L7' altPlus EOF
    | 'L8' altStar EOF
    ;

ll1Star : '(' ID* ')' ;
ll1Plus : '(' ID+ ')' ;
trailStar : ID* ;
trailPlus : ID+ ;
dfaStar : '(' ('a' 'b')* 'a' 'c' ')' ;
dfaPlus : '(' ('a' 'b')+ 'a' 'c' ')' ;
altPlus : '(' ('a' ID | 'b' ID)+ ')' ;
altStar : '(' ('a' ID | 'b' ID)* ')' ;

blocks
    : 'B1' ll1Alt EOF
    | 'B2' dfaAlt EOF
    | 'B3' ll1Opt EOF
    | 'B4' ll1OptSingle EOF
    | 'B5' dfaOpt EOF
    | 'B6' expr ';' EOF
    ;

ll1Alt : ('a' ID | 'b' ID) ';' ;
dfaAlt : ('a' 'b' | 'a' 'c' | 'd' 'e') ';' ;
ll1Opt : '(' ('a' ID | 'b' ID)? ')' ;
ll1OptSingle : '(' ('a' ID)? ')' ;
dfaOpt : '(' ('a' 'b')? 'a' 'c' ')' ;
expr : expr '+' expr | '(' expr ')' | ID ;

skipped
    : 'K1' termOpt ';' EOF
    | 'K2' outerOpt ';' EOF
    | 'K3' sibOne sibTwo ';' EOF
    | 'K4' sibTwo ';' EOF
    | 'K5' termOpt 'd' ';' EOF
    | 'K6' 'a' 'b'? ';' EOF
    | 'K7' ambigTerm ';' EOF
    | 'K8' samePostTerm ';' EOF
    | 'K9' trailStar ';' EOF
    | 'K10' conjuredTerm ';' EOF
    | 'K11' sibTwo reqTerm ';' EOF
    | 'K12' ambigEmpty ';' EOF
    | 'K13' optPre nestedReq ';' EOF
    ;

termOpt : 'a' 'b'? ;
outerOpt : innerOpt 'b'? ;
innerOpt : 'a' 'c'? ;
sibOne : 'a' 'b'? ;
sibTwo : 'c'? ;
ambigTerm : 'd' 'a' 'b'? | 'e' 'a' 'c'? ;
samePostTerm : ('d' 'a' | 'e' 'a') 'b'? ;
conjuredTerm : 'd' 'a' 'b'? ;
reqTerm : 'a' 'b'? ;
ambigEmpty : 'd' 'a' leadOpt | 'e' 'a' ;
leadOpt : 'b'? sibTwo ;
optPre : 'd'? ;
optE : 'e'? ;
nestedReq : optE sibTwo reqTerm ;

ID : [f-z]+ ;
WS : [ \t\r\n]+ -> skip ;

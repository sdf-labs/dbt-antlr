// Element labels of each kind for the C ABI tests (tests/labels.rs) and the
// Python tests. The grammar has token, set, `~` set, EOF, rule, and list
// labels, in a plain rule, in labeled alternatives, in a left-recursive rule,
// and in a rule with an argument. Some labels are optional, and some have
// keyword names. Some context fields are not labels: the field of the last
// value of a list label, and the field of `$ID` in an action. The getter of
// the rule `property` comes before a label property in the Python module.
grammar LabelKinds;

file : items+=item (';' items+=item)* ';' end=EOF ;

item
    : key=ID '=' value=expr                         # assign
    | names+=ID (',' names+=ID)* ':' type=typeRef    # declare
    | sign=('+' | '-') signs+=('+' | '-')* start=atom # signed
    | '!' not=~(';' | '!') rest+=~';'*             # negated
    | 'call' callee=call[2]                        # invoke
    | 'opt' first=ID? second=INT?                  # optional
    | marks+='?'+                                  # marked
    ;

expr
    : left=expr op='*' right=expr
    | operands+=expr '+' operands+=expr
    | value=atom
    ;

atom : INT | ID | '(' inner=expr ')' ;

typeRef : ID { let _ = $ID; } ;

call[int depth] : name=ID property? ;

property : '@' ;

ID : [a-z]+ ;
INT : [0-9]+ ;
WS : [ \t\r\n]+ -> skip ;

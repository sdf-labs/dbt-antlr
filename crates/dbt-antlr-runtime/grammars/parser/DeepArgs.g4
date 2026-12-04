// Witness for the stack guard of rule functions with arguments: `nest` calls
// itself, so its function starts with `guard_rule_stack!`, which calls the
// same function again with the same arguments. `label` is not `Copy`.
grammar DeepArgs;

start : nest[0, String::from("top")] EOF ;

nest[int depth, String label]
    : '(' nest[$depth + 1, ($label).clone()] ')'
    | expr
    ;

expr
    : expr '+' expr
    | ID
    ;

ID : [a-z]+ ;
WS : [ \t\r\n]+ -> skip ;

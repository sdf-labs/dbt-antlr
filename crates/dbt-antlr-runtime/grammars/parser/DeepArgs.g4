// Witness for the thread stack check of rule functions with arguments:
// `nest` calls itself, so its function starts with `check_thread_stack!`,
// which can call the same function again with the same arguments. `label` is
// not `Copy`.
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

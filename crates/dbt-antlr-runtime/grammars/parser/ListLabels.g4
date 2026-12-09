// Witness for list labels (`+=`) and token labels (tests/list_labels.rs).
// The lists hold rule contexts, tokens, matched token sets, and tokens that
// a wildcard matches. They are in plain rules, in labeled alternatives, and
// in left-recursive alternatives. The predicate and the actions read labels
// while their rule runs. The entry rule `wilds` has quantified wildcards,
// which are unambiguous only in front of EOF.
grammar ListLabels;

file : items+=item (',' items+=item)* ';' tags+=ID* {$tags.len() < 1000}? EOF ;

item
    : key=ID '=' values+=sum ('|' values+=sum)*   # pair
    | signs+=('+' | '-')+ power                    # signed
    | '@' any=. {assert_ne!($any.text, "null");}
      picks+=. picks+=. {assert_eq!($picks.len(), 2);} # wild
    ;

sum
    : operands+=sum op='*' operands+=sum
    | operands+=sum op='+' operands+=sum {assert_eq!($operands.len(), 2);}
    | power
    ;

power
    : bases+=power '^' bases+=power   # raise
    | INT                             # literal
    ;

wilds : one=.? EOF | '[' many+=.+ EOF ;

ID : [a-z]+ ;
INT : [0-9]+ ;
WS : [ \t\r\n]+ -> skip ;
